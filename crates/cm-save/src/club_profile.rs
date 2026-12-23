#[path = "competitions.rs"]
mod competitions;
pub use competitions::{
    CompetitionCalendar, CompetitionGame, CompetitionStanding, CupEntryOptions, LeagueImpact,
    MovementRule, QualificationAllocation, QualificationPair,
};
#[path = "staff_profile.rs"]
mod staff_profile;
pub use staff_profile::{
    StaffActions, StaffAttribute, StaffAttributeChange, StaffDirectoryEntry,
    StaffImprovementPreset, StaffImprovementPreview, StaffOrder, StaffProfile, StaffRenewalPreview,
    StaffSearch,
};
use staff_profile::{StaffAttributeEdit, StaffImprovementRequest, StaffRenewalUndo};

use super::club_links::installation_club_name_key;
use super::{
    CLUB_SIZE, Club, Country, Date, Patch, SAVED_VERSION_OFFSET, SECONDARY_COMPETITION_OFFSET,
    STAFF_CLUB_OFFSET, STAFF_PLAYER_OFFSET, STAFF_SIZE, Session, fold_search, matches_query, page,
    visit_rows,
};
use crate::club_calendar::{
    DivisionSwapFormat, DivisionSwapSide, DivisionSwapVenue, LeagueTable, PromotionSchedule,
    RescheduledLeagueFixture, closed_state_championships, compatible_swap_calendars,
    grouped_league_calendar, grouped_preseason, is_brazilian_third_tier, preseason_division_swap,
    single_table_league, swap_fixture_years,
};
use crate::club_honours::{ClubHonours, EMPTY, HonourRecord, ResultFields};
use crate::club_records::{
    ClubRecords, FIXTURE_OPPONENT, RECORD_SIZE, RecordPeriod, SeasonAttendance,
};
use crate::contracts::{
    CONTRACT_SIZE, ContractRecord, ContractState, LINK_SIZE, MAX_WAGE, TERMS_OFFSET,
};
use crate::preferences::CLUB_MANAGER as MANAGER_SLOT;
use crate::transfers::{CompletedTransferClause, CompletedTransferTerms, PendingInstallment};
use crate::{Block, Index, Page, Result, i32_at, invalid, latin1};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom, Write},
};

#[path = "club_managers.rs"]
pub(super) mod managers;
use managers::{BOARD_ROW_SIZE, ManagerMarket, NationalAction};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Name(usize),
    Reputation,
    Training,
    LastPosition,
    LastDivision,
    ProfessionalStatus,
    MatchDay,
    Attendance,
    Rival,
    StaffPreference { favourite: bool },
    Colour,
    Stadium,
    StadiumOwnership,
    Balance,
    PublicListing,
    Ledger32,
    Ledger64,
    WageCeiling,
    TopWage,
    Receivership,
    BoardGoal,
    BoardFinanceGoal,
    BoardPosition,
    BoardTransferBudget,
    SeasonTicketHolders,
    SeasonTicketGateShare,
    AttendanceRecord(RecordPeriod),
    LeaguePlace(RecordPeriod),
    LeaguePlaceYear,
    LeaguePlaceCompetition,
    TotalRecordYear,
    AverageAttendance(RecordPeriod),
    GateRecord(RecordPeriod),
    TransferRecordTotal(RecordPeriod),
    ScoreRecord(RecordPeriod, ScoreRule),
    MatchRecordDate(RecordPeriod, MatchRecordRule),
    MatchRecordOpponent(RecordPeriod, MatchRecordRule),
    SequenceCount(RecordPeriod),
    SequenceDate(RecordPeriod, SequenceBoundary),
    PlayerRecordCount(RecordPeriod, PlayerRecordLayout),
    PlayerRecordHolder(RecordPeriod, PlayerRecordLayout),
    DisciplineCards(RecordPeriod, Card),
    AverageRating(RecordPeriod),
    RatingAppearances(RecordPeriod),
    TransferRecordFee(RecordPeriod),
    TransferRecordClub(RecordPeriod),
    TransferRecordDate(RecordPeriod),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlayerRecordLayout {
    Byte,
    MatchGoals,
    Word,
    Discipline,
    Rating,
    Transfer,
    AppearanceAge,
}

impl PlayerRecordLayout {
    const fn size(self) -> usize {
        match self {
            Self::Byte | Self::MatchGoals => 1,
            Self::Word | Self::Discipline => 2,
            Self::Rating | Self::Transfer => 4,
            Self::AppearanceAge => 8,
        }
    }

    fn read(self, bytes: &[u8]) -> i32 {
        if self == Self::Word {
            i32::from(i16::from_le_bytes([bytes[0], bytes[1]]))
        } else {
            i32::from(bytes[0] as i8)
        }
    }

    fn max(self) -> i32 {
        if self == Self::Word {
            i32::from(i16::MAX)
        } else {
            i32::from(i8::MAX)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Card {
    Yellow = 0,
    Red = 1,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SequenceBoundary {
    Start = 4,
    End = 12,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScoreRule {
    Win,
    Loss,
    Any,
}

impl ScoreRule {
    fn accepts(self, [scored, conceded]: [u8; 2]) -> bool {
        scored <= i8::MAX as u8
            && conceded <= i8::MAX as u8
            && match self {
                Self::Win => scored > conceded,
                Self::Loss => scored < conceded,
                Self::Any => true,
            }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MatchRecordRule {
    Amount,
    Score(ScoreRule),
}

#[derive(Clone, Copy)]
struct Field {
    key: &'static str,
    label: &'static str,
    section: &'static str,
    offset: usize,
    kind: Kind,
    ledger: Option<(&'static str, &'static str, &'static str)>,
}

const IDENTITY: &str = "identity";
const STADIUM: &str = "stadium";
const FINANCE: &str = "finance";
const HISTORY: &str = "history";
const STATE_CHAMPIONSHIPS: [(i32, &str); 2] = [
    (262, "Campeonato Mineiro_262.tmp"),
    (266, "Campeonato Paranaense_266.tmp"),
];
const STATE_SWAP: &str = "state_swap";
const LEAGUE_PLACE_MAX: i32 = u8::MAX as i32 + 1;
const LEAGUE_PLACE_YEAR_OFFSET: usize = 5;
macro_rules! league_places {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        [
            Field::new(
                concat!($prefix, "_league_place_best"),
                concat!("Melhor colocação", $suffix),
                HISTORY,
                0,
                Kind::LeaguePlace(RecordPeriod::$period),
            ),
            Field::new(
                concat!($prefix, "_league_place_worst"),
                concat!("Pior colocação", $suffix),
                HISTORY,
                7,
                Kind::LeaguePlace(RecordPeriod::$period),
            ),
        ]
    };
}
const LEAGUE_PLACES: [[Field; 2]; 2] = [
    league_places!(Overall, "record", " geral"),
    league_places!(Season, "season", " da temporada"),
];
const LEAGUE_PLACE_YEARS: [Field; 2] = [
    Field::new(
        "record_league_place_best_year",
        "Ano da melhor colocação geral",
        HISTORY,
        LEAGUE_PLACE_YEAR_OFFSET,
        Kind::LeaguePlaceYear,
    ),
    Field::new(
        "record_league_place_worst_year",
        "Ano da pior colocação geral",
        HISTORY,
        7 + LEAGUE_PLACE_YEAR_OFFSET,
        Kind::LeaguePlaceYear,
    ),
];
const LEAGUE_PLACE_COMPETITIONS: [Field; 2] = [
    Field::new(
        "record_league_place_best_competition",
        "Competição da melhor colocação geral",
        HISTORY,
        1,
        Kind::LeaguePlaceCompetition,
    ),
    Field::new(
        "record_league_place_worst_competition",
        "Competição da pior colocação geral",
        HISTORY,
        8,
        Kind::LeaguePlaceCompetition,
    ),
];
const HIGH_ATTENDANCE: usize = 14;
const LOW_ATTENDANCE: usize = 84;
const AVERAGE_ATTENDANCE: usize = 119;
const SEASON_ATTENDANCE_TOTAL: &str = "season_attendance_accumulated";
const ATTENDANCE_AVERAGES: [Field; 2] = [
    Field::new(
        "record_attendance_average",
        "Maior média de público",
        HISTORY,
        AVERAGE_ATTENDANCE,
        Kind::AverageAttendance(RecordPeriod::Overall),
    ),
    Field::new(
        "season_attendance_average",
        "Média de público da temporada",
        HISTORY,
        AVERAGE_ATTENDANCE,
        Kind::AverageAttendance(RecordPeriod::Season),
    ),
];
macro_rules! match_record_fields {
    ($period:ident, $key:expr, $label:expr, $value:expr, $kind:expr, $fixture:expr, $rule:expr) => {
        [
            Field::new($key, $label, HISTORY, $value, $kind),
            Field::new(
                concat!($key, "_date"),
                concat!("Data · ", $label),
                HISTORY,
                $fixture,
                Kind::MatchRecordDate(RecordPeriod::$period, $rule),
            ),
            Field::new(
                concat!($key, "_opponent"),
                concat!("Adversário · ", $label),
                HISTORY,
                $fixture + FIXTURE_OPPONENT,
                Kind::MatchRecordOpponent(RecordPeriod::$period, $rule),
            ),
        ]
    };
}

macro_rules! attendance_records {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        [
            match_record_fields!(
                $period,
                concat!($prefix, "high"),
                concat!("Maior público", $suffix),
                HIGH_ATTENDANCE,
                Kind::AttendanceRecord(RecordPeriod::$period),
                HIGH_ATTENDANCE + 4,
                MatchRecordRule::Amount
            ),
            match_record_fields!(
                $period,
                concat!($prefix, "low"),
                concat!("Menor público", $suffix),
                LOW_ATTENDANCE,
                Kind::AttendanceRecord(RecordPeriod::$period),
                LOW_ATTENDANCE + 4,
                MatchRecordRule::Amount
            ),
        ]
    };
}

const ATTENDANCE_RECORDS: [[[Field; 3]; 2]; 2] = [
    attendance_records!(Overall, "record_attendance_", " geral"),
    attendance_records!(Season, "season_attendance_", " da temporada"),
];

macro_rules! financial_record_fields {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        [
            Field::new(
                concat!($prefix, "_financial_transfer_spent"),
                concat!("Gastos em transferências", $suffix),
                HISTORY,
                869,
                Kind::TransferRecordTotal(RecordPeriod::$period),
            ),
            Field::new(
                concat!($prefix, "_financial_transfer_received"),
                concat!("Receitas em transferências", $suffix),
                HISTORY,
                875,
                Kind::TransferRecordTotal(RecordPeriod::$period),
            ),
        ]
    };
}

const FINANCIAL_RECORD_FIELDS: [[Field; 2]; 2] = [
    financial_record_fields!(Overall, "record", " (recorde geral)"),
    financial_record_fields!(Season, "season", " (temporada atual)"),
];
const RECORD_TOTAL_YEARS: [Field; 3] = [
    Field::new(
        "record_attendance_average_year",
        "Ano da maior média de público",
        HISTORY,
        AVERAGE_ATTENDANCE + 4,
        Kind::TotalRecordYear,
    ),
    Field::new(
        "record_financial_transfer_spent_year",
        "Ano do recorde de gastos em transferências",
        HISTORY,
        FINANCIAL_RECORD_FIELDS[0][0].offset + 4,
        Kind::TotalRecordYear,
    ),
    Field::new(
        "record_financial_transfer_received_year",
        "Ano do recorde de receitas em transferências",
        HISTORY,
        FINANCIAL_RECORD_FIELDS[0][1].offset + 4,
        Kind::TotalRecordYear,
    ),
];
const GATE_RECORDS: [[[Field; 3]; 1]; 2] = [
    [match_record_fields!(
        Overall,
        "record_financial_gate",
        "Maior receita de bilheteria (recorde geral)",
        49,
        Kind::GateRecord(RecordPeriod::Overall),
        53,
        MatchRecordRule::Amount
    )],
    [match_record_fields!(
        Season,
        "season_financial_gate",
        "Maior receita de bilheteria (temporada atual)",
        49,
        Kind::GateRecord(RecordPeriod::Season),
        53,
        MatchRecordRule::Amount
    )],
];
const FIXTURE_SCORE: usize = 25;

macro_rules! score_records {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        score_records!($period, $prefix, $suffix;
            ("win", "Maior vitória", 125, Win),
            ("league_win", "Maior vitória no campeonato", 156, Win),
            ("loss", "Maior derrota", 187, Loss),
            ("goals", "Jogo com mais gols", 218, Any),
            ("league_goals", "Jogo com mais gols no campeonato", 249, Any),
        )
    };
    ($period:ident, $prefix:literal, $suffix:literal;
        $(($key:literal, $label:literal, $offset:literal, $rule:ident)),+ $(,)?
    ) => {
        [$(match_record_fields!($period, concat!($prefix, $key), concat!($label, $suffix),
            $offset + FIXTURE_SCORE, Kind::ScoreRecord(RecordPeriod::$period, ScoreRule::$rule),
            $offset, MatchRecordRule::Score(ScoreRule::$rule))),+]
    };
}

const SCORE_RECORDS: [[[Field; 3]; 5]; 2] = [
    score_records!(Overall, "record_score_", " (geral)"),
    score_records!(Season, "season_score_", " (temporada)"),
];

macro_rules! sequence_records {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        sequence_records!($period, $prefix, $suffix;
            ("wins", "Vitórias seguidas", 280),
            ("losses", "Derrotas seguidas", 300),
            ("unbeaten", "Jogos sem perder", 320),
            ("winless", "Jogos sem ganhar", 340),
        )
    };
    ($period:ident, $prefix:literal, $suffix:literal;
     $(($key:literal, $label:literal, $offset:literal)),+ $(,)?) => {
        [$([
            Field::new(concat!($prefix, "_sequence_", $key),
                concat!($label, $suffix), HISTORY, $offset, Kind::SequenceCount(RecordPeriod::$period)),
            Field::new(concat!($prefix, "_sequence_", $key, "_start"),
                concat!("Início · ", $label, $suffix), HISTORY, $offset + SequenceBoundary::Start as usize,
                Kind::SequenceDate(RecordPeriod::$period, SequenceBoundary::Start)),
            Field::new(concat!($prefix, "_sequence_", $key, "_end"),
                concat!("Fim · ", $label, $suffix), HISTORY, $offset + SequenceBoundary::End as usize,
                Kind::SequenceDate(RecordPeriod::$period, SequenceBoundary::End)),
        ]),+]
    };
}

const SEQUENCE_RECORDS: [[[Field; 3]; 4]; 2] = [
    sequence_records!(Overall, "record", " (geral)"),
    sequence_records!(Season, "season", " (temporada)"),
];

const PLAYER_RECORD_IDENTITY_SIZE: usize = 24;
const PLAYER_RECORD_STAFF: usize = 12;
const MATCH_GOALS_FIXTURE: usize = 439;
const DISCIPLINE_RECORD: usize = 555;
const RATING_RECORD: usize = 497;
const RATING_APPEARANCES: usize = RATING_RECORD + 4 + PLAYER_RECORD_IDENTITY_SIZE;
const TRANSFER_RECORD_CLUB: usize = 4 + PLAYER_RECORD_IDENTITY_SIZE;
const TRANSFER_RECORD_DATE: usize = TRANSFER_RECORD_CLUB + 4;
const AGE_RECORD_BIRTH: usize = 8;
const AGE_RECORD_FIXTURE: usize = AGE_RECORD_BIRTH + PLAYER_RECORD_IDENTITY_SIZE;

fn appearance_age(birth: &[u8], fixture: &[u8]) -> Option<i32> {
    let born = Date::decode(birth[..8].try_into().unwrap())?;
    let played = Date::decode(fixture[..8].try_into().unwrap())?;
    (born <= played).then(|| {
        let ordinal = |date: &[u8]| i16::from_le_bytes([date[0], date[1]]);
        let year = |date: &[u8]| i32::from(i16::from_le_bytes([date[2], date[3]]));
        year(fixture) - year(birth) - i32::from(ordinal(fixture) < ordinal(birth))
    })
}

fn read_float(bytes: &[u8]) -> f32 {
    f32::from_le_bytes(bytes[..4].try_into().unwrap())
}

macro_rules! player_records {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        player_records!($period, $prefix, $suffix;
            ("goals", "Artilharia", 360, Byte),
            ("league_goals", "Artilharia no campeonato", 387, Byte),
            ("match_goals", "Mais gols em uma partida", 414, MatchGoals),
            ("assists", "Mais assistências", 470, Byte),
            ("awards", "Mais prêmios de melhor em campo", 528, Byte),
        )
    };
    ($period:ident, $prefix:literal, $suffix:literal;
     $(($key:literal, $label:literal, $offset:literal, $layout:ident)),+ $(,)?) => {
        [$([
            Field::new(concat!($prefix, "_player_record_", $key),
                concat!($label, $suffix), HISTORY, $offset,
                Kind::PlayerRecordCount(RecordPeriod::$period, PlayerRecordLayout::$layout)),
            Field::new(concat!($prefix, "_player_holder_", $key),
                concat!("Jogador · ", $label, $suffix), HISTORY, $offset + PlayerRecordLayout::$layout.size(),
                Kind::PlayerRecordHolder(RecordPeriod::$period, PlayerRecordLayout::$layout)),
        ]),+]
    };
}

const PLAYER_RECORDS: [[[Field; 2]; 5]; 2] = [
    player_records!(Overall, "record", " (geral)"),
    player_records!(Season, "season", " (temporada)"),
];
const CAREER_RECORDS: [[Field; 2]; 2] = player_records!(Overall, "record", "";
    ("career_league_apps", "Mais jogos no campeonato pelo clube", 583, Word),
    ("career_league_goals", "Mais gols no campeonato pelo clube", 609, Word),
);

macro_rules! discipline_fields {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        [
            Field::new(
                concat!($prefix, "_player_discipline_yellow"),
                concat!("Pior disciplina · Amarelos", $suffix),
                HISTORY,
                DISCIPLINE_RECORD,
                Kind::DisciplineCards(RecordPeriod::$period, Card::Yellow),
            ),
            Field::new(
                concat!($prefix, "_player_discipline_red"),
                concat!("Pior disciplina · Vermelhos", $suffix),
                HISTORY,
                DISCIPLINE_RECORD + 1,
                Kind::DisciplineCards(RecordPeriod::$period, Card::Red),
            ),
            Field::new(
                concat!($prefix, "_player_holder_discipline"),
                concat!("Jogador · Pior disciplina", $suffix),
                HISTORY,
                DISCIPLINE_RECORD + 2,
                Kind::PlayerRecordHolder(RecordPeriod::$period, PlayerRecordLayout::Discipline),
            ),
        ]
    };
}

const DISCIPLINE_FIELDS: [[Field; 3]; 2] = [
    discipline_fields!(Overall, "record", " (geral)"),
    discipline_fields!(Season, "season", " (temporada)"),
];

macro_rules! rating_fields {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        [
            Field::new(
                concat!($prefix, "_player_rating"),
                concat!("Melhor nota média", $suffix),
                HISTORY,
                RATING_RECORD,
                Kind::AverageRating(RecordPeriod::$period),
            ),
            Field::new(
                concat!($prefix, "_player_rating_apps"),
                concat!("Partidas · Melhor nota média", $suffix),
                HISTORY,
                RATING_APPEARANCES,
                Kind::RatingAppearances(RecordPeriod::$period),
            ),
            Field::new(
                concat!($prefix, "_player_holder_rating"),
                concat!("Jogador · Melhor nota média", $suffix),
                HISTORY,
                RATING_RECORD + PlayerRecordLayout::Rating.size(),
                Kind::PlayerRecordHolder(RecordPeriod::$period, PlayerRecordLayout::Rating),
            ),
        ]
    };
}

const RATING_FIELDS: [[Field; 3]; 2] = [
    rating_fields!(Overall, "record", " (geral)"),
    rating_fields!(Season, "season", " (temporada)"),
];

macro_rules! transfer_record_fields {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        transfer_record_fields!($period, $prefix, $suffix;
            ("paid", "Maior compra", 787),
            ("received", "Maior venda", 828),
        )
    };
    ($period:ident, $prefix:literal, $suffix:literal;
     $(($key:literal, $label:literal, $offset:literal)),+ $(,)?) => {
        [$([
            Field::new(concat!($prefix, "_transfer_fee_", $key),
                concat!("Valor no save · ", $label, $suffix), HISTORY, $offset,
                Kind::TransferRecordFee(RecordPeriod::$period)),
            Field::new(concat!($prefix, "_transfer_holder_", $key),
                concat!("Jogador · ", $label, $suffix), HISTORY,
                $offset + PlayerRecordLayout::Transfer.size(),
                Kind::PlayerRecordHolder(RecordPeriod::$period, PlayerRecordLayout::Transfer)),
            Field::new(concat!($prefix, "_transfer_club_", $key),
                concat!("Outro clube · ", $label, $suffix), HISTORY,
                $offset + TRANSFER_RECORD_CLUB, Kind::TransferRecordClub(RecordPeriod::$period)),
            Field::new(concat!($prefix, "_transfer_date_", $key),
                concat!("Data · ", $label, $suffix), HISTORY,
                $offset + TRANSFER_RECORD_DATE, Kind::TransferRecordDate(RecordPeriod::$period)),
        ]),+]
    };
}

const TRANSFER_RECORD_FIELDS: [[[Field; 4]; 2]; 2] = [
    transfer_record_fields!(Overall, "record", " (geral)"),
    transfer_record_fields!(Season, "season", " (temporada)"),
];

macro_rules! age_record_fields {
    ($period:ident, $prefix:literal, $suffix:literal) => {
        [
            Field::new(
                concat!($prefix, "_player_youngest"),
                concat!("Jogador mais jovem", $suffix),
                HISTORY,
                635,
                Kind::PlayerRecordHolder(RecordPeriod::$period, PlayerRecordLayout::AppearanceAge),
            ),
            Field::new(
                concat!($prefix, "_player_oldest"),
                concat!("Jogador mais velho", $suffix),
                HISTORY,
                698,
                Kind::PlayerRecordHolder(RecordPeriod::$period, PlayerRecordLayout::AppearanceAge),
            ),
        ]
    };
}

const AGE_RECORD_FIELDS: [[Field; 2]; 2] = [
    age_record_fields!(Overall, "record", " (geral)"),
    age_record_fields!(Season, "season", " (temporada)"),
];
const FINANCE_SIZE: usize = 359;
const INSTALLMENT_RESERVE: usize = 28;
const INSTALLMENT_PAGE_SIZE: usize = 20;
const INSTALLMENT_PREFIX: &str = "installment_";
const INSTALLMENT_EDIT_PREFIX: &str = "installment_edit_";
const FINANCE_OWNER: usize = 8;

pub(super) struct InterestFinances {
    pub(super) reputation: i16,
    pub(super) balance: i64,
    pub(super) wage_reference: i32,
    pub(super) wage_limit: i32,
}

const BALANCE_LIMIT: i32 = 1_000_000_000;
const BALANCE: Field = Field::new("balance", "Saldo (£)", FINANCE, 0, Kind::Balance);
const REPUTATION: Field = Field::new("reputation", "Reputação", IDENTITY, 128, Kind::Reputation);
const PROFESSIONAL_STATUS: Field = Field::new(
    "professional_status",
    "Estatuto profissional",
    IDENTITY,
    100,
    Kind::ProfessionalStatus,
);
const RECEIVERSHIP: Field = Field::new(
    "receivership",
    "Intervenção dos credores",
    FINANCE,
    357,
    Kind::Receivership,
);

fn financial_status(balance: i64, reputation: i64, receivership: u8) -> Option<&'static str> {
    if balance.unsigned_abs() > BALANCE_LIMIT as u64
        || !(0..=10_000).contains(&reputation)
        || receivership > 2
    {
        return None;
    }
    Some(match financial_wealth_band(balance, reputation) {
        2 => "Rico",
        1 => "Estável",
        -2 if receivership == 1 => "Falido",
        -2 | -1 => "Inseguro",
        _ => "Regular",
    })
}

pub(crate) fn financial_wealth_band(balance: i64, reputation: i64) -> i8 {
    let poor = if reputation < 5_000 {
        -250 * reputation
    } else {
        (3_750 - reputation) * 1_000
    };
    if balance > 5_000_000 + 2_500 * reputation {
        2
    } else if balance > 3_500_000 + 1_000 * reputation {
        1
    } else if balance < -2_500_000 - 1_500 * reputation {
        -2
    } else if balance < poor {
        -1
    } else {
        0
    }
}

fn monthly_interest_rate(balance: i64, reputation: i64) -> Option<(&'static str, i64)> {
    if balance.unsigned_abs() > BALANCE_LIMIT as u64 || !(0..=10_000).contains(&reputation) {
        return None;
    }
    Some(if balance > 0 {
        ("0,25% a receber", 25)
    } else if balance == 0 {
        ("Sem juros", 0)
    } else if balance > -1_000 * reputation {
        ("1,20% a pagar", 120)
    } else if balance > -2_500 * reputation {
        ("1,80% a pagar", 180)
    } else {
        ("2,40% a pagar", 240)
    })
}

const BOARD_GOALS: [(u8, &str); 7] = [
    (1, "Sucesso continental e ótima colocação"),
    (2, "Sucesso em todas as áreas"),
    (4, "Conseguir o acesso"),
    (8, "Chegar aos playoffs"),
    (64, "Obter uma boa colocação"),
    (16, "Ficar longe do rebaixamento"),
    (32, "Evitar o rebaixamento"),
];
const BOARD_POSITION: Field = Field::new(
    "board_position",
    "Colocação esperada pela diretoria",
    FINANCE,
    44,
    Kind::BoardPosition,
);

fn board_position_limit(clubs: usize) -> Option<i32> {
    let last_target = i8::try_from(clubs.checked_sub(1)?).ok()?;
    (last_target > 0).then_some(i32::from(last_target))
}
const SEASON_TICKET_HOLDERS: Field = Field::new(
    "season_ticket_holders",
    "Carnês vendidos",
    STADIUM,
    24,
    Kind::SeasonTicketHolders,
);
const MAX_SEASON_TICKET_GATE_SHARE: f32 = 0.875;
const MAIN_STADIUM: Field = Field::new("stadium", "Estádio principal", STADIUM, 105, Kind::Stadium);
const STADIUM_OWNERSHIP: Field = Field::new(
    "stadium_ownership",
    "Estádio principal próprio",
    STADIUM,
    109,
    Kind::StadiumOwnership,
);
const RESERVE_STADIUM: Field = Field::new(
    "reserve_stadium",
    "Estádio alternativo",
    STADIUM,
    110,
    Kind::Stadium,
);
const GROUND_CITY: &str = "ground_city";
const GROUND_NEARBY: &str = "ground_nearby";
const RESERVE_GROUND_PREFIX: &str = "alternate_";
const GROUND_FIELDS: [(&str, &str, usize, usize); 7] = [
    ("capacity", "Capacidade", 60, 4),
    ("seats", "Assentos", 64, 4),
    ("expansion", "Capacidade de expansão", 68, 4),
    (GROUND_CITY, "Cidade do estádio", 56, 4),
    ("ground_covered", "Estádio coberto", 76, 1),
    ("ground_heating", "Aquecimento do gramado", 77, 1),
    (GROUND_NEARBY, "Estádio próximo", 72, 4),
];
const STADIUM_SIZE: usize = 78;
const YOUTH_ACADEMY_MIN_TRAINING: u8 = 16;
const OFFICIAL_CLUB_NAMES: &str = include_str!("official_club_names.txt");
const RESERVED_NAME_DETAIL: &str = "O CM 3.9.68 usa este nome completo em referências internas.";
const INSTALLATION_NAME_DETAIL: &str =
    "O Restructures usa este nome completo no catálogo da instalação.";
const MISSING_NAME_CATALOG: &str =
    "Selecione a pasta do jogo para verificar se este nome completo pode ser editado.";

fn official_club_name(name: &str) -> bool {
    super::club_links::is_official_link_name(name)
        || OFFICIAL_CLUB_NAMES.lines().any(|reference| {
            reference
                .chars()
                .flat_map(char::to_lowercase)
                .eq(name.chars().flat_map(char::to_lowercase))
        })
}

pub(super) fn stadium_links(row: &[u8; CLUB_SIZE]) -> [i32; 2] {
    [MAIN_STADIUM.offset, RESERVE_STADIUM.offset].map(|offset| i32_at(row, offset))
}

pub(super) fn saved_club_reputation(row: &[u8; CLUB_SIZE]) -> u16 {
    u16::from_le_bytes(row[REPUTATION.offset..][..2].try_into().unwrap())
}

const RIVALS: [Field; 3] = [
    Field::new("rival_1", "Rival 1", IDENTITY, 179, Kind::Rival),
    Field::new("rival_2", "Rival 2", IDENTITY, 183, Kind::Rival),
    Field::new("rival_3", "Rival 3", IDENTITY, 187, Kind::Rival),
];

pub(super) fn rival_links(row: &[u8; CLUB_SIZE]) -> [i32; 3] {
    RIVALS.map(|field| i32_at(row, field.offset))
}

const TRANSFER_BUDGET_ADJUSTMENT: Field = Field::new(
    "transfer_budget_adjustment",
    "Ajuste da verba de transferências (£)",
    FINANCE,
    40,
    Kind::BoardTransferBudget,
);

const FIELDS: &[Field] = &[
    Field::new("name", "Nome completo", IDENTITY, 4, Kind::Name(51)),
    Field::new("short_name", "Nome curto", IDENTITY, 56, Kind::Name(26)),
    PROFESSIONAL_STATUS,
    REPUTATION,
    Field::new(
        "colour_home_text",
        "Principal · texto",
        IDENTITY,
        131,
        Kind::Colour,
    ),
    Field::new(
        "colour_home_bg",
        "Principal · fundo",
        IDENTITY,
        135,
        Kind::Colour,
    ),
    Field::new(
        "colour_away_text",
        "Visitante · texto",
        IDENTITY,
        139,
        Kind::Colour,
    ),
    Field::new(
        "colour_away_bg",
        "Visitante · fundo",
        IDENTITY,
        143,
        Kind::Colour,
    ),
    Field::new(
        "colour_third_text",
        "Terceiro · texto",
        IDENTITY,
        147,
        Kind::Colour,
    ),
    Field::new(
        "colour_third_bg",
        "Terceiro · fundo",
        IDENTITY,
        151,
        Kind::Colour,
    ),
    RIVALS[0],
    RIVALS[1],
    RIVALS[2],
    staff_preference("favourite_staff_1", "Favorito 1", 155, true),
    staff_preference("favourite_staff_2", "Favorito 2", 159, true),
    staff_preference("favourite_staff_3", "Favorito 3", 163, true),
    staff_preference("disliked_staff_1", "Rejeitado 1", 167, false),
    staff_preference("disliked_staff_2", "Rejeitado 2", 171, false),
    staff_preference("disliked_staff_3", "Rejeitado 3", 175, false),
    MAIN_STADIUM,
    STADIUM_OWNERSHIP,
    RESERVE_STADIUM,
    Field::new(
        "match_day",
        "Dia preferido para jogos em casa",
        STADIUM,
        114,
        Kind::MatchDay,
    ),
    Field::new(
        "attendance",
        "Público médio",
        STADIUM,
        115,
        Kind::Attendance,
    ),
    Field::new(
        "min_attendance",
        "Público mínimo",
        STADIUM,
        119,
        Kind::Attendance,
    ),
    Field::new(
        "max_attendance",
        "Público máximo",
        STADIUM,
        123,
        Kind::Attendance,
    ),
    Field::new(
        "training",
        "Instalações de treino e da base",
        STADIUM,
        127,
        Kind::Training,
    ),
    SEASON_TICKET_HOLDERS,
    Field::new(
        "season_ticket_gate_share",
        "Proporção de carnês na bilheteria (%)",
        STADIUM,
        352,
        Kind::SeasonTicketGateShare,
    ),
    BALANCE,
    TRANSFER_BUDGET_ADJUSTMENT,
    RECEIVERSHIP,
    Field::new(
        "public_listing",
        "Ações em bolsa",
        FINANCE,
        130,
        Kind::PublicListing,
    ),
    Field::new(
        "board_goal",
        "Objetivo da temporada",
        FINANCE,
        14,
        Kind::BoardGoal,
    ),
    BOARD_POSITION,
    Field::new(
        "board_finance_goal",
        "Meta de melhorar as finanças",
        FINANCE,
        15,
        Kind::BoardFinanceGoal,
    ),
    Field::new(
        "top_wage",
        "Maior salário registrado (£/semana)",
        FINANCE,
        16,
        Kind::TopWage,
    ),
    Field::new(
        "wage_ceiling",
        "Limite salarial registrado da comissão (£/semana)",
        FINANCE,
        20,
        Kind::WageCeiling,
    ),
    Field::new(
        "last_division",
        "Divisão anterior",
        HISTORY,
        91,
        Kind::LastDivision,
    ),
    Field::new(
        "last_position",
        "Colocação anterior",
        HISTORY,
        95,
        Kind::LastPosition,
    ),
];

macro_rules! finance_row {
    ($key:literal, $label:literal, $group:literal, $offset:literal, $kind:ident) => {
        [
            Field::new(
                concat!($key, "_month"),
                concat!($label, " · Este mês (£)"),
                FINANCE,
                112 + $offset,
                Kind::$kind,
            )
            .in_ledger("month", $group, $label),
            Field::new(
                concat!($key, "_last_month"),
                concat!($label, " · Mês anterior (£)"),
                FINANCE,
                32 + $offset,
                Kind::$kind,
            )
            .in_ledger("last_month", $group, $label),
            Field::new(
                $key,
                concat!($label, " · Esta temporada (£)"),
                FINANCE,
                272 + $offset,
                Kind::$kind,
            )
            .in_ledger("season", $group, $label),
            Field::new(
                concat!($key, "_last_season"),
                concat!($label, " · Temporada anterior (£)"),
                FINANCE,
                192 + $offset,
                Kind::$kind,
            )
            .in_ledger("last_season", $group, $label),
        ]
    };
}

const INVESTMENT_LEDGER: [Field; 4] =
    finance_row!("investment_income", "Investimentos", "income", 68, Ledger32);
const INVESTMENT_CREDIT: &str = "investment_credit";

const LEDGER: &[[Field; 4]] = &[
    finance_row!("gate_receipts", "Bilheteria", "income", 48, Ledger32),
    finance_row!(
        "season_ticket_income",
        "Carnês da temporada",
        "income",
        60,
        Ledger32
    ),
    finance_row!("tv_income", "Direitos de TV", "income", 72, Ledger32),
    finance_row!(
        "merchandising_income",
        "Merchandising",
        "income",
        76,
        Ledger32
    ),
    finance_row!(
        "transfer_income",
        "Venda de jogadores",
        "income",
        8,
        Ledger64
    ),
    finance_row!("prize_income", "Premiações", "income", 56, Ledger32),
    INVESTMENT_LEDGER,
    finance_row!("interest_income", "Juros recebidos", "income", 64, Ledger32),
    finance_row!("other_income", "Outras receitas", "income", 52, Ledger32),
    finance_row!("wage_expenses", "Salários pagos", "expenses", 32, Ledger32),
    finance_row!("bonus_expenses", "Bônus pagos", "expenses", 40, Ledger32),
    finance_row!("signing_expenses", "Luvas", "expenses", 44, Ledger32),
    finance_row!("dividend_expenses", "Dividendos", "expenses", 36, Ledger32),
    finance_row!(
        "transfer_expenses",
        "Compra de jogadores",
        "expenses",
        0,
        Ledger64
    ),
    finance_row!(
        "ground_expenses",
        "Manutenção do estádio",
        "expenses",
        28,
        Ledger32
    ),
    finance_row!("fine_expenses", "Multas da liga", "expenses", 24, Ledger32),
    finance_row!("interest_expenses", "Juros pagos", "expenses", 20, Ledger32),
    finance_row!(
        "other_expenses",
        "Outras despesas",
        "expenses",
        16,
        Ledger32
    ),
];

fn club_fields() -> impl Iterator<Item = &'static Field> {
    FIELDS
        .iter()
        .chain(LEDGER.iter().flatten())
        .chain(
            LEAGUE_PLACES[0]
                .iter()
                .zip(&LEAGUE_PLACE_YEARS)
                .zip(&LEAGUE_PLACE_COMPETITIONS)
                .flat_map(|((place, year), competition)| [place, year, competition]),
        )
        .chain(&LEAGUE_PLACES[1])
        .chain(ATTENDANCE_RECORDS.iter().flatten().flatten())
        .chain(&ATTENDANCE_AVERAGES)
        .chain(SCORE_RECORDS.iter().flatten().flatten())
        .chain(SEQUENCE_RECORDS.iter().flatten().flatten())
        .chain(PLAYER_RECORDS.iter().flatten().flatten())
        .chain(CAREER_RECORDS.iter().flatten())
        .chain(DISCIPLINE_FIELDS.iter().flatten())
        .chain(RATING_FIELDS.iter().flatten())
        .chain(TRANSFER_RECORD_FIELDS.iter().flatten().flatten())
        .chain(AGE_RECORD_FIELDS.iter().flatten())
        .chain(GATE_RECORDS.iter().flatten().flatten())
        .chain(FINANCIAL_RECORD_FIELDS.iter().flatten())
        .chain(&RECORD_TOTAL_YEARS)
}

const fn staff_preference(
    key: &'static str,
    label: &'static str,
    offset: usize,
    favourite: bool,
) -> Field {
    Field::new(
        key,
        label,
        IDENTITY,
        offset,
        Kind::StaffPreference { favourite },
    )
}

impl Field {
    const fn new(
        key: &'static str,
        label: &'static str,
        section: &'static str,
        offset: usize,
        kind: Kind,
    ) -> Self {
        Self {
            key,
            label,
            section,
            offset,
            kind,
            ledger: None,
        }
    }

    const fn in_ledger(
        mut self,
        period: &'static str,
        group: &'static str,
        label: &'static str,
    ) -> Self {
        self.ledger = Some((period, group, label));
        self
    }

    fn size(&self) -> usize {
        match self.kind {
            Kind::Name(size) => size,
            Kind::Training
            | Kind::LastPosition
            | Kind::LeaguePlace(_)
            | Kind::ProfessionalStatus
            | Kind::MatchDay
            | Kind::StadiumOwnership
            | Kind::PublicListing
            | Kind::BoardGoal
            | Kind::BoardFinanceGoal
            | Kind::Receivership
            | Kind::DisciplineCards(..)
            | Kind::RatingAppearances(_) => 1,
            Kind::PlayerRecordCount(_, layout) => layout.size(),
            Kind::PlayerRecordHolder(..) => {
                self.holder_identity_offset().unwrap() + PLAYER_RECORD_IDENTITY_SIZE
            }
            Kind::Reputation
            | Kind::LeaguePlaceYear
            | Kind::TotalRecordYear
            | Kind::ScoreRecord(..) => 2,
            Kind::Balance
            | Kind::Ledger64
            | Kind::MatchRecordDate(..)
            | Kind::SequenceDate(..)
            | Kind::TransferRecordDate(_) => 8,
            _ => 4,
        }
    }

    fn bytes<'a>(&self, row: &'a [u8]) -> &'a [u8] {
        &row[self.offset..][..self.size()]
    }

    fn uses_finance(&self) -> bool {
        matches!(
            self.kind,
            Kind::Balance
                | Kind::Ledger32
                | Kind::Ledger64
                | Kind::WageCeiling
                | Kind::TopWage
                | Kind::Receivership
                | Kind::SeasonTicketHolders
                | Kind::SeasonTicketGateShare
        )
    }

    fn uses_board(&self) -> bool {
        matches!(
            self.kind,
            Kind::BoardGoal
                | Kind::BoardFinanceGoal
                | Kind::BoardPosition
                | Kind::BoardTransferBudget
        )
    }

    fn record_period(&self) -> Option<RecordPeriod> {
        match self.kind {
            Kind::AttendanceRecord(period)
            | Kind::LeaguePlace(period)
            | Kind::AverageAttendance(period)
            | Kind::GateRecord(period)
            | Kind::TransferRecordTotal(period)
            | Kind::ScoreRecord(period, _)
            | Kind::MatchRecordDate(period, _)
            | Kind::MatchRecordOpponent(period, _)
            | Kind::SequenceCount(period)
            | Kind::SequenceDate(period, _)
            | Kind::DisciplineCards(period, _)
            | Kind::AverageRating(period)
            | Kind::RatingAppearances(period)
            | Kind::TransferRecordFee(period)
            | Kind::TransferRecordClub(period)
            | Kind::TransferRecordDate(period)
            | Kind::PlayerRecordCount(period, _)
            | Kind::PlayerRecordHolder(period, _) => Some(period),
            Kind::LeaguePlaceYear | Kind::LeaguePlaceCompetition | Kind::TotalRecordYear => {
                Some(RecordPeriod::Overall)
            }
            _ => None,
        }
    }

    fn record_year_field(&self) -> Option<&'static Field> {
        let (years, offset): (&[Field], usize) = match self.kind {
            Kind::LeaguePlace(RecordPeriod::Overall) => {
                (&LEAGUE_PLACE_YEARS, LEAGUE_PLACE_YEAR_OFFSET)
            }
            Kind::AverageAttendance(RecordPeriod::Overall)
            | Kind::TransferRecordTotal(RecordPeriod::Overall) => (&RECORD_TOTAL_YEARS, 4),
            _ => return None,
        };
        years
            .iter()
            .find(|year| year.offset == self.offset + offset)
    }

    fn place_competition_field(&self) -> Option<&'static Field> {
        let offset = match self.kind {
            Kind::LeaguePlace(RecordPeriod::Overall) => self.offset + 1,
            Kind::LeaguePlaceYear => self.offset - LEAGUE_PLACE_YEAR_OFFSET + 1,
            _ => return None,
        };
        LEAGUE_PLACE_COMPETITIONS
            .iter()
            .find(|field| field.offset == offset)
    }

    fn record_fixture(&self) -> Option<(usize, MatchRecordRule)> {
        match self.kind {
            Kind::AttendanceRecord(_) | Kind::GateRecord(_) => {
                Some((self.offset + 4, MatchRecordRule::Amount))
            }
            Kind::ScoreRecord(_, rule) => {
                Some((self.offset - FIXTURE_SCORE, MatchRecordRule::Score(rule)))
            }
            Kind::MatchRecordDate(_, rule) => Some((self.offset, rule)),
            Kind::MatchRecordOpponent(_, rule) => Some((self.offset - FIXTURE_OPPONENT, rule)),
            _ => None,
        }
    }

    fn sequence_start(&self) -> Option<usize> {
        match self.kind {
            Kind::SequenceCount(_) => Some(self.offset),
            Kind::SequenceDate(_, boundary) => Some(self.offset - boundary as usize),
            _ => None,
        }
    }

    fn player_record_start(&self) -> Option<(usize, PlayerRecordLayout)> {
        match self.kind {
            Kind::PlayerRecordCount(_, layout) => Some((self.offset, layout)),
            Kind::PlayerRecordHolder(_, layout) => Some((
                self.offset + self.holder_identity_offset()? - layout.size(),
                layout,
            )),
            Kind::DisciplineCards(_, card) => {
                Some((self.offset - card as usize, PlayerRecordLayout::Discipline))
            }
            Kind::AverageRating(_) | Kind::RatingAppearances(_) => {
                Some((RATING_RECORD, PlayerRecordLayout::Rating))
            }
            Kind::TransferRecordFee(_) => Some((self.offset, PlayerRecordLayout::Transfer)),
            Kind::TransferRecordClub(_) => Some((
                self.offset - TRANSFER_RECORD_CLUB,
                PlayerRecordLayout::Transfer,
            )),
            Kind::TransferRecordDate(_) => Some((
                self.offset - TRANSFER_RECORD_DATE,
                PlayerRecordLayout::Transfer,
            )),
            _ => None,
        }
    }

    fn holder_identity_offset(&self) -> Option<usize> {
        match self.kind {
            Kind::PlayerRecordHolder(_, PlayerRecordLayout::AppearanceAge) => {
                Some(AGE_RECORD_BIRTH)
            }
            Kind::PlayerRecordHolder(..) => Some(0),
            _ => None,
        }
    }

    fn value(&self, bytes: &[u8]) -> String {
        match self.kind {
            Kind::Name(_) => latin1(bytes),
            Kind::BoardGoal => (bytes[0] & 0x7f).to_string(),
            Kind::BoardFinanceGoal => u8::from(bytes[0] & 8 != 0).to_string(),
            Kind::StadiumOwnership | Kind::PublicListing => u8::from(bytes[0] != 0).to_string(),
            Kind::Receivership | Kind::ProfessionalStatus | Kind::MatchDay => bytes[0].to_string(),
            Kind::Training | Kind::DisciplineCards(..) | Kind::RatingAppearances(_) => {
                bytes[0].to_string()
            }
            Kind::LastPosition => match bytes[0] {
                0 | 255 => String::new(),
                position => position.to_string(),
            },
            Kind::LeaguePlace(_) => (i32::from(bytes[0]) + 1).to_string(),
            Kind::AverageRating(_) => read_float(bytes).to_string(),
            Kind::SeasonTicketGateShare => (read_float(bytes) * 100.0).to_string(),
            Kind::PlayerRecordCount(_, width) => width.read(bytes).to_string(),
            Kind::PlayerRecordHolder(..) => i32_at(
                bytes,
                self.holder_identity_offset().unwrap() + PLAYER_RECORD_STAFF,
            )
            .to_string(),
            Kind::Reputation | Kind::LeaguePlaceYear | Kind::TotalRecordYear => {
                u16::from_le_bytes(bytes.try_into().unwrap()).to_string()
            }
            Kind::ScoreRecord(..) => format!("{}–{}", bytes[0], bytes[1]),
            Kind::MatchRecordDate(..) | Kind::SequenceDate(..) | Kind::TransferRecordDate(_) => {
                Date::decode(bytes.try_into().unwrap())
                    .map(Date::iso)
                    .unwrap_or_default()
            }
            Kind::Balance | Kind::Ledger64 => {
                i64::from_le_bytes(bytes.try_into().unwrap()).to_string()
            }
            _ => i32_at(bytes, 0).to_string(),
        }
    }

    fn control(&self) -> &'static str {
        match self.kind {
            Kind::Name(_) => "text",
            Kind::Rival | Kind::TransferRecordClub(_) | Kind::MatchRecordOpponent(..) => "clubs",
            Kind::StaffPreference { .. } => "people",
            Kind::Stadium => "stadiums",
            Kind::LastDivision | Kind::LeaguePlaceCompetition => "divisions",
            Kind::Colour => "colours",
            Kind::BoardGoal => "board_goal",
            Kind::BoardFinanceGoal | Kind::StadiumOwnership | Kind::PublicListing => "yes_no",
            Kind::Receivership => "receivership",
            Kind::ProfessionalStatus => "professional_status",
            Kind::MatchDay => "match_day",
            Kind::ScoreRecord(..) => "score",
            Kind::MatchRecordDate(..) | Kind::SequenceDate(..) | Kind::TransferRecordDate(_) => {
                "date"
            }
            Kind::AverageRating(_) | Kind::SeasonTicketGateShare => "decimal",
            Kind::PlayerRecordHolder(..) => "record_players",
            _ => "number",
        }
    }

    fn bounds(&self) -> (Option<i32>, Option<i32>) {
        match self.kind {
            Kind::Reputation => (Some(1), Some(10000)),
            Kind::Training => (Some(1), Some(20)),
            Kind::LastPosition => (Some(1), Some(50)),
            Kind::LeaguePlace(_) => (Some(1), Some(LEAGUE_PLACE_MAX)),
            Kind::LeaguePlaceYear | Kind::TotalRecordYear => (Some(1), None),
            Kind::Attendance
            | Kind::Ledger32
            | Kind::WageCeiling
            | Kind::SeasonTicketHolders
            | Kind::TransferRecordFee(_)
            | Kind::GateRecord(_)
            | Kind::TransferRecordTotal(_)
            | Kind::AverageAttendance(_)
            | Kind::AttendanceRecord(_) => (Some(0), Some(i32::MAX)),
            Kind::Ledger64 => (Some(0), None),
            Kind::TopWage => (Some(0), Some(MAX_WAGE)),
            Kind::SequenceCount(_) => (Some(1), Some(i32::MAX)),
            Kind::PlayerRecordCount(_, PlayerRecordLayout::MatchGoals) => {
                (Some(1), Some(i32::from(i8::MAX)))
            }
            Kind::PlayerRecordCount(_, layout) => (Some(0), Some(layout.max())),
            Kind::DisciplineCards(..) => (Some(0), Some(i32::from(i8::MAX))),
            Kind::AverageRating(_) => (Some(1), Some(10)),
            Kind::SeasonTicketGateShare => (Some(0), None),
            Kind::RatingAppearances(_) => (Some(1), Some(i32::from(i8::MAX))),
            Kind::Balance | Kind::BoardTransferBudget => {
                (Some(-BALANCE_LIMIT), Some(BALANCE_LIMIT))
            }
            Kind::Receivership => (Some(0), Some(1)),
            Kind::ProfessionalStatus => (Some(1), Some(3)),
            _ => (None, None),
        }
    }
}

#[derive(Clone)]
pub struct ClubOption {
    pub id: i32,
    pub label: String,
    pub detail: Option<String>,
}

pub struct ClubDirectoryEntry<'a> {
    pub club: &'a Club,
    pub city: Option<&'a str>,
    pub country: Option<&'a str>,
    pub division: Option<&'a str>,
    pub show_id: bool,
}

pub struct ClubField {
    pub key: Cow<'static, str>,
    pub label: &'static str,
    pub section: &'static str,
    pub control: &'static str,
    pub value: String,
    pub display: String,
    pub editable: bool,
    pub min: Option<i32>,
    pub max: Option<i32>,
    pub max_length: Option<usize>,
    pub optional: bool,
    pub ledger: Option<(&'static str, &'static str, &'static str)>,
    pub detail: Option<String>,
    pub rival_reciprocal: Option<bool>,
}

pub struct ClubProfile {
    pub id: i32,
    pub name: String,
    pub fields: Vec<ClubField>,
    pub financial_news: Vec<ClubFinancialNews>,
    pub installment_start: usize,
    pub installment_total: usize,
    pub installment_page_size: usize,
    pub colours: Vec<ClubOption>,
    pub ground: Option<ClubOption>,
    pub ground_clubs: Vec<String>,
    pub alternate_ground: Option<ClubOption>,
    pub alternate_ground_clubs: Vec<String>,
    pub division_swap_options: Vec<ClubOption>,
    pub state_swap_options: Vec<ClubOption>,
    pub last_division_options: Vec<ClubOption>,
    pub honour_add_year_max: Option<i16>,
    pub staff: Vec<ClubStaffRow>,
    pub staff_role_options: Vec<ClubOption>,
    pub staff_role_members: Vec<ClubOption>,
    pub can_hire_staff: bool,
    pub staff_role_vacancies: Vec<ClubOption>,
    pub chairman_swap_options: Vec<ClubOption>,
    pub can_swap_manager: bool,
    pub board_goal_options: Vec<ClubOption>,
    pub linked_team: Option<ClubOption>,
    pub linked_team_unresolved: bool,
    pub needs_club_name_catalog: bool,
}

pub struct ClubFinancialNews {
    pub label: &'static str,
    pub date: String,
    pub amount: i32,
    pub transfer_budget: Option<i32>,
}

pub struct ClubStaffRow {
    pub id: i32,
    pub name: String,
    pub role: &'static str,
    pub wage: Option<i32>,
    pub ends_on: Option<String>,
    pub rolling: bool,
    pub max_wage: Option<i32>,
    pub can_edit_end: bool,
}

pub struct ClubChange {
    pub id: i32,
    pub name: String,
    pub field: Cow<'static, str>,
    pub label: Cow<'static, str>,
    pub section: &'static str,
    pub before: String,
    pub after: String,
    pub ground_id: Option<i32>,
    pub ground_name: Option<String>,
    pub ground_clubs: Vec<String>,
    pub honour_id: Option<usize>,
    pub honour_competition: Option<String>,
    pub honour_clubs: Vec<String>,
    pub staff_renewal_batch: Option<u32>,
    pub rival_batch: Option<u32>,
}

pub struct ClubHonour {
    pub id: usize,
    pub year: i16,
    pub competition: String,
    pub place: Option<u8>,
    pub pending: bool,
    pub editable: bool,
    pub removal_pending: bool,
}

pub struct ClubPodium {
    pub year: i16,
    pub year_max: i16,
    pub competition: String,
    pub clubs: [ClubOption; 3],
    pub year_editable: bool,
    pub can_remove: bool,
}

type Catalog = BTreeMap<i32, ClubOption>;
type GroundValues = [i32; GROUND_FIELDS.len()];

struct GroundEdit {
    owner: i32,
    values: GroundValues,
    patches: Vec<Patch>,
}

struct ClubRecord {
    club: [u8; CLUB_SIZE],
    finance: Option<(u64, [u8; FINANCE_SIZE])>,
    finance_status_known: bool,
    board: Option<(u64, [u8; BOARD_ROW_SIZE])>,
    records: [Option<(u64, [u8; RECORD_SIZE])>; 2],
    season_attendance: Option<SeasonAttendance>,
}

impl ClubRecord {
    fn league_place_context(&self, field: &Field) -> Option<(i32, u16)> {
        let (period, offset) = match field.kind {
            Kind::LeaguePlace(period) => (period, field.offset),
            Kind::LeaguePlaceYear => (
                RecordPeriod::Overall,
                field.offset - LEAGUE_PLACE_YEAR_OFFSET,
            ),
            Kind::LeaguePlaceCompetition => (RecordPeriod::Overall, field.offset - 1),
            _ => return None,
        };
        let (_, record) = self.records[period as usize].as_ref()?;
        let data = &record[offset..];
        let competition = i32_at(data, 1);
        let year = u16::from_le_bytes([data[5], data[6]]);
        (competition >= 0 && (year == 0) == (period == RecordPeriod::Season))
            .then_some((competition, year))
    }
    fn record_value_year(&self, field: &Field) -> Option<u16> {
        let period = match field.kind {
            Kind::TransferRecordTotal(period) | Kind::AverageAttendance(period) => period,
            _ => return None,
        };
        let (_, bytes) = self.records[period as usize].as_ref()?;
        let year = u16::from_le_bytes([bytes[field.offset + 4], bytes[field.offset + 5]]);
        (year != 0).then_some(year)
    }

    fn appearance_age(&self, field: &Field, birth: &[u8]) -> Option<i32> {
        let Kind::PlayerRecordHolder(period, PlayerRecordLayout::AppearanceAge) = field.kind else {
            return None;
        };
        let (_, bytes) = self.records[period as usize].as_ref()?;
        appearance_age(birth, &bytes[field.offset + AGE_RECORD_FIXTURE..])
    }

    fn has_player_record(
        &self,
        field: &Field,
        (start, layout): (usize, PlayerRecordLayout),
    ) -> bool {
        field.record_period().is_some_and(|period| {
            self.records[period as usize]
                .as_ref()
                .is_some_and(|(_, bytes)| {
                    let mark_valid = match layout {
                        PlayerRecordLayout::MatchGoals => {
                            (1..=i32::from(bytes[MATCH_GOALS_FIXTURE + FIXTURE_SCORE] as i8))
                                .contains(&layout.read(&bytes[start..]))
                        }
                        PlayerRecordLayout::Discipline => bytes[start..start + 2]
                            .iter()
                            .all(|&count| count <= i8::MAX as u8),
                        PlayerRecordLayout::Rating => {
                            (1.0..=10.0).contains(&read_float(&bytes[start..]))
                                && (1..=i8::MAX as u8).contains(&bytes[RATING_APPEARANCES])
                        }
                        PlayerRecordLayout::Transfer => i32_at(bytes, start) >= 0,
                        PlayerRecordLayout::AppearanceAge => {
                            bytes[start..start + AGE_RECORD_BIRTH]
                                == bytes[start + AGE_RECORD_FIXTURE - 8..start + AGE_RECORD_FIXTURE]
                                && i32_at(bytes, start + AGE_RECORD_FIXTURE + 8) >= 0
                                && appearance_age(
                                    &bytes[start..],
                                    &bytes[start + AGE_RECORD_FIXTURE..],
                                )
                                .is_some_and(|age| age > 0)
                        }
                        _ => layout.read(&bytes[start..]) >= 0,
                    };
                    mark_valid && i32_at(bytes, start + layout.size() + PLAYER_RECORD_STAFF) >= 0
                })
        })
    }

    fn has_sequence(&self, field: &Field, start: usize) -> Option<()> {
        let (_, bytes) = self.records[field.record_period()? as usize].as_ref()?;
        let first = Date::decode(bytes[start + 4..start + 12].try_into().unwrap())?;
        let last = Date::decode(bytes[start + 12..start + 20].try_into().unwrap())?;
        (i32_at(bytes, start) > 0 && first <= last).then_some(())
    }

    fn bytes(&self, field: &Field) -> Option<&[u8]> {
        let row = if let Some(period) = field.record_period() {
            &self.records[period as usize].as_ref()?.1[..]
        } else if field.uses_finance() {
            &self.finance.as_ref()?.1[..]
        } else if field.uses_board() {
            &self.board.as_ref()?.1[..]
        } else {
            &self.club
        };
        Some(field.bytes(row))
    }

    fn offset(&self, field: &Field, club: &Club) -> Option<u64> {
        let offset = if let Some(period) = field.record_period() {
            self.records[period as usize].as_ref()?.0
        } else if field.uses_finance() {
            self.finance.as_ref()?.0
        } else if field.uses_board() {
            self.board.as_ref()?.0
        } else {
            club.offset
        };
        offset.checked_add(field.offset as u64)
    }
}

struct DivisionSwap {
    groups: Option<[&'static str; 2]>,
    clubs: [i32; 2],
    stadiums: [[i32; 2]; 2],
    patches: Vec<Patch>,
    venues: Vec<DivisionSwapVenue>,
    reschedule: Option<RescheduledLeagueFixture>,
}

struct StateSwap {
    // (club, original registration, next registration)
    changes: Vec<(i32, i32, i32)>,
    patches: Vec<Patch>,
}

const STATE_ENTRY_ERROR: &str =
    "Confira os 12 inscritos de cada estadual e as alterações pendentes.";
fn state_entry_changes(
    current: [BTreeSet<i32>; 3],
    registrations: [Vec<i32>; 2],
) -> Result<Vec<(i32, i32, i32)>> {
    if registrations.iter().any(|side| side.len() != 12) {
        return Err(invalid(STATE_ENTRY_ERROR));
    }
    let mut seen = BTreeSet::new();
    let mut changes = Vec::new();
    for (side, clubs) in registrations.into_iter().enumerate() {
        for id in clubs {
            if !seen.insert(id) {
                return Err(invalid(STATE_ENTRY_ERROR));
            }
            if current[side].contains(&id) {
                continue;
            }
            let from = if current[1 - side].contains(&id) {
                STATE_CHAMPIONSHIPS[1 - side].0
            } else if current[2].contains(&id) {
                -1
            } else {
                return Err(invalid(STATE_ENTRY_ERROR));
            };
            changes.push((id, from, STATE_CHAMPIONSHIPS[side].0));
        }
    }
    if changes.is_empty() {
        return Err(invalid(STATE_ENTRY_ERROR));
    }
    Ok(changes)
}

#[cfg(test)]
#[test]
fn validate_state_registrations_as_one_batch() {
    let current = [(0..12).collect(), (12..24).collect(), BTreeSet::new()];
    let mut lists = [(0..12).collect::<Vec<_>>(), (12..24).collect::<Vec<_>>()];
    assert!(state_entry_changes(current.clone(), lists.clone()).is_err());
    lists[0][0..2].copy_from_slice(&[12, 13]);
    assert!(state_entry_changes(current.clone(), lists.clone()).is_err());
    lists[1][0..2].copy_from_slice(&[0, 1]);
    assert_eq!(
        state_entry_changes(current.clone(), lists.clone()).unwrap(),
        vec![(12, 266, 262), (13, 266, 262), (0, 262, 266), (1, 262, 266)]
    );
    lists[1][1] = 24;
    assert!(state_entry_changes(current.clone(), lists.clone()).is_err());
    lists[1].remove(1);
    assert!(state_entry_changes(current, lists).is_err());
}

const ASSISTANT_SLOT: usize = 211;
const ASSISTANT_JOB: u8 = 6;
const STAFF_JOB: usize = 61;
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum StaffTerm {
    Wage,
    End,
}

impl StaffTerm {
    fn prefix(self) -> &'static str {
        match self {
            Self::Wage => "staff_wage_",
            Self::End => "staff_end_",
        }
    }

    fn from_key(key: &str) -> Option<(Self, &str)> {
        [Self::Wage, Self::End]
            .into_iter()
            .find_map(|term| key.strip_prefix(term.prefix()).map(|staff| (term, staff)))
    }

    fn label(self) -> &'static str {
        match self {
            Self::Wage => "Salário",
            Self::End => "Fim do contrato",
        }
    }

    fn display(self, bytes: &[u8]) -> String {
        match self {
            Self::Wage => format!("£{}/semana", i32_at(bytes, 0)),
            Self::End => {
                Date::decode(bytes.try_into().unwrap()).map_or_else(|| "—".into(), Date::iso)
            }
        }
    }
}

const STAFF_END_BYTES: std::ops::Range<usize> = 33..41;
const CHAIRMAN_SLOT: usize = 191;
const DIRECTOR_SLOTS: [usize; 3] = [195, 199, 203];
type StaffSlotGroup = (
    &'static str,
    &'static str,
    &'static str,
    usize,
    usize,
    Option<u8>,
);

const STAFF_SLOTS: [StaffSlotGroup; 5] = [
    (
        "manager",
        "Treinador",
        "Treinador principal",
        MANAGER_SLOT,
        1,
        None,
    ),
    (
        "assistant",
        "Auxiliar técnico",
        "Auxiliar técnico",
        ASSISTANT_SLOT,
        1,
        Some(ASSISTANT_JOB),
    ),
    (
        "coaches",
        "Preparadores físicos",
        "Preparador físico",
        415,
        5,
        Some(8),
    ),
    ("scouts", "Olheiros", "Olheiro", 435, 7, Some(9)),
    (
        "physios",
        "Fisioterapeutas",
        "Fisioterapeuta",
        463,
        3,
        Some(10),
    ),
];

fn staff_slot_offsets() -> impl Iterator<Item = usize> {
    [CHAIRMAN_SLOT].into_iter().chain(DIRECTOR_SLOTS).chain(
        STAFF_SLOTS
            .into_iter()
            .flat_map(|(_, _, _, start, count, _)| (0..count).map(move |i| start + 4 * i)),
    )
}

#[derive(Clone, Copy)]
struct StaffRoleSlot {
    staff: i32,
    offset: usize,
    job: u8,
    role: &'static str,
}

#[derive(Default)]
struct ContractPayroll {
    weekly: i64,
    staged_delta: i64,
}

impl ContractPayroll {
    fn add(&mut self, before: i32, after: i32) -> Option<()> {
        if before < 0 || after < 0 {
            return None;
        }
        self.weekly += i64::from(before);
        self.staged_delta += i64::from(after) - i64::from(before);
        Some(())
    }
}

fn staff_role_slots(row: &[u8]) -> impl Iterator<Item = StaffRoleSlot> {
    STAFF_SLOTS
        .into_iter()
        .filter_map(|(_, _, role, start, count, job)| Some((role, start, count, job?)))
        .flat_map(move |(role, start, count, job)| {
            (0..count).map(move |index| {
                let offset = start + 4 * index;
                StaffRoleSlot {
                    staff: i32_at(row, offset),
                    offset,
                    job,
                    role,
                }
            })
        })
}

struct StaffClubMove {
    clubs: [i32; 2],
    slots: [usize; 2],
    staff: i32,
    patches: Vec<Patch>,
}

pub(super) struct StaffHire {
    slot: usize,
    staff: i32,
    pub(super) link: u64,
    pub(super) contract: [u8; CONTRACT_SIZE],
    patches: Vec<Patch>,
}

struct StaffRelease {
    staff: i32,
    slot: usize,
    patches: [Patch; 4],
}

struct StaffRoleEdit {
    slots: [StaffRoleSlot; 2],
    patches: Vec<Patch>,
}

#[derive(Default)]
struct LinkedClubStaff {
    members: Vec<i32>,
    occupied_roles: BTreeMap<u8, usize>,
}

fn available_staff_roles<'a>(
    row: &'a [u8],
    linked: &'a LinkedClubStaff,
) -> impl Iterator<Item = StaffRoleSlot> + 'a {
    STAFF_SLOTS
        .into_iter()
        .filter_map(move |(_, _, role, start, count, job)| {
            let job = job?;
            let mut offsets = (0..count).map(|index| start + 4 * index);
            if job != ASSISTANT_JOB {
                let occupied = offsets
                    .clone()
                    .filter(|&offset| i32_at(row, offset) != -1)
                    .count();
                if occupied + linked.occupied_roles.get(&job).copied().unwrap_or(0) >= count {
                    return None;
                }
            }
            offsets
                .find(|&offset| i32_at(row, offset) == -1)
                .map(|offset| StaffRoleSlot {
                    staff: -1,
                    offset,
                    job,
                    role,
                })
        })
}

enum StaffRoleDestination {
    Member(i32),
    Vacancy(u8),
}

#[derive(Default)]
pub(super) struct ClubProfiles {
    edits: BTreeMap<i32, BTreeMap<&'static str, Patch>>,
    stadiums: Catalog,
    cities: Catalog,
    stadium_data: BTreeMap<i32, GroundValues>,
    saved_tickets: BTreeMap<i32, i32>,
    city_nations: BTreeMap<i32, i32>,
    stadium_block: Option<Block>,
    stadium_venues: Option<(Block, u64)>,
    ground_edits: BTreeMap<i32, GroundEdit>,
    national_grounds: BTreeMap<i32, Vec<String>>,
    colours: Catalog,
    divisions: Catalog,
    division_reputations: BTreeMap<i32, i16>,
    domestic_divisions: BTreeMap<i32, i32>,
    uefa_seeding: Option<Block>,
    league_files: BTreeMap<i32, Vec<(String, Block)>>,
    fixture_files: Vec<(u16, Block)>,
    quota_edits: BTreeMap<i32, competitions::QuotaEdit>,
    uefa_repair: Option<(ClubOption, Patch)>,
    qualification_edits: BTreeMap<i32, competitions::QualificationEdit>,
    cup_edits: BTreeMap<i32, competitions::CupEdit>,
    fixture_edits: BTreeMap<String, competitions::FixtureEdit>,
    ranking_edits: BTreeMap<i32, competitions::RankingEdit>,
    movement_edits: BTreeMap<i32, competitions::MovementEdit>,
    extra_promotions: BTreeMap<i32, competitions::ExtraPromotion>,
    deduction_edits: BTreeMap<i32, competitions::DeductionEdit>,
    division_swap_format: Option<(Block, ClubSaveVersion)>,
    division_swap: Option<DivisionSwap>,
    state_swap_members: Option<[BTreeSet<i32>; 2]>,
    state_swap: Option<StateSwap>,
    staff_block: Option<Block>,
    nonplayer_block: Option<Block>,
    staff_roles: BTreeMap<i32, StaffRoleEdit>,
    staff_releases: BTreeMap<i32, StaffRelease>,
    staff_release_links: BTreeMap<i32, i32>,
    staff_club_move: Option<StaffClubMove>,
    pub(super) staff_hires: BTreeMap<i32, StaffHire>,
    chairman_swaps: BTreeMap<i32, StaffRoleEdit>,
    staff_terms: BTreeMap<(i32, i32, StaffTerm), Patch>,
    staff_attributes: BTreeMap<(i32, &'static str), StaffAttributeEdit>,
    staff_improvement_id: u32,
    staff_improvement_preview: Option<(StaffImprovementRequest, StaffImprovementPreview)>,
    staff_renewal_id: u32,
    staff_renewal_preview: Option<(i32, u8, StaffRenewalPreview)>,
    staff_renewal_undo: BTreeMap<(i32, i32), StaffRenewalUndo>,
    nonplayer_owners: BTreeMap<i32, usize>,
    installments: BTreeMap<u64, InstallmentEdit>,
    completed_clauses: BTreeMap<u64, CompletedClauseEdit>,
    pub(super) managers: Option<ManagerMarket>,
    honours: ClubHonours,
    records: ClubRecords,
    finance: Option<Block>,
    financial_news: BTreeMap<(i32, u8), FinancialNewsEntry>,
    save_version: Option<ClubSaveVersion>,
    installation_club_names: Option<HashSet<String>>,
}

struct FinancialNewsEntry {
    date: Date,
    item_id: i32,
    amount: i32,
    transfer_budget: Option<i32>,
}

const SEASON_END_PAYMENT_NEWS: u8 = 8;
const SHAREHOLDER_DIVIDEND_NEWS: u8 = 9;
const FINANCIAL_NEWS_LABELS: [&str; 9] = [
    "Aporte da diretoria",
    "Troca de diretoria",
    "Pagamento de dívidas pela diretoria",
    "Aporte para despesas do clube",
    "Emissão de ações",
    "Patrocínio",
    "Abertura de capital",
    "Pagamento de fim de temporada",
    "Dividendos a acionistas",
];

const NEWS_ROW_SIZE: usize = 223;
const NEWS_INBOX_CAPACITY: usize = 100;

fn read_news_inboxes(input: &mut (impl Read + Seek), block: Block) -> Result<BTreeMap<u64, usize>> {
    let mut rings = BTreeMap::new();
    if block.size < 12 || block.offset.checked_add(block.size).is_none() {
        return Ok(rings);
    }
    let mut count = [0; 4];
    input.seek(SeekFrom::Start(block.offset))?;
    input.read_exact(&mut count)?;
    let rows = u64::from(u32::from_le_bytes(count));
    let Some(inbox_offset) = rows
        .checked_mul(NEWS_ROW_SIZE as u64)
        .and_then(|size| size.checked_add(4))
    else {
        return Ok(rings);
    };
    let Some(inbox_header_end) = inbox_offset.checked_add(8).filter(|&end| end <= block.size)
    else {
        return Ok(rings);
    };
    input.seek(SeekFrom::Start(block.offset + inbox_offset))?;
    input.read_exact(&mut count)?;
    let inboxes = u64::from(u32::from_le_bytes(count));
    if inboxes
        .checked_mul(12)
        .and_then(|size| inbox_header_end.checked_add(size))
        != Some(block.size)
        || rows > inboxes * NEWS_INBOX_CAPACITY as u64
    {
        return Ok(rings);
    }

    let capacity = NEWS_INBOX_CAPACITY as u64;
    let mut inbox = [0; 12];
    for _ in 0..inboxes {
        input.read_exact(&mut inbox)?;
        let start = i32_at(&inbox, 0);
        if start == -1 {
            continue;
        }
        let (Ok(start), Ok(next)) = (u64::try_from(start), u64::try_from(i32_at(&inbox, 4))) else {
            return Ok(BTreeMap::new());
        };
        if !start.is_multiple_of(capacity)
            || start + capacity > rows
            || !(start..start + capacity).contains(&next)
            || rings.insert(start, (next - start) as usize).is_some()
        {
            return Ok(BTreeMap::new());
        }
    }
    if rings.len() as u64 * capacity != rows {
        rings.clear();
    }
    Ok(rings)
}

fn visit_inbox_news(
    input: &mut (impl Read + Seek),
    block: Block,
    mut visit: impl FnMut(&[u8], i32),
) -> Result<()> {
    let mut inbox = [0; NEWS_ROW_SIZE * NEWS_INBOX_CAPACITY];
    for (start, next) in read_news_inboxes(input, block)? {
        input.seek(SeekFrom::Start(
            block.offset + 4 + start * NEWS_ROW_SIZE as u64,
        ))?;
        input.read_exact(&mut inbox)?;
        // The game's inbox starts at the last insertion and stops at the first empty ID.
        for slot in (0..next).rev().chain((next..NEWS_INBOX_CAPACITY).rev()) {
            let row = &inbox[slot * NEWS_ROW_SIZE..][..NEWS_ROW_SIZE];
            let item_id = i32_at(row, 214);
            if item_id == 0 {
                break;
            }
            if item_id > 0 {
                visit(row, item_id);
            }
        }
    }
    Ok(())
}

pub(super) fn read_academy_arrivals(
    input: &mut (impl Read + Seek),
    block: Block,
    today: Date,
) -> Result<BTreeMap<(i32, [i32; 3]), Date>> {
    let mut arrivals = BTreeMap::new();
    visit_inbox_news(input, block, |row, _| {
        if i32_at(row, 0) == 0xbce
            && let Some(date) = Date::decode(row[205..213].try_into().unwrap())
            && date <= today
        {
            let staff = i32_at(row, 5);
            let names = [9, 13, 17].map(|offset| i32_at(row, offset));
            arrivals
                .entry((staff, names))
                .and_modify(|previous: &mut Date| *previous = (*previous).min(date))
                .or_insert(date);
        }
    })?;
    Ok(arrivals)
}

fn read_financial_news(
    input: &mut (impl Read + Seek),
    block: Block,
    club_count: u64,
    today: Date,
) -> Result<BTreeMap<(i32, u8), FinancialNewsEntry>> {
    let mut entries = BTreeMap::new();
    visit_inbox_news(input, block, |row, item_id| {
        let kind = i32_at(row, 0);
        let category = match kind {
            0x1779 => match i32_at(row, 17) {
                variant @ 1..=7 => variant as u8,
                _ => return,
            },
            0x177c => match i32_at(row, 13) {
                0 => SEASON_END_PAYMENT_NEWS,
                -1 | 1 => SHAREHOLDER_DIVIDEND_NEWS,
                _ => return,
            },
            _ => return,
        };
        let club = i32_at(row, 5);
        let amount = i32_at(row, 9);
        let Some(date) = Date::decode(row[205..213].try_into().unwrap()) else {
            return;
        };
        if u64::try_from(club).map_or(true, |id| id >= club_count) || amount <= 0 || date > today {
            return;
        }
        let key = (club, category);
        if entries
            .get(&key)
            .is_none_or(|saved: &FinancialNewsEntry| (date, item_id) > (saved.date, saved.item_id))
        {
            entries.insert(
                key,
                FinancialNewsEntry {
                    date,
                    item_id,
                    amount,
                    transfer_budget: (kind == 0x1779)
                        .then(|| i32_at(row, 13))
                        .filter(|&budget| budget > 0),
                },
            );
        }
    })?;
    Ok(entries)
}

#[derive(Clone)]
struct InstallmentEdit {
    original: PendingInstallment,
    amount: i32,
    months: u8,
    reserves: [(u64, i32); 2],
    reserve_delta: i32,
}

struct InstallmentFinances {
    reserves: [(u64, i32); 2],
    contribution: i32,
}

fn installment_reserve_patches<'a>(
    edits: impl Iterator<Item = &'a InstallmentEdit>,
) -> Result<Vec<Patch>> {
    let mut changes = BTreeMap::<_, (i32, i64)>::new();
    for edit in edits {
        let delta = i64::from(edit.reserve_delta);
        for ((offset, value), delta) in edit.reserves.into_iter().zip([-delta, delta]) {
            changes.entry(offset).or_insert((value, 0)).1 += delta;
        }
    }
    let mut patches = Vec::new();
    for (offset, (before, delta)) in changes {
        if delta == 0 {
            continue;
        }
        let after = i32::try_from(i64::from(before) + delta)
            .map_err(|_| invalid("A reserva de um clube ultrapassa o limite do save."))?;
        patches.push(Patch::number(offset, before as u32, after as u32));
    }
    Ok(patches)
}

fn catalog<const SIZE: usize>(
    input: &mut BufReader<File>,
    index: &Index,
    name: &str,
    name_end: usize,
    mut detail: impl FnMut(i32, &[u8; SIZE]) -> Option<String>,
) -> Result<Catalog> {
    let mut rows = Catalog::new();
    let Ok(block) = index.block(name) else {
        return Ok(rows);
    };
    if !block.size.is_multiple_of(SIZE as u64) {
        return Ok(rows);
    }
    let mut indexed = true;
    visit_rows::<SIZE>(input, block, |offset, row| {
        let id = i32_at(row, 0);
        indexed &= u64::try_from(id) == Ok((offset - block.offset) / SIZE as u64);
        let label = latin1(&row[4..name_end]);
        let detail = detail(id, row);
        if !label.trim().is_empty() {
            rows.insert(id, ClubOption { id, label, detail });
        }
        Ok(())
    })?;
    if !indexed {
        rows.clear();
    }
    Ok(rows)
}

impl ClubProfiles {
    pub(super) fn prepared_club_reputation(&self, club: &Club) -> i32 {
        let value = self
            .edits
            .get(&club.id)
            .and_then(|edits| edits.get(REPUTATION.key))
            .map_or(club.reputation, |patch| {
                u16::from_le_bytes(patch.after[..2].try_into().unwrap())
            });
        i32::from(value)
    }

    pub(super) fn has_staff_role_exchange(&self, club: i32) -> bool {
        self.staff_roles.contains_key(&club)
            || self.staff_hires.contains_key(&club)
            || self.staff_releases.contains_key(&club)
            || self
                .staff_club_move
                .as_ref()
                .is_some_and(|edit| edit.clubs.contains(&club))
    }

    pub(super) fn has_chairman_swap(&self, club: i32) -> bool {
        self.chairman_swaps.contains_key(&club)
    }

    pub(super) fn read(
        input: &mut BufReader<File>,
        index: &Index,
        today: Option<Date>,
    ) -> Result<Self> {
        let mut city_nations = BTreeMap::new();
        let cities = catalog::<56>(input, index, "city.dat", 30, |id, row| {
            city_nations.insert(id, i32_at(row, 31));
            None
        })?;
        city_nations.retain(|id, _| cities.contains_key(id));
        let mut stadium_data = BTreeMap::new();
        let stadiums = catalog::<STADIUM_SIZE>(input, index, "stadium.dat", 55, |id, row| {
            let values = GROUND_FIELDS.map(|(_, _, offset, width)| {
                if width == 1 {
                    i32::from(row[offset])
                } else {
                    i32_at(row, offset)
                }
            });
            stadium_data.insert(id, values);
            None
        })?;
        stadium_data.retain(|id, _| stadiums.contains_key(id));
        let stadium_block = index
            .block("stadium.dat")
            .ok()
            .filter(|_| !stadiums.is_empty());
        let colours = catalog::<58>(input, index, "colour.dat", 55, |_, row| {
            let [red, green, blue] = [row[55], row[56], row[57]];
            Some(format!("#{red:02X}{green:02X}{blue:02X}"))
        })?;
        let mut division_nations = BTreeMap::new();
        let mut division_reputations = BTreeMap::new();
        let divisions = catalog::<107>(input, index, "club_comp.dat", 55, |id, row| {
            division_nations.insert(id, i32_at(row, 93));
            division_reputations.insert(id, i16::from_le_bytes([row[105], row[106]]));
            None
        })?;
        let mut domestic_divisions = BTreeMap::new();
        let clubs = index.block("club.dat")?;
        visit_rows::<CLUB_SIZE>(input, clubs, |offset, row| {
            let nation = i32_at(row, 83);
            if nation >= 0
                && u64::try_from(i32_at(row, 0)) == Ok((offset - clubs.offset) / CLUB_SIZE as u64)
            {
                let recent = (1..=50).contains(&row[95]).then(|| i32_at(row, 91));
                for id in std::iter::once(i32_at(row, 87)).chain(recent) {
                    if division_nations.get(&id) == Some(&nation) && divisions.contains_key(&id) {
                        domestic_divisions.insert(id, nation);
                    }
                }
            }
            Ok(())
        })?;
        let mut league_files = BTreeMap::<_, Vec<_>>::new();
        let mut fixture_files = Vec::new();
        for (name, &block) in index.blocks() {
            if let Some(year) = name
                .strip_prefix("fixtures_")
                .and_then(|file| file.strip_suffix(".tmp"))
                .filter(|year| year.len() == 4)
                .and_then(|year| year.parse::<u16>().ok())
            {
                if block.size != 0 {
                    fixture_files.push((year, block));
                }
                continue;
            }
            let Some(id) = name
                .strip_suffix(".tmp")
                .and_then(|stem| stem.rsplit_once('_'))
                .and_then(|(_, id)| id.parse::<i32>().ok())
                .filter(|id| divisions.contains_key(id))
            else {
                continue;
            };
            league_files
                .entry(id)
                .or_default()
                .push((name.to_owned(), block));
        }
        let honours = ClubHonours::read(input, index)?;
        let club_count = clubs.size / CLUB_SIZE as u64;
        let national = index
            .block("nat_club.dat")
            .ok()
            .filter(|block| block.size.is_multiple_of(CLUB_SIZE as u64));
        let mut national_grounds: BTreeMap<i32, Vec<String>> = BTreeMap::new();
        if let Some(block) = national {
            visit_rows::<CLUB_SIZE>(input, block, |_, row| {
                let [main, alternate] = stadium_links(row);
                let name = latin1(&row[4..55]);
                for id in [Some(main), (alternate != main).then_some(alternate)]
                    .into_iter()
                    .flatten()
                {
                    if !name.is_empty() && stadiums.contains_key(&id) {
                        national_grounds
                            .entry(id)
                            .or_default()
                            .push(format!("{name} (#{} · seleção)", i32_at(row, 0)));
                    }
                }
                Ok(())
            })?;
        }
        let finance = national.and_then(|national| {
            let all_clubs = club_count.checked_add(national.size / CLUB_SIZE as u64)?;
            let size = all_clubs.checked_mul(FINANCE_SIZE as u64)?;
            index
                .block("finance.dat")
                .ok()
                .filter(|block| block.size == size)
        });
        let mut saved_tickets = BTreeMap::new();
        if let Some(block) = finance {
            visit_rows::<FINANCE_SIZE>(input, block, |offset, row| {
                let ordinal = (offset - block.offset) / FINANCE_SIZE as u64;
                let id = i32_at(row, FINANCE_OWNER);
                let tickets = i32_at(row, SEASON_TICKET_HOLDERS.offset);
                if ordinal < club_count && u64::try_from(id) == Ok(ordinal) && tickets > 0 {
                    saved_tickets.insert(id, tickets);
                }
                Ok(())
            })?;
        }
        let national_count = national.map_or(0, |block| block.size / CLUB_SIZE as u64);
        let format = read_club_save_version(input, index)?;
        let state_championships = STATE_CHAMPIONSHIPS.map(|(id, expected)| {
            let year = today?.year();
            let [(name, block)] = league_files.get(&id)?.as_slice() else {
                return None;
            };
            if name != expected || division_nations.get(&id) != Some(&27) {
                return None;
            }
            let mut results = honours
                .records
                .iter()
                .filter(|record| record.competition() == id)
                .map(|record| record.fields())
                .filter(|fields| fields.year == year);
            let champion = results.next()?.clubs[0];
            results
                .next()
                .is_none()
                .then_some((id, expected, *block, champion))
        });
        let state_swap_members = match (format, today, state_championships) {
            (Some(ClubSaveVersion::Restructures), Some(today), [Some(a), Some(b)]) => {
                closed_state_championships(input, [a, b], &fixture_files, today)?
            }
            _ => None,
        };
        let division_swap_format = format.and_then(|format| {
            let size = club_count.checked_add(national_count)?.checked_mul(2)?;
            let dates = index
                .block("club_dates.tmp")
                .ok()
                .filter(|dates| dates.size == size)?;
            Some((dates, format))
        });
        let managers = if format.is_some() {
            ManagerMarket::read(input, index)?
        } else {
            None
        };
        let records = if let Some(count) = club_count.checked_add(national_count) {
            ClubRecords::read(input, index, count)?
        } else {
            ClubRecords::default()
        };
        let financial_news = if format.is_some()
            && let (Ok(block), Some(today)) = (index.block("news.dat"), today)
        {
            read_financial_news(input, block, club_count, today)?
        } else {
            BTreeMap::new()
        };
        Ok(Self {
            stadiums,
            cities,
            saved_tickets,
            city_nations,
            stadium_data,
            stadium_block,
            stadium_venues: index
                .block("Stadium.tmp")
                .ok()
                .map(|block| (block, index.entry_offset("Stadium.tmp"))),
            national_grounds,
            colours,
            divisions,
            division_reputations,
            domestic_divisions,
            uefa_seeding: index.block("uefa_seeding.tmp").ok(),
            league_files,
            fixture_files,
            division_swap_format,
            state_swap_members,
            staff_block: index.block("staff.dat").ok(),
            nonplayer_block: index.block("nonplayer.dat").ok(),
            managers,
            honours,
            records,
            finance,
            financial_news,
            save_version: format,
            ..Self::default()
        })
    }

    fn league_file(&self, id: i32) -> Option<&(String, Block)> {
        let files = self.league_files.get(&id)?;
        if let [file] = files.as_slice() {
            return Some(file);
        }
        let name = format!("{}_{id}.tmp", self.divisions.get(&id)?.label);
        files.iter().find(|(file, _)| *file == name)
    }

    fn has_league_file(&self, id: i32) -> bool {
        self.league_file(id).is_some()
    }

    fn league_members(
        &self,
        input: &mut (impl Read + Seek),
        clubs: &[Club],
        division: i32,
    ) -> Result<Option<(LeagueTable, BTreeSet<i32>)>> {
        let Some((name, block)) = self.league_file(division) else {
            return Ok(None);
        };
        let members = clubs
            .iter()
            .filter(|club| club.indexed && club.division == division)
            .map(|club| club.id)
            .collect();
        Ok(
            single_table_league(input, *block, name, division, &members)?
                .map(|table| (table, members)),
        )
    }

    fn grouped_swap_members(
        &self,
        input: &mut BufReader<File>,
        clubs: &[Club],
        division: i32,
        today: Date,
        format: DivisionSwapFormat,
    ) -> Result<Option<BTreeSet<i32>>> {
        let Some((name, block)) = self.league_file(division) else {
            return Ok(None);
        };
        let members: BTreeSet<_> = clubs
            .iter()
            .filter(|club| club.indexed && club.division == division)
            .map(|club| club.id)
            .collect();
        let Some(&club) = members.first() else {
            return Ok(None);
        };
        let side = DivisionSwapSide {
            division,
            club,
            stadiums: [-1; 2],
            block: *block,
            name,
            members,
        };
        Ok(
            grouped_preseason(input, &self.fixture_files, today, format, &side, None)?
                .map(|preseason| preseason.eligible),
        )
    }

    fn board_position_max(&self, club: &Club, division: i32, count: usize) -> Option<i32> {
        if self
            .league_file(division)
            .is_some_and(|(name, _)| is_brazilian_third_tier(division, name))
        {
            return None;
        }
        let max = board_position_limit(count)?;
        if division == club.division {
            return Some(max);
        }
        let (format, tier) = self.division_swap_tier(club)?;
        if format.uses_groups(club.division) {
            return None;
        }
        let original_max = board_position_limit(format.divisions()[tier].2)?;
        Some(max.min(original_max))
    }

    fn division_swap_tier(&self, club: &Club) -> Option<(DivisionSwapFormat, usize)> {
        let (_, format) = self.division_swap_format?;
        if !club.indexed || club.has_linked_team {
            return None;
        }
        let format = format.division_format(club.nation)?;
        let tier = format
            .divisions()
            .iter()
            .position(|&(id, _, _)| id == club.division)?;
        let (id, expected, _) = format.divisions()[tier];
        self.league_file(id)
            .is_some_and(|(name, _)| {
                name == expected || format.localized_name(id) == Some(name.as_str())
            })
            .then_some((format, tier))
    }

    pub(super) fn index_staff_release_links(
        &mut self,
        links: &[[i32; 2]],
        staff_contracts: &BTreeMap<i32, ContractState>,
    ) {
        let mut unique = BTreeMap::new();
        for (id, &[main, loan]) in links.iter().enumerate() {
            if main >= 0 {
                unique
                    .entry(main)
                    .and_modify(|owner| *owner = None)
                    .or_insert(i32::try_from(id).ok().filter(|_| loan == -1));
            }
            if loan >= 0 {
                unique.insert(loan, None);
            }
        }
        self.staff_release_links = unique
            .into_iter()
            .filter_map(|(index, id)| {
                let id = id.filter(|id| staff_contracts.contains_key(id))?;
                Some((id, index))
            })
            .collect();
    }

    pub(super) fn record_nonplayer_owner(&mut self, id: i32) {
        if id >= 0 {
            *self.nonplayer_owners.entry(id).or_default() += 1;
        }
    }

    pub(super) fn has_changes(&self) -> bool {
        !self.edits.is_empty()
            || !self.ground_edits.is_empty()
            || !self.honours.edits.is_empty()
            || !self.honours.additions.is_empty()
            || !self.honours.removals.is_empty()
            || !self.ranking_edits.is_empty()
            || !self.extra_promotions.is_empty()
            || !self.movement_edits.is_empty()
            || !self.deduction_edits.is_empty()
            || !self.quota_edits.is_empty()
            || self.uefa_repair.is_some()
            || !self.qualification_edits.is_empty()
            || !self.cup_edits.is_empty()
            || !self.fixture_edits.is_empty()
            || self.division_swap.is_some()
            || self.state_swap.is_some()
            || !self.staff_roles.is_empty()
            || !self.staff_releases.is_empty()
            || self.staff_club_move.is_some()
            || !self.staff_hires.is_empty()
            || !self.chairman_swaps.is_empty()
            || !self.staff_terms.is_empty()
            || !self.staff_attributes.is_empty()
            || !self.installments.is_empty()
            || !self.completed_clauses.is_empty()
            || self.managers.as_ref().is_some_and(|market| {
                market.swap.is_some()
                    || !market.appointments.is_empty()
                    || market.national_appointment.is_some()
            })
    }

    pub(super) fn discard(&mut self) {
        self.edits.clear();
        self.ground_edits.clear();
        self.honours.edits.clear();
        self.honours.additions.clear();
        self.honours.removals.clear();
        self.quota_edits.clear();
        self.uefa_repair = None;
        self.qualification_edits.clear();
        self.cup_edits.clear();
        self.fixture_edits.clear();
        self.ranking_edits.clear();
        self.movement_edits.clear();
        self.extra_promotions.clear();
        self.deduction_edits.clear();
        self.division_swap = None;
        self.state_swap = None;
        self.staff_roles.clear();
        self.staff_releases.clear();
        self.staff_club_move = None;
        self.staff_hires.clear();
        self.chairman_swaps.clear();
        self.staff_terms.clear();
        self.staff_attributes.clear();
        self.staff_improvement_preview = None;
        self.staff_renewal_preview = None;
        self.staff_renewal_undo.clear();
        self.installments.clear();
        self.completed_clauses.clear();
        if let Some(market) = &mut self.managers {
            market.swap = None;
            market.appointments.clear();
            market.national_appointment = None;
        }
    }

    pub(super) fn patches(&self) -> impl Iterator<Item = Patch> + '_ {
        self.edits
            .values()
            .flat_map(|fields| fields.values())
            .chain(self.ground_edits.values().flat_map(|edit| &edit.patches))
            .chain(self.ranking_edits.values().flat_map(|edit| &edit.patches))
            .chain(
                self.extra_promotions
                    .values()
                    .flat_map(|edit| &edit.patches),
            )
            .chain(self.movement_edits.values().flat_map(|edit| &edit.patches))
            .chain(self.deduction_edits.values().flat_map(|edit| &edit.patches))
            .chain(
                self.qualification_edits
                    .values()
                    .flat_map(|edit| &edit.patches),
            )
            .chain(self.uefa_repair.iter().map(|(_, patch)| patch))
            .chain(self.quota_edits.values().map(|edit| &edit.patch))
            .chain(self.cup_edits.values().flat_map(|edit| &edit.patches))
            .chain(self.fixture_edits.values().flat_map(|edit| &edit.patches))
            .chain(self.division_swap.iter().flat_map(|swap| &swap.patches))
            .chain(self.state_swap.iter().flat_map(|swap| &swap.patches))
            .chain(self.staff_roles.values().flat_map(|swap| &swap.patches))
            .chain(
                self.staff_releases
                    .values()
                    .flat_map(|release| &release.patches),
            )
            .chain(self.staff_club_move.iter().flat_map(|edit| &edit.patches))
            .chain(self.staff_hires.values().flat_map(|edit| &edit.patches))
            .chain(self.chairman_swaps.values().flat_map(|swap| &swap.patches))
            .chain(self.staff_terms.values())
            .chain(self.staff_attributes.values().map(|edit| &edit.patch))
            .chain(
                self.managers
                    .iter()
                    .filter_map(|market| market.national_appointment.as_ref())
                    .flat_map(|appointment| match &appointment.action {
                        NationalAction::Offer { patch, .. } => std::slice::from_ref(patch),
                        NationalAction::Departure { .. } => &[],
                        NationalAction::Replacement { patches, .. } => patches.as_slice(),
                    }),
            )
            .chain(
                self.managers
                    .iter()
                    .flat_map(|market| market.appointments.values())
                    .flat_map(|appointment| &appointment.patches),
            )
            .chain(
                self.managers
                    .iter()
                    .filter_map(|market| market.swap.as_ref())
                    .flat_map(|swap| &swap.patches),
            )
            .cloned()
            .chain(self.division_swap.iter().flat_map(|swap| {
                let stadiums = [0, 1].map(|side| {
                    self.effective_stadium_links(swap.clubs[side], swap.stadiums[side])
                });
                swap.venues
                    .iter()
                    .filter_map(move |venue| venue.patch(stadiums[venue.destination]))
            }))
            .chain(self.honours.patches())
    }

    pub(super) fn completed_clause_terms(&self, id: u64) -> Option<CompletedTransferTerms> {
        self.completed_clauses.get(&id).map(|edit| edit.terms)
    }

    pub(super) fn write_club_honours(
        &self,
        output: &mut File,
        length: u64,
        patches: &mut Vec<Patch>,
    ) -> Result<u64> {
        self.honours.write_resized(output, length, patches)
    }

    pub(super) fn verify_club_honours(&self, output: &mut File, index: &Index) -> Result<()> {
        self.honours.verify_resized(output, index)
    }

    pub(super) fn transfer_finance_patches(
        &self,
        original_club_info: u64,
        exported_club_info: u64,
        patches: &mut Vec<Patch>,
    ) -> Result<()> {
        patches.extend(installment_reserve_patches(self.installments.values())?);
        for edit in self.completed_clauses.values() {
            let offset = original_club_info
                .checked_sub(edit.original.offset)
                .and_then(|distance| exported_club_info.checked_sub(distance))
                .ok_or_else(|| invalid("Posição inválida para a cláusula exportada."))?;
            patches.push(edit.original.terms.terms_patch(offset, edit.terms));
        }
        for edit in self.installments.values() {
            let original = edit.original;
            let offset = original_club_info
                .checked_sub(original.offset)
                .and_then(|distance| exported_club_info.checked_sub(distance))
                .ok_or_else(|| invalid("Posição inválida para a parcela exportada."))?;
            let encode = |amount: i32, months| {
                let mut bytes = [0; 13];
                bytes[..4].copy_from_slice(&amount.to_le_bytes());
                bytes[4..8].copy_from_slice(&original.buyer.to_le_bytes());
                bytes[8..12].copy_from_slice(&original.seller.to_le_bytes());
                bytes[12] = months;
                bytes
            };
            patches.push(Patch::bytes(
                offset,
                encode(original.amount, original.months),
                encode(edit.amount, edit.months),
            ));
        }
        Ok(())
    }

    fn linked_stadiums(&self, club: &Club) -> [i32; 2] {
        self.effective_stadium_links(club.id, club.stadiums)
    }

    fn effective_stadium_links(&self, club: i32, stadiums: [i32; 2]) -> [i32; 2] {
        [0, 1].map(|role| {
            let field = [MAIN_STADIUM, RESERVE_STADIUM][role];
            self.edits
                .get(&club)
                .and_then(|edits| edits.get(field.key))
                .map(|patch| i32_at(&patch.after, 0))
                .unwrap_or(stadiums[role])
        })
    }

    fn ground_values(&self, stadium: i32) -> Option<GroundValues> {
        self.ground_edits
            .get(&stadium)
            .map(|edit| edit.values)
            .or_else(|| self.stadium_data.get(&stadium).copied())
    }

    fn prepared_tickets(&self, club: i32) -> Option<i32> {
        let patch = self.edits.get(&club)?.get(SEASON_TICKET_HOLDERS.key)?;
        Some(i32_at(&patch.after, 0))
    }

    fn ground_city(&self, stadium: i32) -> Option<&ClubOption> {
        let [_, _, _, city, ..] = self.ground_values(stadium)?;
        self.cities.get(&city)
    }

    fn make_ground_edit(
        &self,
        stadium: i32,
        owner: i32,
        values: GroundValues,
        seats_field: &str,
    ) -> Result<GroundEdit> {
        let block = self
            .stadium_block
            .ok_or_else(|| invalid("Catálogo de estádios indisponível."))?;
        let row = u64::try_from(stadium)
            .ok()
            .and_then(|id| id.checked_mul(STADIUM_SIZE as u64))
            .filter(|relative| {
                relative
                    .checked_add(STADIUM_SIZE as u64)
                    .is_some_and(|end| end <= block.size)
            })
            .and_then(|relative| block.offset.checked_add(relative))
            .ok_or_else(|| invalid("Registro de estádio fora do catálogo."))?;
        let original = self.stadium_data[&stadium];
        let mut patches = Vec::new();
        let [capacity, seats, ..] = values;
        if values[..2] != original[..2] && (capacity < seats || seats < 0) {
            return Err(
                invalid("Os assentos devem estar entre zero e a capacidade total.").at(seats_field),
            );
        }
        for ((_, _, offset, width), (before, after)) in GROUND_FIELDS
            .into_iter()
            .zip(original.into_iter().zip(values))
        {
            if before != after {
                let offset = row
                    .checked_add(offset as u64)
                    .ok_or_else(|| invalid("Campo de estádio fora do bloco."))?;
                patches.push(if width == 1 {
                    Patch::bytes(offset, [before as u8], [after as u8])
                } else {
                    Patch::bytes(offset, before.to_le_bytes(), after.to_le_bytes())
                });
            }
        }
        Ok(GroundEdit {
            owner,
            values,
            patches,
        })
    }

    fn put_ground_edit(&mut self, stadium: i32, edit: GroundEdit) {
        if edit.patches.is_empty() {
            self.ground_edits.remove(&stadium);
        } else {
            self.ground_edits.insert(stadium, edit);
        }
    }

    pub(super) fn set_installation_club_names<'a>(
        &mut self,
        names: impl Iterator<Item = &'a str>,
    ) -> Result<()> {
        if self.uses_installation_club_names() {
            let names: HashSet<_> = names.map(installation_club_name_key).collect();
            if self.edits.values().any(|fields| {
                fields.get("name").is_some_and(|edit| {
                    [&edit.before, &edit.after]
                        .into_iter()
                        .any(|bytes| names.contains(&installation_club_name_key(&latin1(bytes))))
                })
            }) {
                return Err(invalid(
                    "Desfaça as edições de nome completo que conflitam com o catálogo escolhido.",
                ));
            }
            self.installation_club_names = Some(names);
        }
        Ok(())
    }

    pub(super) fn uses_installation_club_names(&self) -> bool {
        matches!(self.save_version, Some(ClubSaveVersion::Restructures))
    }

    pub(super) fn uses_official_club_names(&self) -> bool {
        matches!(self.save_version, Some(ClubSaveVersion::Official))
    }

    fn needs_club_name_catalog(&self) -> bool {
        self.uses_installation_club_names() && self.installation_club_names.is_none()
    }

    fn club_name_restriction(&self, field: &Field, name: &str) -> Option<&'static str> {
        if field.key != "name" {
            return None;
        }
        match self.save_version {
            Some(ClubSaveVersion::Official) if official_club_name(name) => {
                Some(RESERVED_NAME_DETAIL)
            }
            Some(ClubSaveVersion::Restructures) => match &self.installation_club_names {
                None => Some(MISSING_NAME_CATALOG),
                Some(names) if names.contains(&installation_club_name_key(name)) => {
                    Some(INSTALLATION_NAME_DETAIL)
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn editable(&self, club: &Club, row: &ClubRecord, field: &Field) -> bool {
        club.indexed
            && match field.kind {
                Kind::Name(_) => self.club_name_restriction(field, &club.name).is_none(),
                Kind::Colour => !self.colours.is_empty(),
                Kind::Stadium => !self.stadiums.is_empty(),
                Kind::StadiumOwnership => {
                    self.save_version.is_some()
                        && self
                            .stadiums
                            .contains_key(&i32_at(&row.club, MAIN_STADIUM.offset))
                        && matches!(row.club[field.offset], 0 | 1 | 255)
                }
                Kind::PublicListing => {
                    self.save_version.is_some() && matches!(row.club[field.offset], 0 | 1 | 255)
                }
                Kind::LastPosition => {
                    self.save_version.is_some()
                        && self.divisions.contains_key(&i32_at(&row.club, 91))
                        && (1..=50).contains(&row.club[field.offset])
                }
                Kind::LastDivision => {
                    self.save_version.is_some()
                        && (1..=50).contains(&row.club[95])
                        && self
                            .domestic_divisions
                            .get(&i32_at(&row.club, field.offset))
                            == Some(&club.nation)
                        && self.domestic_divisions.iter().any(|(&division, &nation)| {
                            nation == club.nation && division != i32_at(&row.club, field.offset)
                        })
                }
                Kind::LeaguePlaceCompetition => {
                    self.save_version.is_some()
                        && row
                            .league_place_context(field)
                            .is_some_and(|(original, _)| {
                                self.domestic_divisions.iter().any(|(&division, &nation)| {
                                    nation == club.nation && division != original
                                })
                            })
                }
                Kind::ProfessionalStatus => {
                    self.save_version.is_some() && (1..=3).contains(&row.club[field.offset])
                }
                Kind::MatchDay => {
                    self.save_version.is_some() && matches!(row.club[field.offset], 0..=6 | 255)
                }
                Kind::TopWage => {
                    self.save_version.is_some()
                        && row.finance.as_ref().is_some_and(|(_, finance)| {
                            i32_at(finance, FINANCE_OWNER) == club.id
                                && (0..=MAX_WAGE).contains(&i32_at(finance, field.offset))
                        })
                }
                Kind::AverageAttendance(RecordPeriod::Season) => row.season_attendance.is_some(),
                Kind::AverageAttendance(RecordPeriod::Overall) => {
                    row.record_value_year(field).is_some()
                }
                _ => true,
            }
    }

    fn supports(&self, row: &ClubRecord, field: &Field) -> bool {
        match field.kind {
            Kind::Receivership => row.finance_status_known,
            Kind::SeasonTicketGateShare => {
                row.finance_status_known
                    && row.bytes(field).is_some_and(|bytes| {
                        (0.0..=MAX_SEASON_TICKET_GATE_SHARE).contains(&read_float(bytes))
                    })
            }
            Kind::BoardTransferBudget => self.save_version.is_some() && row.board.is_some(),
            _ => true,
        }
    }
}

#[derive(Clone, Copy)]
enum ClubSaveVersion {
    Official,
    Restructures,
}

impl ClubSaveVersion {
    fn division_format(self, nation: i32) -> Option<DivisionSwapFormat> {
        match (self, nation) {
            (Self::Official, 61) => Some(DivisionSwapFormat::English),
            (Self::Restructures, 8) => Some(DivisionSwapFormat::ArgentineRestructures),
            (Self::Restructures, 61) => Some(DivisionSwapFormat::EnglishRestructures),
            (Self::Restructures, 27) => Some(DivisionSwapFormat::Brazilian),
            (Self::Restructures, 41) => Some(DivisionSwapFormat::ChileanRestructures),
            (Self::Restructures, 70) => Some(DivisionSwapFormat::FrenchRestructures),
            (Self::Restructures, 74) => Some(DivisionSwapFormat::GermanRestructures),
            (Self::Restructures, 150) => Some(DivisionSwapFormat::PortugueseRestructures),
            (Self::Restructures, 201) => Some(DivisionSwapFormat::UruguayanRestructures),
            _ => None,
        }
    }
}

fn read_club_save_version(
    input: &mut BufReader<File>,
    index: &Index,
) -> Result<Option<ClubSaveVersion>> {
    let Ok(general) = index.block("general.dat") else {
        return Ok(None);
    };
    let mut version = [0; 11];
    if general.size < SAVED_VERSION_OFFSET + version.len() as u64 {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(general.offset + SAVED_VERSION_OFFSET))?;
    input.read_exact(&mut version)?;
    let format = if version.starts_with(b"3.9.68\0") {
        ClubSaveVersion::Official
    } else if &version == b"26/27 V1.1\0" {
        ClubSaveVersion::Restructures
    } else {
        return Ok(None);
    };
    Ok(Some(format))
}

struct CompletedClauseEdit {
    original: CompletedTransferClause,
    terms: CompletedTransferTerms,
    payer: i32,
    initiator: i32,
}

fn indexed_record_position(block: Block, id: i32, size: usize) -> Option<u64> {
    let relative = u64::try_from(id).ok()?.checked_mul(size as u64)?;
    (relative.checked_add(size as u64)? <= block.size)
        .then(|| block.offset.checked_add(relative))
        .flatten()
}

struct TransferBudget {
    official: bool,
    country: Option<[u8; 3]>,
    balance: i64,
    adjustment: i32,
    weeks: i32,
    wages: i32,
    installments: i32,
    spending: i32,
    capacity: Option<i32>,
    owns_stadium: bool,
    professional: bool,
    continental: bool,
    listed: bool,
    training: u8,
    attendance: i32,
    reputation: i16,
    division_reputation: i16,
    manager_reputation: Option<i16>,
}

struct TransferBudgetInputs {
    saved: TransferBudget,
    prepared: Option<TransferBudget>,
    has_changes: bool,
}

fn budget_country_code(code: [u8; 3], label: &str) -> [u8; 3] {
    match (&code, label) {
        (b"ARG", "Argélia") => *b"ALG",
        (b"IRN", "Irlanda do Norte") => *b"NIR",
        (b"ALE", _) => *b"GER",
        (b"DIN", _) => *b"DEN",
        (b"ESC", _) => *b"SCO",
        (b"EUA", _) => *b"USA",
        (b"ING", _) => *b"ENG",
        (b"PGA", _) => *b"WAL",
        (b"SUE", _) => *b"SWE",
        _ => code,
    }
}

fn budget_before_adjustment(input: &TransferBudget) -> Option<i64> {
    if input.weeks < 0
        || input.training > 20
        || input.reputation < 0
        || input.division_reputation < 0
        || input.attendance < 0
        || input.capacity.is_some_and(|capacity| capacity < 0)
    {
        return None;
    }
    let country = input.country.as_ref();
    let weeks = f64::from(input.weeks);
    let reputation = f64::from(input.reputation);
    let division = i64::from(input.division_reputation);
    let stadium_cost = match input.capacity.map(f64::from) {
        None => 2_500.0,
        Some(capacity) if !input.owns_stadium => capacity * 2.0,
        Some(capacity) if reputation > 5_750.0 => capacity * 1.25,
        Some(capacity) if reputation > 4_250.0 => capacity * 1.15,
        Some(capacity) if reputation > 1_250.0 && input.professional => capacity * 1.05,
        Some(capacity) => capacity,
    };
    let training = i64::from(input.training);
    let training_cost = match training {
        0..=5 => 50 * training,
        6..=15 => 125 * (training - 2),
        _ => 500 * (training - 12),
    };
    let division_factor = match country {
        Some(b"ENG" | b"ITA" | b"ESP") => 5_000,
        Some(b"GER" | b"FRA") => 2_500,
        Some(_) => 750,
        None => 0,
    };
    let continental_factor = match country {
        Some(b"ENG" | b"FRA" | b"GER" | b"ITA" | b"ESP" | b"SCO") => 1.0,
        Some(b"BEL" | b"HOL" | b"NED" | b"POR" | b"SWE" | b"TUR") => 0.65,
        Some(b"DEN" | b"NOR") => 0.35,
        Some(_) => 0.5,
        None => 0.0,
    };
    let payroll =
        (weeks * (f64::from(input.wages) - 2.0 * f64::from(input.installments) / 3.0)) as i64;
    let attendance_factor = if reputation < 4_000.0 { 0.0005 } else { 0.001 };
    let club_factor = if input.owns_stadium { 0.001 } else { 0.0005 };
    let continental_income = if input.professional && input.continental {
        (300.0 * reputation * continental_factor) as i64
    } else {
        0
    };
    let excess_spending = (i64::from(input.spending) - 8_000_000).max(0);
    let change = -payroll
        - (weeks * stadium_cost) as i64
        - i64::from(input.weeks) * (training_cost + i64::from(input.reputation))
        + (weeks * reputation * f64::from(input.attendance) * attendance_factor) as i64
        + (weeks * reputation.powi(2) * club_factor) as i64
        + division_factor * division.pow(2)
        + continental_income
        - excess_spending;
    let mut budget = input.balance.checked_add(change)?;
    if budget > 0 && i128::from(budget) * 10 < i128::from(input.balance) {
        budget = (input.balance / 10).min(2_500_000);
    } else if budget > 0 {
        let manager_factor = input
            .manager_reputation
            .filter(|_| reputation > 0.0)
            .map_or(1.0, |manager| {
                (f64::from(manager) / reputation).clamp(0.5, 1.0)
            });
        let reserve = if country.is_none() || (input.official && country == Some(b"GER")) {
            15_000_000
        } else {
            10_000_000
        };
        let base_threshold = (reputation.powi(2) / 2.0).trunc();
        let mut threshold = (base_threshold * manager_factor * manager_factor) as i64;
        threshold = threshold.max(input.balance.saturating_sub(reserve));
        if input.official
            && (input.listed
                || country.is_none()
                || matches!(
                    country,
                    Some(
                        b"GER"
                            | b"DEN"
                            | b"SCO"
                            | b"USA"
                            | b"FIN"
                            | b"NOR"
                            | b"POR"
                            | b"SWE"
                            | b"TUR"
                    )
                ))
        {
            threshold = threshold.min(50_000_000 - reserve - excess_spending);
        }
        threshold = threshold.max(50_000);
        if budget > threshold {
            budget = threshold + (budget - threshold) / 10;
        }
    }
    Some(budget)
}

fn transfer_budget_floor(input: &TransferBudget) -> Option<i64> {
    (input.reputation > 5_000).then(|| {
        (200 * i64::from(input.reputation) - 1_000_000) * i64::from(input.division_reputation) / 17
    })
}

fn finish_transfer_budget(input: &TransferBudget, mut budget: i64) -> i64 {
    if let Some(floor) = transfer_budget_floor(input).filter(|&floor| budget < floor) {
        budget = floor.max(50_000);
    }
    budget = budget.max(0);
    if !input.official {
        return budget;
    }
    let threshold = match input.country.as_ref() {
        Some(b"ARG" | b"DEN" | b"USA" | b"FIN" | b"IRL" | b"NIR" | b"NOR" | b"WAL" | b"SWE") => {
            let half = budget / 2;
            return half.min(2_500_000) + (half - 2_500_000).max(0) / 10;
        }
        Some(b"BRA") => 2_500_000,
        Some(b"BEL" | b"POR") => 15_000_000,
        Some(b"GER" | b"SCO" | b"FRA" | b"HOL" | b"NED") => 17_500_000,
        _ => return budget,
    };
    budget.min(threshold) + (budget - threshold).max(0) / 4
}

fn project_transfer_budget(input: TransferBudget) -> Option<i64> {
    let adjusted = budget_before_adjustment(&input)?.checked_add(i64::from(input.adjustment))?;
    Some(finish_transfer_budget(&input, adjusted))
}

fn adjustment_for_balance(input: &TransferBudget) -> Option<(i32, i64)> {
    let target = input.balance;
    if target <= 0 {
        return None;
    }
    let base = budget_before_adjustment(input)?;
    let bound = i64::from(BALANCE_LIMIT);
    let budget = |adjustment| Some(finish_transfer_budget(input, base.checked_add(adjustment)?));
    let current = i64::from(input.adjustment).clamp(-bound, bound);
    if budget(current)? == target {
        return Some((current as i32, target));
    }

    // Below the floor the result is constant. Above it the result is nondecreasing.
    let floor_start = transfer_budget_floor(input).map_or(-bound, |floor| {
        floor.saturating_sub(base).clamp(-bound, bound + 1)
    });
    let under_floor = current.min(floor_start - 1);
    let mut candidates = Vec::with_capacity(3);
    if under_floor >= -bound {
        candidates.push((under_floor, budget(under_floor)?));
    }
    if floor_start <= bound {
        let mut low = floor_start;
        let mut high = bound;
        while low < high {
            let middle = low + (high - low) / 2;
            if budget(middle)? < target {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        let estimate = budget(low)?;
        candidates.push((low, estimate));
        if estimate > target && low > floor_start {
            candidates.push((low - 1, budget(low - 1)?));
        }
    }
    candidates
        .into_iter()
        .min_by_key(|&(adjustment, amount)| {
            (
                amount > target,
                amount.abs_diff(target),
                adjustment.abs_diff(current),
            )
        })
        .map(|(adjustment, amount)| (adjustment as i32, amount))
}

#[derive(Default)]
pub struct ClubOverview {
    pub players: usize,
    pub average_ca: Option<f64>,
    pub balance: Option<i64>,
    pub weekly_wages: Option<i32>,
    pub estimated_budget: Option<i64>,
}

impl Session {
    pub fn club_overview(&mut self, id: i32) -> Result<ClubOverview> {
        self.profile_club(id)?;
        let mut overview = ClubOverview::default();
        let mut sum = 0_i64;
        let mut rated = 0_u32;
        for player in &self.players {
            if self.prepared_player_club(player) != Some(id) {
                continue;
            }
            overview.players += 1;
            let abilities = self.pending(player).unwrap_or(player.abilities);
            if let Some(ca) = super::valid_ability(abilities.ca) {
                sum += i64::from(ca);
                rated += 1;
            }
        }
        overview.average_ca = (rated > 0).then(|| sum as f64 / f64::from(rated));
        let row = self.club_profile_row(id)?;
        if let Some((_, finance)) = &row.finance {
            overview.weekly_wages = Some(i32_at(finance, 12));
            overview.balance = self
                .club_profiles
                .edits
                .get(&id)
                .and_then(|fields| fields.get(BALANCE.key))
                .map(|patch| patch.after.as_ref())
                .or_else(|| row.bytes(&BALANCE))
                .and_then(|bytes| bytes.try_into().ok())
                .map(i64::from_le_bytes);
            overview.estimated_budget = self.recruitment_budget(id).ok().flatten();
        }
        Ok(overview)
    }

    pub(super) fn write_stadium_venues(
        &mut self,
        output: &mut File,
        length: u64,
        patches: &mut Vec<Patch>,
    ) -> Result<Option<(Block, Vec<u8>)>> {
        let profiles = &self.club_profiles;
        let Some((block, entry)) = profiles.stadium_venues else {
            return Ok(None);
        };
        let city_nation = |city| profiles.city_nations.get(&city).copied();
        let moved: BTreeMap<_, _> = profiles
            .ground_edits
            .iter()
            .filter_map(|(&stadium, edit)| {
                let old_city = profiles.stadium_data[&stadium][3];
                let new_city = edit.values[3];
                let nation = city_nation(new_city)?;
                (city_nation(old_city) != Some(nation)).then_some((stadium, nation))
            })
            .collect();
        let resized: BTreeSet<_> = profiles
            .ground_edits
            .iter()
            .filter_map(|(&stadium, edit)| {
                (profiles.stadium_data[&stadium][0] != edit.values[0]).then_some(stadium)
            })
            .collect();
        if (moved.is_empty() && resized.is_empty()) || profiles.save_version.is_none() {
            return Ok(None);
        }
        let invalid_table = || invalid("Formato da tabela de seleção de sedes não reconhecido.");
        let mut header = [0; 8];
        if block.size < 21 {
            return Err(invalid_table());
        }
        self.source.seek(SeekFrom::Start(block.offset))?;
        self.source.read_exact(&mut header)?;
        let reservations = u64::from(u32::from_le_bytes(header[4..].try_into().unwrap()));
        let second_header = 8 + reservations * 12;
        if second_header + 13 > block.size {
            return Err(invalid_table());
        }
        self.source
            .seek(SeekFrom::Start(block.offset + second_header))?;
        self.source.read_exact(&mut header)?;
        let count = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
        let allocated = u32::from_le_bytes(header[..4].try_into().unwrap());
        if count > profiles.stadium_data.len()
            || second_header + 13 + count as u64 * 16 != block.size
        {
            return Err(invalid_table());
        }
        let start = block.offset + second_header + 9;
        let mut sort_mode = [0];
        self.source.read_exact(&mut sort_mode)?;
        let group = match sort_mode[0] {
            1 => |row: &[u8; 16]| i32_at(row, 0),
            2 => |row: &[u8; 16]| i32_at(row, 4),
            3 => |_: &[u8; 16]| 0,
            _ => return Err(invalid_table()),
        };
        let mut before = vec![[0; 16]; count];
        for row in &mut before {
            self.source.read_exact(row)?;
        }
        if before
            .windows(2)
            .any(|pair| group(&pair[0]) > group(&pair[1]))
        {
            return Err(invalid_table());
        }
        let eligible_row = |stadium, capacity, city| {
            let nation = city_nation(city)?;
            let country = self.countries.iter().find(|country| country.id == nation)?;
            let ground = profiles.stadiums.get(&stadium)?;
            (country.continent >= 0
                && (!country.active_league || capacity >= 5_000)
                && ground.label != "City of Manchester Stadium")
                .then(|| {
                    let mut row = [0; 16];
                    row[..4].copy_from_slice(&country.id.to_le_bytes());
                    row[4..8].copy_from_slice(&country.continent.to_le_bytes());
                    row[8..12].copy_from_slice(
                        &i32::from(country.national_stadium == stadium).to_le_bytes(),
                    );
                    row[12..].copy_from_slice(&stadium.to_le_bytes());
                    row
                })
        };
        let mut affected_groups = BTreeSet::new();
        let mut after = before.clone();
        for (&stadium, edit) in &profiles.ground_edits {
            if !moved.contains_key(&stadium) && !resized.contains(&stadium) {
                continue;
            }
            let [old_capacity, _, _, old_city, ..] = profiles.stadium_data[&stadium];
            let [capacity, _, _, city, ..] = edit.values;
            let old_eligible = eligible_row(stadium, old_capacity, old_city).is_some();
            let updated = eligible_row(stadium, capacity, city);
            if let Some(index) = after.iter().position(|row| i32_at(row, 12) == stadium) {
                if after[index + 1..]
                    .iter()
                    .any(|row| i32_at(row, 12) == stadium)
                {
                    return Err(invalid_table());
                }
                affected_groups.insert(group(&after[index]));
                match updated {
                    Some(row) if moved.contains_key(&stadium) => {
                        affected_groups.insert(group(&row));
                        after[index] = row;
                    }
                    None if old_eligible => {
                        after.remove(index);
                    }
                    _ => {}
                }
            } else if let Some(row) = updated.filter(|_| !old_eligible) {
                affected_groups.insert(group(&row));
                after.push(row);
            }
        }
        if affected_groups.is_empty() {
            return Ok(None);
        }
        after.sort_by_key(|row| {
            let key = group(row);
            let capacity = if affected_groups.contains(&key) {
                profiles
                    .ground_values(i32_at(row, 12))
                    .map_or(0, |values| values[0])
            } else {
                0
            };
            (key, std::cmp::Reverse(capacity))
        });
        if before.len() == after.len() {
            let first_patch = patches.len();
            patches.extend(
                before
                    .into_iter()
                    .zip(after.iter().copied())
                    .enumerate()
                    .filter(|(_, (old, new))| old != new)
                    .map(|(index, (old, new))| Patch::bytes(start + index as u64 * 16, old, new)),
            );
            if patches.len() == first_patch {
                return Ok(None);
            }
            let mut footer = [0; 4];
            self.source.read_exact(&mut footer)?;
            let mut tail = Vec::with_capacity(13 + after.len() * 16);
            tail.extend(header);
            tail.extend(sort_mode);
            tail.extend(after.into_iter().flatten());
            tail.extend(footer);
            return Ok(Some((block, tail)));
        }
        let new_count = after.len() as u32;
        let size = second_header + 13 + u64::from(new_count) * 16;
        if length
            .checked_add(size)
            .is_none_or(|end| end > u64::from(u32::MAX))
        {
            return Err(invalid_table());
        }
        let mut footer = [0; 4];
        self.source.read_exact(&mut footer)?;
        output.seek(SeekFrom::Start(length))?;
        self.source.seek(SeekFrom::Start(block.offset))?;
        if io::copy(&mut self.source.by_ref().take(second_header), output)? != second_header {
            return Err(invalid_table());
        }
        let mut tail = Vec::with_capacity(13 + after.len() * 16);
        tail.extend(allocated.max(new_count.div_ceil(30) * 30).to_le_bytes());
        tail.extend(new_count.to_le_bytes());
        tail.extend(sort_mode);
        for row in after {
            tail.extend(row);
        }
        tail.extend(footer);
        output.write_all(&tail)?;
        patches.extend([
            Patch::number(entry, block.offset as u32, length as u32),
            Patch::number(entry + 4, block.size as u32, size as u32),
        ]);
        Ok(Some((
            Block {
                offset: length,
                size,
            },
            tail,
        )))
    }

    fn saved_manager_reputation(&mut self, manager: i32) -> Result<Option<i16>> {
        let (Some(staff), Some(nonplayers)) = (
            self.club_profiles.staff_block,
            self.club_profiles.nonplayer_block,
        ) else {
            return Ok(None);
        };
        let Some(position) = indexed_record_position(staff, manager, STAFF_SIZE) else {
            return Ok(None);
        };
        let mut person = [0; STAFF_SIZE];
        self.source.seek(SeekFrom::Start(position))?;
        self.source.read_exact(&mut person)?;
        if i32_at(&person, 0) != manager {
            return Ok(None);
        }
        let nonplayer = i32_at(&person, 105);
        let Some(position) = indexed_record_position(nonplayers, nonplayer, 68) else {
            return Ok(None);
        };
        let mut attributes = [0; 12];
        self.source.seek(SeekFrom::Start(position))?;
        self.source.read_exact(&mut attributes)?;
        Ok((i32_at(&attributes, 0) == nonplayer)
            .then(|| i16::from_le_bytes([attributes[10], attributes[11]])))
    }

    fn club_budget_weeks(&mut self, id: i32, row: &ClubRecord, nation: i32) -> Result<Option<i32>> {
        if !row.finance_status_known || row.board.is_none() {
            return Ok(None);
        }
        let chairman = self.club_profiles.chairman_swaps.get(&id).map_or_else(
            || i32_at(&row.club, CHAIRMAN_SLOT),
            |swap| swap.slots[1].staff,
        );
        self.transfer_budget_weeks(chairman, nation)
    }

    fn installment_reserve_delta(&self, id: i32, rows: &[PendingInstallment]) -> i64 {
        rows.iter()
            .filter_map(|entry| {
                let edit = self.club_profiles.installments.get(&entry.offset)?;
                let sign = if entry.seller == id { 1 } else { -1 };
                Some(i64::from(edit.reserve_delta) * sign)
            })
            .sum()
    }

    pub(super) fn recruitment_budget(&mut self, id: i32) -> Result<Option<i64>> {
        let nation = self.profile_club(id)?.nation;
        let row = self.club_profile_row(id)?;
        let weeks = self.club_budget_weeks(id, &row, nation)?;
        let installments = self.transfer_installments(id).unwrap_or_default();
        let delta = self.installment_reserve_delta(id, installments);
        let [saved, prepared] = self.transfer_budget_estimates(id, &row, weeks, delta)?;
        Ok(prepared.or(saved).map(|amount| amount.max(0)))
    }

    fn transfer_budget_estimates(
        &mut self,
        id: i32,
        row: &ClubRecord,
        effective_weeks: Option<i32>,
        installment_reserve_delta: i64,
    ) -> Result<[Option<i64>; 2]> {
        if i32_at(&row.club, 87) == -1 {
            let Some((_, finance)) = &row.finance else {
                return Ok([None, None]);
            };
            if self.club_profiles.save_version.is_none() || !row.finance_status_known {
                return Ok([None, None]);
            }
            let balance = i64::from_le_bytes(finance[..8].try_into().unwrap());
            let prepared = self
                .club_profiles
                .edits
                .get(&id)
                .and_then(|edits| edits.get(BALANCE.key))
                .map(|patch| i64::from_le_bytes(patch.after.as_ref().try_into().unwrap()));
            return Ok([
                (balance >= 0).then_some(balance),
                prepared.filter(|&balance| balance >= 0),
            ]);
        }
        Ok(self
            .transfer_budget_inputs(id, row, effective_weeks, installment_reserve_delta)?
            .map_or([None, None], |inputs| {
                [
                    project_transfer_budget(inputs.saved),
                    inputs.prepared.and_then(project_transfer_budget),
                ]
            }))
    }

    pub fn club_transfer_budget_goal(
        &mut self,
        id: i32,
        balance: i64,
    ) -> Result<Option<(i32, i64)>> {
        let row = self.club_profile_row(id)?;
        let club = self.profile_club(id)?;
        if !self
            .club_profiles
            .editable(club, &row, &TRANSFER_BUDGET_ADJUSTMENT)
        {
            return Ok(None);
        }
        let weeks = self.club_budget_weeks(id, &row, club.nation)?;
        let installments = self.transfer_installments(id).unwrap_or_default();
        let delta = self.installment_reserve_delta(id, installments);
        let Some(inputs) = self.transfer_budget_inputs(id, &row, weeks, delta)? else {
            return Ok(None);
        };
        let Some(mut input) = (if inputs.has_changes {
            inputs.prepared
        } else {
            Some(inputs.saved)
        }) else {
            return Ok(None);
        };
        if balance != input.balance && balance > i64::from(BALANCE_LIMIT) {
            return Ok(None);
        }
        input.balance = balance;
        Ok(adjustment_for_balance(&input))
    }

    fn transfer_budget_inputs(
        &mut self,
        id: i32,
        row: &ClubRecord,
        effective_weeks: Option<i32>,
        installment_reserve_delta: i64,
    ) -> Result<Option<TransferBudgetInputs>> {
        let (Some(version), Some((_, finance))) = (self.club_profiles.save_version, &row.finance)
        else {
            return Ok(None);
        };
        if !row.finance_status_known {
            return Ok(None);
        }
        let club = &row.club;
        let money = |offset| i64::from_le_bytes(finance[offset..offset + 8].try_into().unwrap());
        let balance = money(0);
        let edits = self.club_profiles.edits.get(&id);
        let prepared_balance = edits
            .and_then(|edits| edits.get(BALANCE.key))
            .map(|patch| i64::from_le_bytes(patch.after.as_ref().try_into().unwrap()));
        let prepared_adjustment = edits
            .and_then(|edits| edits.get(TRANSFER_BUDGET_ADJUSTMENT.key))
            .map(|patch| i32_at(&patch.after, 0));
        let prepared_money = |key| {
            edits
                .and_then(|edits| edits.get(key))
                .map(|patch| i64::from_le_bytes(patch.after.as_ref().try_into().unwrap()))
        };
        let prepared_expenses = prepared_money("transfer_expenses");
        let prepared_income = prepared_money("transfer_income");
        let division = i32_at(club, 87);
        let Some((_, board)) = &row.board else {
            return Ok(None);
        };
        let Some(&division_reputation) = self.club_profiles.division_reputations.get(&division)
        else {
            return Ok(None);
        };
        let prepared_division = self
            .club(id)
            .map_or(division, |club| self.effective_club_division(club));
        let nation = i32_at(club, 83);
        let country = self
            .countries
            .iter()
            .find(|country| country.id == nation)
            .map(|country| budget_country_code(country.code, &country.label));
        let chairman_changed = self.club_profiles.chairman_swaps.contains_key(&id);
        let saved_weeks = if chairman_changed {
            self.transfer_budget_weeks(i32_at(club, CHAIRMAN_SLOT), nation)?
        } else {
            effective_weeks
        };
        let Some(weeks) = saved_weeks else {
            return Ok(None);
        };
        let manager = i32_at(club, MANAGER_SLOT);
        let manager_reputation = self.saved_manager_reputation(manager)?;
        if manager != -1 && manager_reputation.is_none() {
            return Ok(None);
        }
        let stadium = i32_at(club, 105);
        let capacity = if stadium == -1 {
            None
        } else if let Some(values) = self.club_profiles.stadium_data.get(&stadium) {
            Some(values[0])
        } else {
            return Ok(None);
        };
        let net_spending = |expenses: i64, income: i64| {
            expenses
                .checked_sub(income)
                .and_then(|value| i32::try_from(value.max(0)).ok())
        };
        let Some(spending) = net_spending(money(272), money(280)) else {
            return Ok(None);
        };
        let saved = TransferBudget {
            official: matches!(version, ClubSaveVersion::Official),
            country,
            balance,
            adjustment: i32_at(board, 40),
            weeks,
            wages: i32_at(finance, 12),
            installments: i32_at(finance, INSTALLMENT_RESERVE),
            spending,
            capacity,
            owns_stadium: club[109] != 0,
            professional: club[100] == 1,
            continental: i32_at(club, 475) != -1,
            listed: club[130] != 0,
            training: club[127],
            attendance: i32_at(club, 115),
            reputation: i16::from_le_bytes([club[128], club[129]]),
            division_reputation,
            manager_reputation,
        };
        let incoming_manager = self
            .club_profiles
            .managers
            .as_ref()
            .and_then(|market| market.incoming_manager(id));
        let effective_manager_reputation = if let Some(manager) = incoming_manager {
            self.saved_manager_reputation(manager)?
        } else {
            saved.manager_reputation
        };
        let mut prepared_club = *club;
        let mut club_inputs_changed = false;
        if let Some(edits) = self.club_profiles.edits.get(&id) {
            for (key, offset) in [
                (MAIN_STADIUM.key, MAIN_STADIUM.offset),
                (STADIUM_OWNERSHIP.key, STADIUM_OWNERSHIP.offset),
                (PROFESSIONAL_STATUS.key, PROFESSIONAL_STATUS.offset),
                (REPUTATION.key, REPUTATION.offset),
                ("attendance", 115),
                ("training", 127),
                ("public_listing", 130),
            ] {
                if let Some(patch) = edits.get(key) {
                    prepared_club[offset..offset + patch.after.len()].copy_from_slice(&patch.after);
                    club_inputs_changed = true;
                }
            }
        }
        let prepared_stadium = i32_at(&prepared_club, MAIN_STADIUM.offset);
        let prepared_capacity = self
            .club_profiles
            .ground_values(prepared_stadium)
            .map(|values| values[0]);
        let has_changes = prepared_balance.is_some()
            || prepared_adjustment.is_some()
            || chairman_changed
            || incoming_manager.is_some()
            || prepared_division != division
            || prepared_expenses.is_some()
            || prepared_income.is_some()
            || installment_reserve_delta != 0
            || club_inputs_changed
            || capacity != prepared_capacity;
        let prepared = if has_changes
            && (incoming_manager.is_none() || effective_manager_reputation.is_some())
            && (prepared_stadium == -1 || prepared_capacity.is_some())
        {
            effective_weeks.and_then(|weeks| {
                let division_reputation = *self
                    .club_profiles
                    .division_reputations
                    .get(&prepared_division)?;
                let installments =
                    i32::try_from(i64::from(saved.installments) + installment_reserve_delta)
                        .ok()?;
                let spending = net_spending(
                    prepared_expenses.unwrap_or_else(|| money(272)),
                    prepared_income.unwrap_or_else(|| money(280)),
                )?;
                Some(TransferBudget {
                    balance: prepared_balance.unwrap_or(saved.balance),
                    adjustment: prepared_adjustment.unwrap_or(saved.adjustment),
                    weeks,
                    manager_reputation: effective_manager_reputation,
                    installments,
                    spending,
                    capacity: prepared_capacity,
                    owns_stadium: prepared_club[109] != 0,
                    professional: prepared_club[100] == 1,
                    listed: prepared_club[130] != 0,
                    training: prepared_club[127],
                    attendance: i32_at(&prepared_club, 115),
                    reputation: i16::from_le_bytes([prepared_club[128], prepared_club[129]]),
                    division_reputation,
                    ..saved
                })
            })
        } else {
            None
        };
        Ok(Some(TransferBudgetInputs {
            saved,
            prepared,
            has_changes,
        }))
    }

    fn transfer_budget_weeks(&mut self, chairman: i32, nation: i32) -> Result<Option<i32>> {
        let (Some(staff), Some(nonplayers)) = (
            self.club_profiles.staff_block,
            self.club_profiles.nonplayer_block,
        ) else {
            return Ok(None);
        };
        let staff_weeks = match chairman {
            -1 => 16,
            chairman => {
                let Some(position) = indexed_record_position(staff, chairman, STAFF_SIZE) else {
                    return Ok(None);
                };
                let mut person = [0; STAFF_SIZE];
                self.source.seek(SeekFrom::Start(position))?;
                self.source.read_exact(&mut person)?;
                if i32_at(&person, 0) != chairman {
                    return Ok(None);
                }
                let nonplayer = i32_at(&person, 105);
                if nonplayer == -1 {
                    16
                } else {
                    let Some(position) = indexed_record_position(nonplayers, nonplayer, 68) else {
                        return Ok(None);
                    };
                    let mut attributes = [0; 16];
                    self.source.seek(SeekFrom::Start(position))?;
                    self.source.read_exact(&mut attributes)?;
                    if i32_at(&attributes, 0) != nonplayer {
                        return Ok(None);
                    }
                    let business = i32::from(attributes[15] as i8);
                    let ambition = i32::from(person[87] as i8);
                    6 + business - (ambition - 15).max(0)
                }
            }
        };
        let german_club = self.countries.iter().any(|country| {
            country.id == nation && budget_country_code(country.code, &country.label) == *b"GER"
        });
        Ok(Some(staff_weeks + if german_club { 5 } else { 0 }))
    }

    fn roster_payroll(&self, id: i32, club: &[u8]) -> Option<ContractPayroll> {
        let mut payroll = ContractPayroll::default();
        let roster = &club[super::CLUB_ROSTER_OFFSET..][..4 * super::CLUB_ROSTER_SIZE];
        for slot in roster.as_chunks::<4>().0 {
            let staff = i32_at(slot, 0);
            if staff == -1 {
                continue;
            }
            let player = self.player(self.person(staff)?.record_player?).ok()?;
            let primary = player.contracts.primary?;
            let loan = player.contracts.loan;
            let pending_share = self
                .loan_edits
                .get(&player.id)
                .and_then(|edit| edit.options.wage_share);
            if primary.club == id {
                let raw = primary.terms?.raw;
                let draft = self.contract_edits.get(&player.id).unwrap_or(&raw);
                let share = match loan {
                    Some(loan) => loan.loan_period?.wage_share,
                    None if player.no_loan_link => 0,
                    None => return None,
                };
                if share < 0 {
                    return None;
                }
                payroll.add(
                    i32_at(&raw, 0).checked_sub(share)?,
                    i32_at(draft, 0).checked_sub(pending_share.unwrap_or(share))?,
                )?;
            } else {
                let loan = loan.filter(|loan| loan.club == id)?.loan_period?;
                payroll.add(loan.wage_share, pending_share.unwrap_or(loan.wage_share))?;
            }
        }
        Some(payroll)
    }

    fn staff_payroll(&self, id: i32, club: &[u8]) -> Option<ContractPayroll> {
        let mut payroll = ContractPayroll::default();
        // The wage bill routine scans the coach, scout and physiotherapist slots.
        for slot in
            staff_role_slots(club).filter(|slot| matches!(slot.job, 8..=10) && slot.staff != -1)
        {
            let contract = self
                .club_staff_contracts
                .get(&slot.staff)
                .filter(|contract| contract.club == id)?;
            let before = i32_at(&contract.terms?.raw, 0);
            let after = if self
                .club_profiles
                .staff_releases
                .get(&id)
                .is_some_and(|edit| edit.staff == slot.staff)
            {
                0
            } else {
                self.club_profiles
                    .staff_terms
                    .get(&(id, slot.staff, StaffTerm::Wage))
                    .map_or(before, |patch| i32_at(&patch.after, 0))
            };
            payroll.add(before, after)?;
        }
        Some(payroll)
    }

    pub fn stage_club_transfer_clause(&mut self, club: i32, id: u64, value: i32) -> Result<()> {
        self.stage_club_transfer_clause_terms(club, id, value, None)
    }

    pub fn stage_club_transfer_clause_terms(
        &mut self,
        club: i32,
        id: u64,
        value: i32,
        games: Option<u8>,
    ) -> Result<()> {
        let unavailable = || invalid("Cláusula indisponível para edição.");
        let original = self
            .release_queue
            .as_ref()
            .and_then(|(queue, _)| queue.completed_clauses())
            .and_then(|rows| rows.iter().copied().find(|row| row.offset == id))
            .ok_or_else(unavailable)?;
        let payer = self
            .editable_transfer_clause_payer(original)
            .filter(|&payer| [payer, original.recipient].contains(&club))
            .ok_or_else(unavailable)?;
        let current = self
            .club_profiles
            .completed_clause_terms(id)
            .unwrap_or(original.terms);
        let terms = current.with_value(value, games).ok_or_else(|| {
            invalid("Use um percentual entre 1 e 100 ou um valor positivo em libras.")
        })?;
        self.validate_transfer_clause_games(original, terms)?;
        if terms == original.terms {
            self.club_profiles.completed_clauses.remove(&id);
        } else {
            self.club_profiles.completed_clauses.insert(
                id,
                CompletedClauseEdit {
                    original,
                    terms,
                    payer,
                    initiator: club,
                },
            );
        }
        Ok(())
    }

    pub(super) fn validate_completed_clause_edits(&self) -> Result<()> {
        for edit in self.club_profiles.completed_clauses.values() {
            self.validate_transfer_clause_games(edit.original, edit.terms)?;
        }
        Ok(())
    }

    fn editable_staff_contract(&self, club: &Club, staff: i32) -> Option<ContractState> {
        let contract = *self.club_staff_contracts.get(&staff)?;
        (club.indexed
            && contract.club == club.id
            && contract.duration_available()
            && contract.scheduled_slot.is_none())
        .then_some(contract)
    }

    fn can_edit_staff_end(&self, contract: ContractState) -> bool {
        contract.unflagged_fixed_term()
            && self
                .current_date
                .zip(contract.ends_on)
                .is_some_and(|(today, end)| end > today)
    }

    fn can_swap_staff_member(&self, club: i32, row: &[u8], staff: i32, job: u8) -> bool {
        self.person(staff).is_some_and(|person| {
            person.club == Some(club)
                && person.job == job
                && person.record_player.is_none()
                && self
                    .club_staff_contracts
                    .get(&staff)
                    .is_some_and(|contract| contract.club == club)
        }) && staff_slot_offsets()
            .filter(|&offset| i32_at(row, offset) == staff)
            .count()
            == 1
    }

    fn linked_club_staff(&mut self, id: i32) -> Result<Option<LinkedClubStaff>> {
        let club = self.profile_club(id)?;
        if !club.indexed {
            return Ok(None);
        }
        if !club.has_linked_team {
            return Ok(Some(LinkedClubStaff::default()));
        }
        let Some(partner) = self
            .linked_team(id)
            .and_then(|link| self.club(link.partner))
            .filter(|other| other.indexed && other.id != id)
        else {
            return Ok(None);
        };
        let (partner_id, offset) = (partner.id, partner.offset);
        let mut row = [0; CLUB_SIZE];
        self.source.seek(SeekFrom::Start(offset))?;
        self.source.read_exact(&mut row)?;
        if i32_at(&row, 0) != partner_id {
            return Ok(None);
        }
        let mut linked = LinkedClubStaff {
            members: staff_slot_offsets()
                .map(|slot| i32_at(&row, slot))
                .filter(|&staff| staff >= 0)
                .collect(),
            ..Default::default()
        };
        for slot in staff_role_slots(&row).filter(|slot| slot.staff != -1) {
            *linked.occupied_roles.entry(slot.job).or_default() += 1;
        }
        if let Some(edit) = self.club_profiles.staff_roles.get(&partner_id)
            && let [_, target] = edit.slots
            && target.staff == -1
        {
            // Also reserve the destination. The original role may be restored by undo.
            *linked.occupied_roles.entry(target.job).or_default() += 1;
        }
        if let Some(edit) = &self.club_profiles.staff_club_move
            && edit.clubs[1] == partner_id
            && let Some(person) = self.person(edit.staff)
        {
            linked.members.push(edit.staff);
            *linked.occupied_roles.entry(person.job).or_default() += 1;
        }
        if let Some(release) = self.club_profiles.staff_releases.get(&partner_id)
            && let Some(position) = linked.members.iter().position(|&id| id == release.staff)
        {
            linked.members.remove(position);
            if let Some(person) = self.person(release.staff)
                && let Some(count) = linked.occupied_roles.get_mut(&person.job)
            {
                *count = count.saturating_sub(1);
            }
        }
        if let Some(hire) = self.club_profiles.staff_hires.get(&partner_id)
            && let Some(person) = self.person(hire.staff)
        {
            linked.members.push(hire.staff);
            *linked.occupied_roles.entry(person.job).or_default() += 1;
        }
        Ok(Some(linked))
    }

    fn staff_role_targets<'a>(
        &'a self,
        club: i32,
        row: &'a [u8],
        linked_staff: &'a [i32],
    ) -> impl Iterator<Item = StaffRoleSlot> + 'a {
        staff_role_slots(row).filter(move |slot| {
            !linked_staff.contains(&slot.staff)
                && self.can_swap_staff_member(club, row, slot.staff, slot.job)
        })
    }

    pub fn stage_club_staff_role_swap(&mut self, id: i32, member: i32) -> Result<()> {
        self.stage_staff_role_exchange(id, None, StaffRoleDestination::Member(member))
    }

    pub fn stage_club_staff_role_exchange(
        &mut self,
        id: i32,
        first: i32,
        second: i32,
    ) -> Result<()> {
        self.stage_staff_role_exchange(id, Some(first), StaffRoleDestination::Member(second))
    }

    pub fn stage_club_staff_role_move(&mut self, id: i32, staff: i32, job: u8) -> Result<()> {
        self.stage_staff_role_exchange(id, Some(staff), StaffRoleDestination::Vacancy(job))
    }

    fn chairman_swap_slots(
        &self,
        id: i32,
        row: &[u8],
        linked: &LinkedClubStaff,
    ) -> Option<(StaffRoleSlot, impl Iterator<Item = StaffRoleSlot>)> {
        if self.club_profiles.save_version.is_none() || self.club_profiles.has_chairman_swap(id) {
            return None;
        }
        let slot = move |offset, role: &'static str, jobs: std::ops::RangeInclusive<u8>| {
            let staff = i32_at(row, offset);
            let person = self.person(staff)?;
            (person.club == Some(id)
                && person.record_player.is_none()
                && jobs.contains(&person.job)
                && !linked.members.contains(&staff)
                && staff_slot_offsets()
                    .filter(|&offset| i32_at(row, offset) == staff)
                    .count()
                    == 1)
                .then_some(StaffRoleSlot {
                    staff,
                    offset,
                    job: person.job,
                    role,
                })
        };
        let chairman = slot(CHAIRMAN_SLOT, "Presidente", 1..=1)?;
        let directors = DIRECTOR_SLOTS
            .into_iter()
            .filter_map(move |offset| slot(offset, "Diretor", 2..=4));
        Some((chairman, directors))
    }

    pub fn stage_club_chairman_swap(&mut self, id: i32, director: i32) -> Result<()> {
        let unavailable = || {
            invalid(
                "Escolha um diretor com vínculo confirmado para trocar de cargo com o presidente.",
            )
            .at("chairman_swap")
        };
        let club_offset = self.profile_club(id)?.offset;
        let linked = self.linked_club_staff(id)?.ok_or_else(unavailable)?;
        let row = self.club_profile_row(id)?.club;
        let (chairman, director) = {
            let (chairman, mut directors) = self
                .chairman_swap_slots(id, &row, &linked)
                .ok_or_else(unavailable)?;
            (
                chairman,
                directors
                    .find(|slot| slot.staff == director)
                    .ok_or_else(unavailable)?,
            )
        };
        let edit = self.staff_role_patches(id, club_offset, chairman, director, unavailable)?;
        self.club_profiles.chairman_swaps.insert(id, edit);
        Ok(())
    }

    fn staff_club_destination(
        &mut self,
        target: i32,
        staff: i32,
        job: u8,
    ) -> Result<Option<StaffRoleSlot>> {
        let club = self.profile_club(target)?;
        if !club.indexed || self.club_profiles.has_staff_role_exchange(target) {
            return Ok(None);
        }
        let offset = club.offset;
        let Some(linked) = self.linked_club_staff(target)? else {
            return Ok(None);
        };
        let mut row = [0; CLUB_SIZE];
        self.source.seek(SeekFrom::Start(offset))?;
        self.source.read_exact(&mut row)?;
        if i32_at(&row, 0) != target
            || linked.members.contains(&staff)
            || staff_slot_offsets().any(|slot| i32_at(&row, slot) == staff)
        {
            return Ok(None);
        }
        Ok(available_staff_roles(&row, &linked).find(|slot| slot.job == job))
    }

    pub fn find_staff_club_destinations(
        &mut self,
        source: i32,
        staff: i32,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<ClubOption>> {
        let query = fold_search(query);
        let mut result = Page {
            total: 0,
            items: Vec::new(),
        };
        let from = self.profile_club(source)?;
        let Some(contract) = self.editable_staff_contract(from, staff) else {
            return Ok(result);
        };
        if !self.can_edit_staff_end(contract)
            || self.club_profiles.save_version.is_none()
            || self.club_profiles.staff_club_move.is_some()
            || self.club_profiles.has_staff_role_exchange(source)
            || self
                .club_profiles
                .staff_terms
                .keys()
                .any(|&(_, id, _)| id == staff)
        {
            return Ok(result);
        }
        let Some(linked) = self.linked_club_staff(source)? else {
            return Ok(result);
        };
        let row = self.club_profile_row(source)?.club;
        let Some(old_slot) = self
            .staff_role_targets(source, &row, &linked.members)
            .find(|slot| slot.staff == staff)
        else {
            return Ok(result);
        };
        let candidates: Vec<_> = self
            .clubs
            .iter()
            .filter(|club| club.id != source && club.indexed && club.search.contains(&query))
            .map(|club| club.id)
            .collect();
        for target in candidates {
            if self
                .staff_club_destination(target, staff, old_slot.job)?
                .is_some()
            {
                if result.total >= start && result.items.len() < limit.min(100) {
                    result.items.push(ClubOption {
                        id: target,
                        label: self.profile_club(target)?.name.clone(),
                        detail: None,
                    });
                }
                result.total += 1;
            }
        }
        Ok(result)
    }

    fn staff_hiring_available(&self, club: i32) -> bool {
        self.club_profiles.save_version.is_some()
            && self.current_date.is_some()
            && self.general_links.is_some()
            && self.accepted_offers.is_some()
            && !self.club_profiles.has_staff_role_exchange(club)
    }

    fn staff_hire_link(&mut self, staff: i32) -> Result<Option<u64>> {
        if self
            .club_profiles
            .staff_attributes
            .contains_key(&(staff, staff_profile::PREFERRED_ROLE))
        {
            return Ok(None);
        }
        self.staff_unattached_link(staff)
    }

    fn staff_unattached_link(&mut self, staff: i32) -> Result<Option<u64>> {
        if self
            .club_profiles
            .staff_hires
            .values()
            .any(|hire| hire.staff == staff)
            || !self
                .accepted_offers
                .as_ref()
                .is_some_and(|offers| !offers.contains(staff))
        {
            return Ok(None);
        }
        let Some(link) = self
            .general_links
            .zip(u64::try_from(staff).ok())
            .filter(|&(_, ordinal)| {
                self.club_profiles
                    .staff_block
                    .is_some_and(|block| ordinal < block.size / STAFF_SIZE as u64)
            })
            .and_then(|(base, ordinal)| base.checked_add(ordinal.checked_mul(LINK_SIZE as u64)?))
        else {
            return Ok(None);
        };
        let mut references = [0; 8];
        self.source.seek(SeekFrom::Start(link))?;
        self.source.read_exact(&mut references)?;
        Ok((references == [u8::MAX; 8]).then_some(link))
    }

    pub fn find_staff_hires(
        &mut self,
        club: i32,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<ClubOption>> {
        let mut page = Page {
            total: 0,
            items: Vec::new(),
        };
        if !self.staff_hiring_available(club) {
            return Ok(page);
        }
        let Some(linked) = self.linked_club_staff(club)? else {
            return Ok(page);
        };
        let row = self.club_profile_row(club)?.club;
        let vacancies: BTreeMap<_, _> = available_staff_roles(&row, &linked)
            .map(|slot| (slot.job, slot.role))
            .collect();
        let query = fold_search(query);
        let candidates: Vec<_> = self
            .people
            .iter()
            .filter(|person| {
                person.club.is_none()
                    && person.record_player.is_none()
                    && vacancies.contains_key(&person.job)
                    && person.search.contains(&query)
            })
            .map(|person| person.id)
            .collect();
        for staff in candidates {
            if self.staff_hire_link(staff)?.is_none() {
                continue;
            }
            if page.total >= start && page.items.len() < limit.min(100) {
                let person = self.person(staff).unwrap();
                page.items.push(ClubOption {
                    id: staff,
                    label: person.name.clone(),
                    detail: Some(vacancies[&person.job].into()),
                });
            }
            page.total += 1;
        }
        Ok(page)
    }

    pub fn stage_staff_hire(
        &mut self,
        target: i32,
        staff: i32,
        wage: i32,
        end: &str,
    ) -> Result<()> {
        let unavailable = || {
            invalid("Escolha um integrante sem clube, uma vaga e termos de contrato válidos.")
                .at("staff_hire")
        };
        if !self.staff_hiring_available(target) || !(0..=MAX_WAGE).contains(&wage) {
            return Err(unavailable());
        }
        let today = self.current_date.ok_or_else(unavailable)?;
        let end = Date::parse(end)
            .ok()
            .filter(|end| *end > today)
            .ok_or_else(unavailable)?;
        let job = self
            .person(staff)
            .filter(|person| person.club.is_none() && person.record_player.is_none())
            .map(|person| person.job)
            .ok_or_else(unavailable)?;
        let (staff_offset, staff_row) = self.read_staff_role_record(-1, staff, job, unavailable)?;
        let link = self.staff_hire_link(staff)?.ok_or_else(unavailable)?;
        let vacancy = self
            .staff_club_destination(target, staff, job)?
            .ok_or_else(unavailable)?;
        let club_offset = self.profile_club(target)?.offset;
        let mut contract = [0; CONTRACT_SIZE];
        contract[0..4].copy_from_slice(&staff.to_le_bytes());
        contract[4..8].copy_from_slice(&target.to_le_bytes());
        contract[12..16].copy_from_slice(&wage.to_le_bytes());
        contract[16..28].fill(u8::MAX);
        contract[37..45].copy_from_slice(&today.encode());
        contract[45..53].copy_from_slice(&end.encode());
        // Fixed-term, full-time record observed in the Chicago Fire hiring.
        contract[53..58].copy_from_slice(&[2, 0, 2, 0xec, 0xf9]);
        contract[74..78].fill(u8::MAX);
        contract[78..80].copy_from_slice(&[4, 0x5a]);
        let mut employment: [u8; 20] = [0; 20];
        employment[..8].copy_from_slice(&today.encode());
        employment[8..16].copy_from_slice(&end.encode());
        employment[16..].copy_from_slice(&wage.to_le_bytes());
        let patches = vec![
            Patch::bytes(
                club_offset + vacancy.offset as u64,
                (-1i32).to_le_bytes(),
                staff.to_le_bytes(),
            ),
            Patch::bytes(
                staff_offset + STAFF_CLUB_OFFSET as u64,
                (-1i32).to_le_bytes(),
                target.to_le_bytes(),
            ),
            Patch::bytes(
                staff_offset + 62,
                staff_row[62..82].try_into().unwrap(),
                employment,
            ),
        ];
        self.club_profiles.staff_hires.insert(
            target,
            StaffHire {
                slot: vacancy.offset,
                staff,
                link,
                contract,
                patches,
            },
        );
        Ok(())
    }

    pub fn stage_staff_club_move(&mut self, source: i32, target: i32, staff: i32) -> Result<()> {
        let unavailable = || {
            invalid("Escolha um integrante da comissão com contrato ativo e um clube com vaga para o cargo.")
                .at("staff_club_move")
        };
        if source == target
            || self.club_profiles.save_version.is_none()
            || self.club_profiles.staff_club_move.is_some()
            || [source, target]
                .into_iter()
                .any(|id| self.club_profiles.has_staff_role_exchange(id))
        {
            return Err(unavailable());
        }
        let from = self.profile_club(source)?;
        let to = self.profile_club(target)?;
        let club_offsets = [from.offset, to.offset];
        let contract = self
            .editable_staff_contract(from, staff)
            .ok_or_else(unavailable)?;
        if !self.can_edit_staff_end(contract)
            || self
                .club_profiles
                .staff_terms
                .keys()
                .any(|&(_, id, _)| id == staff)
        {
            return Err(unavailable());
        }

        let from_link = self.linked_club_staff(source)?.ok_or_else(unavailable)?;
        let from_row = self.club_profile_row(source)?.club;
        let old_slot = self
            .staff_role_targets(source, &from_row, &from_link.members)
            .find(|slot| slot.staff == staff)
            .ok_or_else(unavailable)?;
        let new_slot = self
            .staff_club_destination(target, staff, old_slot.job)?
            .ok_or_else(unavailable)?;
        let (staff_offset, row) =
            self.read_staff_role_record(source, staff, old_slot.job, unavailable)?;
        let today = self.current_date.ok_or_else(unavailable)?.encode();
        let terms = contract.terms.ok_or_else(unavailable)?;
        let mut patches = vec![
            Patch::bytes(
                club_offsets[0] + old_slot.offset as u64,
                staff.to_le_bytes(),
                (-1i32).to_le_bytes(),
            ),
            Patch::bytes(
                club_offsets[1] + new_slot.offset as u64,
                (-1i32).to_le_bytes(),
                staff.to_le_bytes(),
            ),
            Patch::bytes(
                staff_offset + STAFF_CLUB_OFFSET as u64,
                source.to_le_bytes(),
                target.to_le_bytes(),
            ),
            Patch::bytes(
                contract.offset + 4,
                source.to_le_bytes(),
                target.to_le_bytes(),
            ),
        ];
        for (offset, before) in [
            (staff_offset + 62, &row[62..70]),
            (contract.offset + 37, &terms.raw[25..33]),
        ] {
            if before != today {
                patches.push(Patch::bytes(offset, before.try_into().unwrap(), today));
            }
        }
        self.club_profiles.staff_club_move = Some(StaffClubMove {
            clubs: [source, target],
            slots: [old_slot.offset, new_slot.offset],
            staff,
            patches,
        });
        Ok(())
    }

    fn stage_staff_role_exchange(
        &mut self,
        id: i32,
        first: Option<i32>,
        destination: StaffRoleDestination,
    ) -> Result<()> {
        let unavailable = || {
            invalid(
                "Escolha um integrante da comissão vinculado ao clube e com contrato reconhecido.",
            )
            .at("staff_role_swap")
        };
        let club = self.profile_club(id)?;
        let vacant_supported = self.club_profiles.save_version.is_some();
        if self.club_profiles.has_staff_role_exchange(id) {
            return Err(
                invalid("Desfaça a alteração de cargo pendente para preparar outra.")
                    .at("staff_role_swap"),
            );
        }
        let club_offset = club.offset;
        let linked_staff = self.linked_club_staff(id)?.ok_or_else(unavailable)?;
        let row = self.club_profile_row(id)?.club;
        let first = first.unwrap_or_else(|| i32_at(&row, ASSISTANT_SLOT));
        let find = |staff| {
            self.staff_role_targets(id, &row, &linked_staff.members)
                .find(|slot| slot.staff == staff)
                .ok_or_else(unavailable)
        };
        let left = find(first)?;
        let right = match destination {
            StaffRoleDestination::Member(second) => find(second)?,
            StaffRoleDestination::Vacancy(job)
                if vacant_supported
                    && self
                        .editable_staff_contract(self.profile_club(id)?, left.staff)
                        .is_some() =>
            {
                available_staff_roles(&row, &linked_staff)
                    .find(|slot| slot.job == job)
                    .ok_or_else(|| {
                        invalid("Escolha um cargo com vaga livre.").at("staff_role_swap")
                    })?
            }
            StaffRoleDestination::Vacancy(_) => return Err(unavailable()),
        };
        if left.job == right.job {
            return Err(invalid("Escolha um cargo diferente do atual.").at("staff_role_swap"));
        }
        let edit = self.staff_role_patches(id, club_offset, left, right, unavailable)?;
        self.club_profiles.staff_roles.insert(id, edit);
        Ok(())
    }

    fn read_staff_role_record(
        &mut self,
        id: i32,
        staff: i32,
        job: u8,
        unavailable: impl Fn() -> crate::Error,
    ) -> Result<(u64, [u8; STAFF_SIZE])> {
        let block = self.club_profiles.staff_block.ok_or_else(&unavailable)?;
        let relative = u64::try_from(staff)
            .ok()
            .and_then(|id| id.checked_mul(STAFF_SIZE as u64))
            .filter(|offset| {
                offset
                    .checked_add(STAFF_SIZE as u64)
                    .is_some_and(|end| end <= block.size)
            })
            .ok_or_else(&unavailable)?;
        let offset = block
            .offset
            .checked_add(relative)
            .ok_or_else(&unavailable)?;
        let mut row = [0; STAFF_SIZE];
        self.source.seek(SeekFrom::Start(offset))?;
        self.source.read_exact(&mut row)?;
        if i32_at(&row, 0) != staff
            || i32_at(&row, STAFF_CLUB_OFFSET) != id
            || i32_at(&row, STAFF_PLAYER_OFFSET) != -1
            || row[STAFF_JOB] != job
        {
            return Err(unavailable());
        }
        Ok((offset, row))
    }

    fn staff_role_patches(
        &mut self,
        id: i32,
        club_offset: u64,
        left: StaffRoleSlot,
        right: StaffRoleSlot,
        unavailable: impl Fn() -> crate::Error + Copy,
    ) -> Result<StaffRoleEdit> {
        let mut read_staff_patch = |staff: i32, before: u8, after: u8| -> Result<Patch> {
            let (offset, _) = self.read_staff_role_record(id, staff, before, unavailable)?;
            Ok(Patch::bytes(offset + STAFF_JOB as u64, [before], [after]))
        };
        let mut patches = vec![
            Patch::bytes(
                club_offset
                    .checked_add(left.offset as u64)
                    .ok_or_else(unavailable)?,
                left.staff.to_le_bytes(),
                right.staff.to_le_bytes(),
            ),
            Patch::bytes(
                club_offset
                    .checked_add(right.offset as u64)
                    .ok_or_else(unavailable)?,
                right.staff.to_le_bytes(),
                left.staff.to_le_bytes(),
            ),
            read_staff_patch(left.staff, left.job, right.job)?,
        ];
        if right.staff >= 0 {
            patches.push(read_staff_patch(right.staff, right.job, left.job)?);
        }
        Ok(StaffRoleEdit {
            slots: [left, right],
            patches,
        })
    }

    pub(super) fn effective_club_division(&self, club: &Club) -> i32 {
        self.club_profiles
            .division_swap
            .as_ref()
            .and_then(|swap| {
                swap.clubs
                    .iter()
                    .position(|&id| id == club.id)
                    .map(|i| swap.clubs[1 - i])
            })
            .and_then(|id| self.club(id))
            .map_or(club.division, |club| club.division)
    }

    pub fn stage_club_division_swap(&mut self, id: i32, other: i32) -> Result<()> {
        if !self.club_profiles.cup_edits.is_empty() {
            return Err(invalid(
                "Desfaça a troca de participantes antes de trocar clubes de competição.",
            ));
        }
        if !self.club_profiles.fixture_edits.is_empty() {
            return Err(invalid(
                "Desfaça as remarcações antes de trocar os clubes de competição.",
            ));
        }
        let unavailable = || {
            invalid("A troca exige duas divisões compatíveis antes da primeira rodada e calendários sem conflito.").at("division_swap")
        };
        let (block, _) = self
            .club_profiles
            .division_swap_format
            .ok_or_else(unavailable)?;
        let today = self.current_date.ok_or_else(unavailable)?;
        if self.club_profiles.division_swap.is_some() || self.club_profiles.state_swap.is_some() {
            return Err(
                invalid("Desfaça a troca de competição pendente para preparar outra.")
                    .at("division_swap"),
            );
        }
        let club = self.profile_club(id)?.clone();
        let other = self.profile_club(other)?.clone();
        if self
            .club_profiles
            .deduction_edits
            .values()
            .any(|edit| [club.division, other.division].contains(&edit.competition))
        {
            return Err(invalid(
                "Desfaça os descontos de pontos dessas divisões antes de trocar clubes.",
            ));
        }
        if [club.division, other.division]
            .iter()
            .any(|id| self.club_profiles.ranking_edits.contains_key(id))
        {
            return Err(invalid(
                "Desfaça a alteração de desempate antes de trocar clubes dessas divisões.",
            ));
        }
        if self.club_profiles.movement_edits.keys().any(|&upper| {
            [club.division, other.division]
                .iter()
                .any(|&id| id == upper || id == upper + 1)
        }) {
            return Err(invalid(
                "Desfaça a alteração de vagas antes de trocar clubes dessas divisões.",
            ));
        }
        let groups = if club.division == other.division {
            let candidates = self
                .competition_groups(club.division)?
                .ok_or_else(unavailable)?;
            let labels = Self::group_labels(club.division).ok_or_else(unavailable)?;
            let code = |id| {
                candidates
                    .iter()
                    .position(|group| group.iter().any(|item| item.id == id))
                    .map(|i| labels[i])
            };
            let a = code(club.id).ok_or_else(unavailable)?;
            let b = code(other.id).ok_or_else(unavailable)?;
            if a == b {
                return Err(unavailable());
            }
            Some([a, b])
        } else {
            None
        };
        let (format, _) = self
            .club_profiles
            .division_swap_tier(&club)
            .zip(self.club_profiles.division_swap_tier(&other))
            .filter(|((format, first), (other_format, second))| {
                format == other_format && (groups.is_some() || format.adjacent(*first, *second))
            })
            .map(|(first, _)| first)
            .ok_or_else(unavailable)?;
        let years =
            swap_fixture_years(&mut self.source, block, club.id)?.ok_or_else(unavailable)?;
        if swap_fixture_years(&mut self.source, block, other.id)? != Some(years) {
            return Err(unavailable());
        }
        let side = |club: &Club| -> Result<_> {
            let (name, block) = self
                .club_profiles
                .league_file(club.division)
                .ok_or_else(unavailable)?;
            let &(_, _, count) = format
                .divisions()
                .iter()
                .find(|&&(id, _, _)| id == club.division)
                .ok_or_else(unavailable)?;
            let members: BTreeSet<_> = self
                .clubs
                .iter()
                .filter(|entry| entry.indexed && entry.division == club.division)
                .map(|entry| entry.id)
                .collect();
            if members.len() != count {
                return Err(unavailable());
            }
            Ok(DivisionSwapSide {
                division: club.division,
                club: club.id,
                stadiums: club.stadiums,
                block: *block,
                name,
                members,
            })
        };
        let sides = [side(&club)?, side(&other)?];
        for (from, to) in [(&sides[0], &sides[1]), (&sides[1], &sides[0])] {
            if let Some(target) = self
                .club_profiles
                .edits
                .get(&from.club)
                .and_then(|fields| fields.get(BOARD_POSITION.key))
                && (format.uses_groups(to.division)
                    || board_position_limit(to.members.len())
                        .is_none_or(|max| i32_at(&target.after, 0) > max))
            {
                return Err(invalid(
                    "A colocação esperada preparada precisa caber na nova divisão.",
                )
                .at("division_swap"));
            }
        }
        let reschedule = if format == DivisionSwapFormat::ChileanRestructures {
            compatible_swap_calendars(
                &mut self.source,
                &self.club_profiles.fixture_files,
                today,
                format.season_year(today),
                id,
                &BTreeMap::from([(id, club.division), (other.id, other.division)]),
                format,
            )?
            .remove(&other.id)
            .ok_or_else(unavailable)?
        } else {
            None
        };
        let calendar = preseason_division_swap(
            &mut self.source,
            &self.club_profiles.fixture_files,
            today,
            &sides,
            format,
            reschedule,
        )?
        .ok_or_else(unavailable)?;
        let mut patches = calendar.patches;
        if groups.is_none() {
            for (from, to) in [(&club, &other), (&other, &club)] {
                patches.push(Patch::bytes(
                    from.offset + 87,
                    from.division.to_le_bytes(),
                    to.division.to_le_bytes(),
                ));
            }
        }
        self.club_profiles.division_swap = Some(DivisionSwap {
            groups,
            clubs: [club.id, other.id],
            stadiums: [club.stadiums, other.stadiums],
            patches,
            venues: calendar.venues,
            reschedule,
        });
        Ok(())
    }

    fn state_swap_side(&self, club: &Club) -> Option<usize> {
        if self.club_profiles.state_swap.is_some()
            || self.club_profiles.division_swap.is_some()
            || !club.indexed
            || club.nation != 27
        {
            return None;
        }
        let members = self.club_profiles.state_swap_members.as_ref()?;
        let side =
            STATE_CHAMPIONSHIPS
                .iter()
                .zip(members)
                .position(|((competition, _), clubs)| {
                    club.secondary_competition == *competition && clubs.contains(&club.id)
                })?;
        // A pairwise exchange cannot fill missing registrations.
        members
            .iter()
            .flatten()
            .all(|&id| self.club(id).is_some_and(|c| c.secondary_competition != -1))
            .then_some(side)
    }

    pub fn stage_club_state_swap(&mut self, id: i32, other: i32) -> Result<()> {
        if !self.club_profiles.cup_edits.is_empty() {
            return Err(invalid(
                "Desfaça a troca de participantes antes de trocar clubes de competição.",
            ));
        }
        if !self.club_profiles.fixture_edits.is_empty() {
            return Err(invalid(
                "Desfaça as remarcações antes de trocar os clubes de competição.",
            ));
        }
        let unavailable = || {
            invalid("A troca exige clubes inscritos no Mineiro e no Paranaense, com os dois estaduais encerrados e o próximo calendário ainda sem partidas dos clubes.").at(STATE_SWAP)
        };
        let left = self.profile_club(id)?;
        let right = self.profile_club(other)?;
        let (left_side, right_side) = self
            .state_swap_side(left)
            .zip(self.state_swap_side(right))
            .filter(|(left, right)| left != right)
            .ok_or_else(unavailable)?;
        let competitions = [
            STATE_CHAMPIONSHIPS[left_side].0,
            STATE_CHAMPIONSHIPS[right_side].0,
        ];
        self.apply_state_entries(vec![
            (id, competitions[0], competitions[1]),
            (other, competitions[1], competitions[0]),
        ])
    }

    fn apply_state_entries(&mut self, changes: Vec<(i32, i32, i32)>) -> Result<()> {
        let patches = changes
            .iter()
            .map(|&(id, from, to)| {
                let offset = self
                    .profile_club(id)?
                    .offset
                    .checked_add(SECONDARY_COMPETITION_OFFSET as u64)
                    .ok_or_else(|| invalid(STATE_ENTRY_ERROR))?;
                Ok(Patch::bytes(offset, from.to_le_bytes(), to.to_le_bytes()))
            })
            .collect::<Result<Vec<_>>>()?;
        self.club_profiles.state_swap = Some(StateSwap { changes, patches });
        Ok(())
    }

    fn state_entries(&self, competition: i32) -> Option<[Vec<ClubOption>; 3]> {
        if !STATE_CHAMPIONSHIPS.iter().any(|c| c.0 == competition)
            || self.club_profiles.division_swap.is_some()
            || !self.club_profiles.fixture_edits.is_empty()
            || !self.club_profiles.cup_edits.is_empty()
        {
            return None;
        }
        let [left, right] = self.club_profiles.state_swap_members.as_ref()?;
        if left.len() != 12 || right.len() != 12 || !left.is_disjoint(right) {
            return None;
        }
        let mut entries = [Vec::new(), Vec::new(), Vec::new()];
        let mut seen = BTreeSet::new();
        for club in &self.clubs {
            let historical = left.contains(&club.id) || right.contains(&club.id);
            let linked = STATE_CHAMPIONSHIPS
                .iter()
                .any(|c| c.0 == club.secondary_competition);
            if !historical && !linked {
                continue;
            }
            if !historical
                || !club.indexed
                || club.nation != 27
                || !seen.insert(club.id)
                || (!linked && club.secondary_competition != -1)
            {
                return None;
            }
            let registration = self
                .club_profiles
                .state_swap
                .as_ref()
                .and_then(|swap| swap.changes.iter().find(|c| c.0 == club.id))
                .map_or(club.secondary_competition, |c| c.2);
            let destination = STATE_CHAMPIONSHIPS
                .iter()
                .position(|c| c.0 == registration)
                .unwrap_or(2);
            if destination != 2 && entries[destination].len() >= 12 {
                return None;
            }
            entries[destination].push(ClubOption {
                id: club.id,
                label: club.name.clone(),
                detail: None,
            });
        }
        if seen.len() != 24 || (self.club_profiles.state_swap.is_some() && !entries[2].is_empty()) {
            return None;
        }
        for group in &mut entries {
            group.sort_by(|a, b| a.label.cmp(&b.label));
        }
        Some(entries)
    }

    pub fn stage_state_entries(
        &mut self,
        competition: i32,
        registrations: [Vec<i32>; 2],
    ) -> Result<()> {
        if self.club_profiles.state_swap.is_some() {
            return Err(invalid(STATE_ENTRY_ERROR));
        }
        let current = self
            .state_entries(competition)
            .ok_or_else(|| invalid(STATE_ENTRY_ERROR))?;
        let changes = state_entry_changes(
            current.map(|teams| teams.into_iter().map(|c| c.id).collect()),
            registrations,
        )?;
        self.apply_state_entries(changes)
    }
    pub fn club_honours(&self, id: i32, start: usize, limit: usize) -> Result<Page<ClubHonour>> {
        let club = self.profile_club(id)?;
        let honours = &self.club_profiles.honours;
        let mut rows: Vec<_> = honours
            .records
            .iter()
            .enumerate()
            .chain(honours.additions.iter().map(|(&id, (_, row))| (id, row)))
            .filter_map(|(index, record)| {
                let original = record.fields();
                let removal = honours.removals.get(&index);
                let removal_pending = removal.is_some();
                let current = if removal_pending {
                    original
                } else {
                    honours.fields(index)
                };
                let place = current
                    .clubs
                    .iter()
                    .position(|&club| club == id)
                    .map(|place| place as u8 + 1);
                let pending = removal_pending
                    || honours.edits.contains_key(&index)
                    || honours.additions.contains_key(&index);
                if original.year <= 0
                    || (place.is_none()
                        && !(pending && original.clubs.contains(&id))
                        && removal != Some(&id))
                {
                    return None;
                }
                let competition = self.club_profiles.divisions.get(&record.competition())?;
                Some((
                    index,
                    current.year,
                    competition.label.as_str(),
                    place,
                    pending,
                    removal_pending,
                ))
            })
            .collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(b.2)).then(a.3.cmp(&b.3)));
        Ok(Page {
            total: rows.len(),
            items: rows
                .into_iter()
                .skip(start)
                .take(limit)
                .map(
                    |(id, year, competition, place, pending, removal_pending)| ClubHonour {
                        id,
                        year,
                        competition: competition.to_owned(),
                        place,
                        pending,
                        editable: club.indexed && !removal_pending,
                        removal_pending,
                    },
                )
                .collect(),
        })
    }

    fn honour_record(&self, owner: i32, id: usize) -> Result<(&HonourRecord, &ClubOption)> {
        let table = &self.club_profiles.honours;
        let unavailable = || invalid("Registro de histórico indisponível para este clube.");
        let record = table.record(id).ok_or_else(unavailable)?;
        let competition = self
            .club_profiles
            .divisions
            .get(&record.competition())
            .ok_or_else(unavailable)?;
        if self.club(owner).is_none_or(|club| !club.indexed)
            || record.fields().year <= 0
            || !(record.fields().clubs.contains(&owner) || table.fields(id).clubs.contains(&owner))
        {
            return Err(unavailable());
        }
        Ok((record, competition))
    }

    pub fn club_podium(&self, owner: i32, id: usize) -> Result<ClubPodium> {
        let (_, competition) = self.honour_record(owner, id)?;
        let table = &self.club_profiles.honours;
        let fields = table.fields(id);
        let year_max = table.additions.get(&id).map_or_else(
            || self.honour_edit_year_max(),
            |&(origin, _)| self.honour_add_year_max(origin).unwrap_or(fields.year),
        );
        Ok(ClubPodium {
            year: fields.year,
            year_max,
            competition: competition.label.clone(),
            clubs: fields.clubs.map(|id| ClubOption {
                id,
                label: self.honour_club_name(id),
                detail: None,
            }),
            year_editable: table.year_editable(),
            can_remove: self.club_profiles.save_version.is_some() && table.can_remove(id),
        })
    }

    pub fn stage_club_podium(
        &mut self,
        owner: i32,
        id: usize,
        year: i16,
        clubs: [i32; 3],
    ) -> Result<()> {
        let (record, _) = self.honour_record(owner, id)?;
        if let Some(&(origin, _)) = self.club_profiles.honours.additions.get(&id) {
            self.validate_new_podium(origin, year, clubs)?;
        }
        let original = record.fields();
        let max = self.honour_edit_year_max();
        if year != original.year && year > max {
            return Err(invalid(format!("Informe um ano de 1 a {max}.")).at("honour-year"));
        }
        let current = self.club_profiles.honours.fields(id);
        if clubs != current.clubs && !clubs.iter().any(|&id| self.club(id).is_some()) {
            return Err(invalid("Mantenha pelo menos um clube no pódio.").at("honour-place-0"));
        }
        for (slot, &club_id) in clubs.iter().enumerate() {
            let field = || format!("honour-place-{slot}");
            if club_id != EMPTY
                && current.clubs[slot] != club_id
                && original.clubs[slot] != club_id
                && self.club(club_id).is_none_or(|club| !club.indexed)
            {
                return Err(invalid("Escolha um clube válido das sugestões.").at(field()));
            }
            if club_id >= 0
                && clubs[..slot].contains(&club_id)
                && !(original.clubs[slot] == club_id
                    && clubs[..slot]
                        .iter()
                        .enumerate()
                        .all(|(other, &id)| id != club_id || original.clubs[other] == club_id))
            {
                return Err(
                    invalid("Um clube ocupa mais de uma colocação neste pódio.").at(field())
                );
            }
        }
        self.club_profiles
            .honours
            .stage(id, owner, ResultFields { year, clubs })
    }

    pub fn undo_club_podium(&mut self, id: usize) -> Result<()> {
        let table = &mut self.club_profiles.honours;
        if table.removals.remove(&id).is_some() {
            return Ok(());
        }
        if table.additions.remove(&id).is_some() {
            table.edits.remove(&id);
            return Ok(());
        }
        let owner = table
            .edits
            .get(&id)
            .ok_or_else(|| invalid("A alteração do pódio já foi desfeita."))?
            .owner;
        table.stage(id, owner, table.records[id].fields())
    }

    pub fn stage_club_podium_removal(&mut self, owner: i32, id: usize) -> Result<()> {
        self.honour_record(owner, id)?;
        let table = &mut self.club_profiles.honours;
        if self.club_profiles.save_version.is_none() || !table.can_remove(id) {
            return Err(invalid("A remoção deste pódio está indisponível."));
        }
        table.removals.insert(id, owner);
        Ok(())
    }

    fn honour_add_year_max(&self, owner: i32) -> Option<i16> {
        (self.club_profiles.save_version.is_some()
            && self.club_profiles.honours.can_add()
            && self.club(owner).is_some_and(|club| club.indexed))
        .then_some(self.current_date?.year() - 1)
        .filter(|&year| year >= 1)
    }

    fn honour_edit_year_max(&self) -> i16 {
        self.current_date.map_or(9999, |date| date.year())
    }

    fn validate_new_podium(&self, owner: i32, year: i16, clubs: [i32; 3]) -> Result<()> {
        let max = self
            .honour_add_year_max(owner)
            .ok_or_else(|| invalid("A inclusão de pódios está indisponível neste save."))?;
        if !(1..=max).contains(&year) {
            return Err(invalid(format!("Informe um ano de 1 a {max}.")).at("honour-year"));
        }
        if !clubs.contains(&owner) {
            return Err(invalid("Inclua o clube da ficha no pódio.").at("honour-place-0"));
        }
        for (slot, id) in clubs.into_iter().enumerate() {
            if id == EMPTY && slot > 0 {
                continue;
            }
            if self.club(id).is_none_or(|club| !club.indexed) || clubs[..slot].contains(&id) {
                return Err(
                    invalid("Escolha um clube existente que ainda não esteja no pódio.")
                        .at(format!("honour-place-{slot}")),
                );
            }
        }
        Ok(())
    }

    pub fn club_honour_competitions(
        &self,
        owner: i32,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Page<ClubOption> {
        if self.honour_add_year_max(owner).is_none() {
            return Page {
                total: 0,
                items: Vec::new(),
            };
        }
        let available: BTreeSet<_> = self
            .club_profiles
            .honours
            .records
            .iter()
            .map(HonourRecord::competition)
            .collect();
        let query = fold_search(query);
        let mut entries: Vec<_> = self
            .club_profiles
            .divisions
            .values()
            .filter(|option| {
                available.contains(&option.id) && fold_search(&option.label).contains(&query)
            })
            .collect();
        entries.sort_by_key(|option| fold_search(&option.label));
        Page {
            total: entries.len(),
            items: entries
                .into_iter()
                .skip(start)
                .take(limit)
                .cloned()
                .collect(),
        }
    }

    pub fn stage_new_club_podium(
        &mut self,
        owner: i32,
        competition: i32,
        year: i16,
        clubs: [i32; 3],
    ) -> Result<()> {
        self.validate_new_podium(owner, year, clubs)?;
        if !self.club_profiles.divisions.contains_key(&competition)
            || !self
                .club_profiles
                .honours
                .records
                .iter()
                .any(|record| record.competition() == competition)
        {
            return Err(invalid("Escolha uma competição com histórico reconhecido.")
                .at("honour-competition"));
        }
        self.club_profiles
            .honours
            .add(owner, competition, ResultFields { year, clubs })
    }

    fn honour_club_name(&self, id: i32) -> String {
        if id == EMPTY {
            return "Sem clube".into();
        }
        self.club(id)
            .map_or_else(|| format!("Referência #{id}"), |club| club.name.clone())
    }

    fn ground_clubs(&self, stadium: i32) -> Vec<String> {
        self.clubs
            .iter()
            .filter(|club| self.club_profiles.linked_stadiums(club).contains(&stadium))
            .map(|club| club.name.clone())
            .chain(
                self.club_profiles
                    .national_grounds
                    .get(&stadium)
                    .into_iter()
                    .flatten()
                    .cloned(),
            )
            .collect()
    }
    fn profile_club(&self, id: i32) -> Result<&Club> {
        self.club(id)
            .ok_or_else(|| invalid("Clube não localizado no save."))
    }

    pub(super) fn saved_interest_finances(&mut self, id: i32) -> Result<Option<InterestFinances>> {
        let record = self.club_profile_row(id)?;
        let Some((_, finance)) = record.finance else {
            return Ok(None);
        };
        if i32_at(&finance, FINANCE_OWNER) != id {
            return Ok(None);
        }
        let reputation = i16::from_le_bytes(record.club[128..130].try_into().unwrap());
        let balance = i64::from_le_bytes(finance[..8].try_into().unwrap());
        Ok(Some(InterestFinances {
            reputation,
            balance,
            wage_reference: i32_at(&finance, 16),
            wage_limit: i32_at(&finance, 20),
        }))
    }

    fn club_profile_row(&mut self, id: i32) -> Result<ClubRecord> {
        let club = self.profile_club(id)?;
        let offset = club.offset;
        let indexed = club.indexed;
        let finance_offset = self
            .club_profiles
            .finance
            .filter(|_| club.indexed)
            .and_then(|block| {
                let relative = u64::try_from(id).ok()?.checked_mul(FINANCE_SIZE as u64)?;
                if relative.checked_add(FINANCE_SIZE as u64)? > block.size {
                    return None;
                }
                block.offset.checked_add(relative)
            });
        let mut row = ClubRecord {
            club: [0; CLUB_SIZE],
            finance: None,
            finance_status_known: false,
            board: None,
            records: [None, None],
            season_attendance: None,
        };
        let board_offset = self
            .club_profiles
            .managers
            .as_ref()
            .filter(|_| indexed && self.club_profiles.has_league_file(club.division))
            .and_then(|market| market.board_offset(id));
        self.source.seek(SeekFrom::Start(offset))?;
        self.source.read_exact(&mut row.club)?;
        if let Some(offset) = finance_offset {
            let mut data = [0; FINANCE_SIZE];
            self.source.seek(SeekFrom::Start(offset))?;
            self.source.read_exact(&mut data)?;
            row.finance_status_known = self.club_profiles.save_version.is_some()
                && i32_at(&data, FINANCE_OWNER) == id
                && data[RECEIVERSHIP.offset] <= 2;
            row.finance = Some((offset, data));
        }
        if let Some(offset) = board_offset {
            let mut data = [0; BOARD_ROW_SIZE];
            self.source.seek(SeekFrom::Start(offset))?;
            self.source.read_exact(&mut data)?;
            row.board = Some((offset, data));
        }
        if indexed {
            for period in [RecordPeriod::Overall, RecordPeriod::Season] {
                if let Some(offset) = self.club_profiles.records.offset(id, period) {
                    let mut data = [0; RECORD_SIZE];
                    self.source.seek(SeekFrom::Start(offset))?;
                    self.source.read_exact(&mut data)?;
                    row.records[period as usize] = Some((offset, data));
                }
            }
            if let Some((_, data)) = &row.records[RecordPeriod::Season as usize] {
                row.season_attendance = self.club_profiles.records.season_attendance(
                    &mut self.source,
                    id,
                    i32_at(data, AVERAGE_ATTENDANCE),
                )?;
            }
        }
        Ok(row)
    }

    fn record_match(&self, id: i32, row: &ClubRecord, field: &Field) -> Option<(Date, i32)> {
        let period = field.record_period()?;
        let (_, bytes) = row.records[period as usize].as_ref()?;
        if let Some((fixture, rule)) = field.record_fixture() {
            let valid = match rule {
                MatchRecordRule::Amount => i32_at(bytes, fixture - 4) >= 0,
                MatchRecordRule::Score(rule) => {
                    rule.accepts(bytes[fixture + FIXTURE_SCORE..][..2].try_into().unwrap())
                }
            };
            if !valid {
                return None;
            }
            return self.club_profiles.records.record_match(bytes, id, fixture);
        }
        let fixture = match field.kind {
            Kind::PlayerRecordCount(_, PlayerRecordLayout::MatchGoals)
            | Kind::PlayerRecordHolder(_, PlayerRecordLayout::MatchGoals) => MATCH_GOALS_FIXTURE,
            Kind::PlayerRecordHolder(_, PlayerRecordLayout::AppearanceAge) => {
                field.offset + AGE_RECORD_FIXTURE
            }
            _ => return None,
        };
        self.club_profiles.records.record_match(bytes, id, fixture)
    }

    fn record_details(
        &self,
        id: i32,
        row: &ClubRecord,
        field: &Field,
    ) -> Option<Option<(Date, i32)>> {
        if matches!(
            field.kind,
            Kind::LeaguePlace(_) | Kind::LeaguePlaceYear | Kind::LeaguePlaceCompetition
        ) {
            let (competition, _) = row.league_place_context(field)?;
            return self
                .club_profiles
                .divisions
                .contains_key(&competition)
                .then_some(None);
        }
        if let Kind::TransferRecordTotal(period) | Kind::AverageAttendance(period) = field.kind {
            let (_, bytes) = row.records[period as usize].as_ref()?;
            return (i32_at(bytes, field.offset) >= 0).then_some(None);
        }
        if field.kind == Kind::TotalRecordYear {
            let (_, bytes) = row.records[RecordPeriod::Overall as usize].as_ref()?;
            let year = u16::from_le_bytes(field.bytes(bytes).try_into().unwrap());
            return (i32_at(bytes, field.offset - 4) >= 0 && (1..=9999).contains(&year))
                .then_some(None);
        }
        if let Some(record @ (start, layout)) = field.player_record_start() {
            if !row.has_player_record(field, record) {
                return None;
            }
            if layout == PlayerRecordLayout::Transfer {
                let (_, bytes) = row.records[field.record_period()? as usize].as_ref()?;
                let other = i32_at(bytes, start + TRANSFER_RECORD_CLUB);
                let date = start + TRANSFER_RECORD_DATE;
                Date::decode(bytes[date..date + 8].try_into().unwrap())?;
                return (other != id && self.club(other).is_some_and(|club| club.indexed))
                    .then_some(None);
            }
            if !matches!(
                layout,
                PlayerRecordLayout::MatchGoals | PlayerRecordLayout::AppearanceAge
            ) {
                return Some(None);
            }
        } else if let Some(start) = field.sequence_start() {
            return row.has_sequence(field, start).map(|()| None);
        } else if field.record_period().is_none() {
            return Some(None);
        }
        self.record_match(id, row, field).map(Some)
    }

    fn match_goals_max(row: &ClubRecord, field: &Field) -> Option<i32> {
        let Kind::PlayerRecordCount(period, PlayerRecordLayout::MatchGoals) = field.kind else {
            return None;
        };
        let (_, bytes) = row.records[period as usize].as_ref()?;
        Some(i32::from(bytes[MATCH_GOALS_FIXTURE + FIXTURE_SCORE]))
    }

    pub fn club_directory<'a>(
        &'a self,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Page<ClubDirectoryEntry<'a>> {
        self.club_directory_in_country(query, None, start, limit)
    }

    fn club_directory_location<'a>(
        &'a self,
        club: &Club,
        countries: &HashMap<i32, &str>,
    ) -> (Option<&'a str>, Option<i32>) {
        let [stadium, _] = self.club_profiles.linked_stadiums(club);
        let ground_city = self.club_profiles.ground_city(stadium);
        let country = ground_city
            .and_then(|city| self.club_profiles.city_nations.get(&city.id).copied())
            .filter(|nation| countries.contains_key(nation))
            .or_else(|| countries.contains_key(&club.nation).then_some(club.nation));
        (ground_city.map(|city| city.label.as_str()), country)
    }

    pub fn club_directory_countries(&self) -> Vec<ClubOption> {
        let countries: HashMap<_, _> = self
            .countries
            .iter()
            .map(|country| (country.id, country.label.as_str()))
            .collect();
        let used: HashSet<_> = self
            .clubs
            .iter()
            .filter_map(|club| self.club_directory_location(club, &countries).1)
            .collect();
        self.countries
            .iter()
            .filter(|country| used.contains(&country.id))
            .map(|country| ClubOption {
                id: country.id,
                label: country.label.clone(),
                detail: None,
            })
            .collect()
    }

    pub fn club_directory_in_country<'a>(
        &'a self,
        query: &str,
        country_id: Option<i32>,
        start: usize,
        limit: usize,
    ) -> Page<ClubDirectoryEntry<'a>> {
        let countries: HashMap<_, _> = self
            .countries
            .iter()
            .map(|country| (country.id, country.label.as_str()))
            .collect();
        let page = if let Some(id) = country_id {
            let query = fold_search(query);
            page(
                self.clubs.iter().filter(|club| {
                    matches_query(&club.search, &query)
                        && self.club_directory_location(club, &countries).1 == Some(id)
                }),
                start,
                limit,
            )
        } else {
            self.clubs(query, start, limit)
        };
        let names: HashSet<_> = page.items.iter().map(|club| club.name.as_str()).collect();
        let identify = |club: &'a Club| {
            let (city, country_id) = self.club_directory_location(club, &countries);
            let country = country_id.and_then(|id| countries.get(&id).copied());
            let division = self
                .club_profiles
                .divisions
                .get(&self.effective_club_division(club))
                .map(|division| division.label.as_str());
            ((club.name.as_str(), city, country), division)
        };
        // A club with the same visible identity may be on a different page.
        let mut locations = HashMap::<_, usize>::new();
        let mut divisions = HashMap::<_, usize>::new();
        for club in self
            .clubs
            .iter()
            .filter(|club| names.contains(club.name.as_str()))
        {
            let (location, division) = identify(club);
            *locations.entry(location).or_default() += 1;
            *divisions.entry((location, division)).or_default() += 1;
        }
        Page {
            total: page.total,
            items: page
                .items
                .into_iter()
                .map(|club| {
                    let (location @ (_, city, country), division) = identify(club);
                    ClubDirectoryEntry {
                        club,
                        city,
                        country,
                        division: division.filter(|_| locations[&location] > 1),
                        show_id: divisions[&(location, division)] > 1,
                    }
                })
                .collect(),
        }
    }

    pub fn club_stadiums(&self, query: &str, start: usize, limit: usize) -> Page<ClubOption> {
        let query = fold_search(query.trim());
        let Page { total, items } = page(
            self.club_profiles.stadiums.values().filter(|item| {
                if query.is_empty() {
                    return true;
                }
                let name = fold_search(&item.label);
                let city = self.club_profiles.ground_city(item.id);
                let city_name = city.map_or_else(String::new, |city| fold_search(&city.label));
                query
                    .split_whitespace()
                    .all(|word| name.contains(word) || city_name.contains(word))
            }),
            start,
            limit,
        );
        Page {
            total,
            items: items
                .into_iter()
                .map(|item| self.stadium_option(item))
                .collect(),
        }
    }

    fn stadium_option(&self, item: &ClubOption) -> ClubOption {
        ClubOption {
            detail: self
                .club_profiles
                .ground_city(item.id)
                .map(|city| city.label.clone()),
            ..item.clone()
        }
    }

    pub fn club_cities(&self, query: &str, start: usize, limit: usize) -> Page<ClubOption> {
        let query = fold_search(query.trim());
        let Page { total, items } = page(
            self.club_profiles.cities.values().filter(|item| {
                if query.is_empty() {
                    return true;
                }
                let name = fold_search(&item.label);
                let country = self
                    .city_country(item.id)
                    .map_or("", |country| country.search.as_str());
                query
                    .split_whitespace()
                    .all(|word| name.contains(word) || country.contains(word))
            }),
            start,
            limit,
        );
        Page {
            total,
            items: items
                .into_iter()
                .map(|item| ClubOption {
                    detail: self
                        .city_country(item.id)
                        .map(|country| country.label.clone()),
                    ..item.clone()
                })
                .collect(),
        }
    }

    fn city_country(&self, city: i32) -> Option<&Country> {
        let nation = self.club_profiles.city_nations.get(&city)?;
        self.countries.iter().find(|country| country.id == *nation)
    }

    fn display_ground_field(&self, key: &str, value: i32) -> String {
        if matches!(key, "ground_covered" | "ground_heating") {
            return match value {
                0 => "Não",
                255 => "Sim",
                _ => "Indefinido",
            }
            .into();
        }
        let catalog = match key {
            GROUND_CITY => &self.club_profiles.cities,
            GROUND_NEARBY => &self.club_profiles.stadiums,
            _ => return value.to_string(),
        };
        if key == GROUND_NEARBY && value == -1 {
            return "Nenhum".into();
        }
        if key == GROUND_CITY && value == -1 {
            return "Nenhuma".into();
        }
        catalog
            .get(&value)
            .map_or_else(|| format!("Referência #{value}"), |item| item.label.clone())
    }

    fn display_club_field(&self, field: &Field, bytes: &[u8]) -> String {
        if field.kind == Kind::Training && (1..=20).contains(&bytes[0]) {
            let level = bytes[0];
            let academy = if level >= YOUTH_ACADEMY_MIN_TRAINING {
                "com academia de base"
            } else {
                "sem academia de base"
            };
            return format!("{level} · {academy}");
        }
        if field.kind == Kind::Receivership {
            return match bytes[0] {
                0 => "Sem intervenção",
                1 => "Ativa",
                _ => "Encerrada pelo jogo",
            }
            .into();
        }
        if field.kind == Kind::ProfessionalStatus {
            return match bytes[0] {
                1 => "Profissional",
                2 => "Semiprofissional",
                3 => "Amador",
                _ => "Indefinido",
            }
            .into();
        }
        if field.kind == Kind::MatchDay {
            return match bytes[0] {
                0 => "Segunda-feira",
                1 => "Terça-feira",
                2 => "Quarta-feira",
                3 => "Quinta-feira",
                4 => "Sexta-feira",
                5 => "Sábado",
                6 => "Domingo",
                255 => "Sem preferência",
                _ => "Indefinido",
            }
            .into();
        }
        if field.kind == Kind::BoardGoal {
            return BOARD_GOALS
                .iter()
                .find(|(value, _)| *value == bytes[0] & 0x7f)
                .map_or_else(
                    || "Objetivo indisponível".into(),
                    |(_, text)| (*text).into(),
                );
        }
        if field.kind == Kind::BoardFinanceGoal {
            return if bytes[0] & 8 == 0 { "Não" } else { "Sim" }.into();
        }
        if matches!(field.kind, Kind::StadiumOwnership | Kind::PublicListing) {
            return match bytes[0] {
                0 => "Não",
                1 | 255 => "Sim",
                _ => "Indefinido",
            }
            .into();
        }
        if matches!(field.kind, Kind::AverageRating(_)) {
            return field.value(bytes).replace('.', ",");
        }
        if field.kind == Kind::SeasonTicketGateShare {
            return format!("{}%", field.value(bytes).replace('.', ","));
        }
        if let Some(offset) = field.holder_identity_offset() {
            let bytes = &bytes[offset..];
            let ids = [0, 4, 8].map(|offset| i32_at(bytes, offset));
            let [first, last, common] = self.resolve_names(ids);
            if !common.is_empty() {
                return common.to_owned();
            }
            let name = format!("{first} {last}").trim().to_owned();
            return if name.is_empty() {
                format!("Referência #{}", i32_at(bytes, PLAYER_RECORD_STAFF))
            } else {
                name
            };
        }
        let option = match field.kind {
            Kind::Colour
            | Kind::Stadium
            | Kind::LastDivision
            | Kind::LeaguePlaceCompetition
            | Kind::Rival
            | Kind::StaffPreference { .. }
            | Kind::MatchRecordOpponent(..)
            | Kind::TransferRecordClub(_) => i32_at(bytes, 0),
            _ => return field.value(bytes),
        };
        if option == -1 {
            return "Nenhum".into();
        }
        match field.kind {
            Kind::Colour => self
                .club_profiles
                .colours
                .get(&option)
                .map(|item| item.label.as_str()),
            Kind::Stadium => self
                .club_profiles
                .stadiums
                .get(&option)
                .map(|item| item.label.as_str()),
            Kind::LastDivision | Kind::LeaguePlaceCompetition => self
                .club_profiles
                .divisions
                .get(&option)
                .map(|item| item.label.as_str()),
            Kind::Rival | Kind::TransferRecordClub(_) | Kind::MatchRecordOpponent(..) => {
                self.club(option).map(|club| club.name.as_str())
            }
            Kind::StaffPreference { .. } => self.person(option).map(|person| person.name.as_str()),
            _ => unreachable!(),
        }
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Referência #{option}"))
    }

    fn effective_rivals(&self, club: &Club) -> [i32; RIVALS.len()] {
        let edits = self.club_profiles.edits.get(&club.id);
        std::array::from_fn(|slot| {
            edits
                .and_then(|map| map.get(RIVALS[slot].key))
                .map_or(club.rivals[slot], |patch| i32_at(&patch.after, 0))
        })
    }

    pub fn stage_club_rival_reciprocal(
        &mut self,
        id: i32,
        key: &str,
        other: i32,
        reciprocal: bool,
    ) -> Result<()> {
        let unavailable = || invalid("Rivalidade indisponível nesta vaga.").at(key);
        let owner = self
            .club(id)
            .filter(|club| club.indexed)
            .ok_or_else(unavailable)?;
        let rival = self
            .club(other)
            .filter(|club| club.indexed && other >= 0 && other != id)
            .ok_or_else(unavailable)?;
        let slot = RIVALS
            .iter()
            .position(|field| field.key == key)
            .ok_or_else(unavailable)?;
        if self.effective_rivals(owner)[slot] != other {
            return Err(unavailable());
        }
        let links = self.effective_rivals(rival);
        let mut changes = BTreeMap::new();
        if reciprocal {
            if links.contains(&id) {
                return Ok(());
            }
            let slot = links
                .iter()
                .position(|&link| link == -1)
                .ok_or_else(|| invalid("O outro clube não tem vaga livre de rival.").at(key))?;
            changes.insert(RIVALS[slot].key.into(), id.to_string());
        } else {
            for (field, link) in RIVALS.iter().zip(links) {
                if link == id {
                    changes.insert(field.key.into(), "-1".into());
                }
            }
        }
        if changes.is_empty() {
            return Ok(());
        }
        self.stage_club(other, &changes)
            .map_err(|error| error.at(key))
    }

    fn installment_finances(
        &mut self,
        original: PendingInstallment,
    ) -> Result<Option<InstallmentFinances>> {
        if original.amount <= 0 || original.months > 126 {
            return Ok(None);
        }
        let [buyer, seller] = [original.buyer, original.seller];
        let reserves = [buyer, seller].map(|id| -> Result<Option<(u64, i32)>> {
            if !self.club(id).is_some_and(|club| club.indexed) {
                return Ok(None);
            }
            let row = self.club_profile_row(id)?;
            Ok(row
                .finance
                .filter(|_| row.finance_status_known)
                .map(|(offset, bytes)| {
                    (
                        offset + INSTALLMENT_RESERVE as u64,
                        i32_at(&bytes, INSTALLMENT_RESERVE),
                    )
                }))
        });
        let [debit, credit] = reserves;
        let (Some(debit), Some(credit)) = (debit?, credit?) else {
            return Ok(None);
        };
        let contribution =
            |club, saved| original.contribution_in(club, self.transfer_installments(club)?, saved);
        let Some(contribution) = contribution(buyer, debit.1).filter(|&value| {
            contribution(seller, credit.1) == Some(value)
                && original.revised_reserve(value, original.amount).is_some()
        }) else {
            return Ok(None);
        };
        Ok(Some(InstallmentFinances {
            reserves: [debit, credit],
            contribution,
        }))
    }

    pub fn club_profile(&mut self, id: i32) -> Result<ClubProfile> {
        self.club_profile_at(id, 0, None)
    }

    pub fn club_profile_at(
        &mut self,
        id: i32,
        start: usize,
        installment: Option<u64>,
    ) -> Result<ClubProfile> {
        let club = self.profile_club(id)?;
        let indexed = club.indexed;
        let nation = club.nation;
        let division = self.effective_club_division(club);
        let swap_tier = self.club_profiles.division_swap_tier(club);
        let state_swap_side = self.state_swap_side(club);
        let secondary = self
            .club_profiles
            .state_swap
            .as_ref()
            .and_then(|swap| swap.changes.iter().find(|c| c.0 == id).map(|c| c.2))
            .unwrap_or(club.secondary_competition);
        let (league, standing, swap_ready) = if indexed
            && let Some((table, members)) =
                self.club_profiles
                    .league_members(&mut self.source, &self.clubs, division)?
        {
            let fixtures = table.schedule(
                &mut self.source,
                &self.club_profiles.fixture_files,
                division,
                &members,
            )?;
            let standing = if self.club_profiles.save_version.is_some() && fixtures.is_some() {
                table
                    .club_standing(&mut self.source, id)?
                    .map(|mut campaign| {
                        if let Some(edit) = self.club_profiles.deduction_edits.get(&id) {
                            campaign.total.points = edit.total;
                            campaign.away.points = edit.away;
                        }
                        campaign
                    })
            } else {
                None
            };
            let swap_ready = if self.club_profiles.division_swap.is_none()
                && self.club_profiles.state_swap.is_none()
                && let Some(today) = self.current_date
                && let Some((format, tier)) = swap_tier
                && format.season_year(today) == table.year
                && members.len() == format.divisions()[tier].2
                && fixtures.is_some_and(|schedule| schedule.before_opening(today))
            {
                table
                    .eligible_swap_members(&mut self.source, format)?
                    .is_some_and(|eligible| eligible.contains(&id))
            } else {
                false
            };
            (
                Some((table.year, members.len(), fixtures)),
                standing,
                swap_ready,
            )
        } else {
            (None, None, false)
        };
        let group_format = self
            .club_profiles
            .save_version
            .and_then(|version| version.division_format(nation))
            .filter(|format| format.uses_groups(division));
        let group_calendar = if indexed
            && league.is_none()
            && group_format.is_some()
            && let Some((name, block)) = self.club_profiles.league_file(division)
        {
            let members = self
                .clubs
                .iter()
                .filter(|member| member.indexed && member.division == division)
                .map(|member| member.id)
                .collect();
            let original_member = self
                .club_profiles
                .division_swap
                .as_ref()
                .and_then(|swap| {
                    swap.clubs
                        .iter()
                        .position(|&member| member == id)
                        .map(|side| swap.clubs[1 - side])
                })
                .unwrap_or(id);
            grouped_league_calendar(
                &mut self.source,
                &self.club_profiles.fixture_files,
                (name, *block),
                division,
                original_member,
                &members,
            )?
        } else {
            None
        };
        let season = league
            .map(|(year, _, _)| year)
            .or_else(|| group_calendar.as_ref().map(|calendar| calendar.year));
        let grouped_ready = if let Some(format) = group_format
            && swap_tier.is_some()
            && group_calendar.is_some()
            && self.club_profiles.division_swap.is_none()
            && self.club_profiles.state_swap.is_none()
            && let Some(today) = self.current_date
        {
            self.club_profiles
                .grouped_swap_members(&mut self.source, &self.clubs, division, today, format)?
                .is_some_and(|eligible| eligible.contains(&id))
        } else {
            false
        };
        let mut swap_candidates = BTreeMap::new();
        let mut no_compatible_calendar = false;
        if (swap_ready || grouped_ready)
            && let Some(today) = self.current_date
            && let Some((format, tier)) = swap_tier
            && let Some(year) = season
            && let Some((club_dates, _)) = self.club_profiles.division_swap_format
            && let Some(fixture_years) = swap_fixture_years(&mut self.source, club_dates, id)?
        {
            let mut eligible_clubs = BTreeSet::new();
            for (other_tier, &(other_division, _, expected_count)) in
                format.divisions().iter().enumerate()
            {
                if !format.adjacent(tier, other_tier) {
                    continue;
                }
                if format.uses_groups(other_division) {
                    eligible_clubs.extend(
                        self.club_profiles
                            .grouped_swap_members(
                                &mut self.source,
                                &self.clubs,
                                other_division,
                                today,
                                format,
                            )?
                            .into_iter()
                            .flatten(),
                    );
                } else if let Some((other_table, members)) = self.club_profiles.league_members(
                    &mut self.source,
                    &self.clubs,
                    other_division,
                )? && other_table.year == year
                    && members.len() == expected_count
                    && let Some(eligible) =
                        other_table.eligible_swap_members(&mut self.source, format)?
                    && other_table
                        .schedule(
                            &mut self.source,
                            &self.club_profiles.fixture_files,
                            other_division,
                            &members,
                        )?
                        .is_some_and(|schedule| schedule.before_opening(today))
                {
                    eligible_clubs.extend(eligible);
                }
            }
            let mut candidates = BTreeMap::from([(id, division)]);
            for other in self.clubs.iter().filter(|other| {
                eligible_clubs.contains(&other.id)
                    && self.club_profiles.division_swap_tier(other).is_some()
            }) {
                if swap_fixture_years(&mut self.source, club_dates, other.id)?
                    == Some(fixture_years)
                {
                    candidates.insert(other.id, other.division);
                }
            }
            if candidates.len() > 1 {
                swap_candidates = compatible_swap_calendars(
                    &mut self.source,
                    &self.club_profiles.fixture_files,
                    today,
                    year,
                    id,
                    &candidates,
                    format,
                )?;
                no_compatible_calendar = swap_candidates.is_empty();
            }
        }
        let row = self.club_profile_row(id)?;
        let budget_weeks = self.club_budget_weeks(id, &row, nation)?;
        let rows = self
            .transfer_installments(id)
            .filter(|_| row.finance_status_known)
            .unwrap_or_default();
        let installment_reserve_delta = self.installment_reserve_delta(id, rows);
        let installment_total = rows.len();
        let installment_start = installment
            .and_then(|offset| rows.iter().position(|entry| entry.offset == offset))
            .unwrap_or(start.min(installment_total.saturating_sub(1)))
            / INSTALLMENT_PAGE_SIZE
            * INSTALLMENT_PAGE_SIZE;
        let mut installment_rows = rows
            .iter()
            .skip(installment_start)
            .take(INSTALLMENT_PAGE_SIZE)
            .copied()
            .map(|entry| (entry, false))
            .collect::<Vec<_>>();
        let [saved_transfer_budget, prepared_transfer_budget] =
            self.transfer_budget_estimates(id, &row, budget_weeks, installment_reserve_delta)?;
        for (entry, editable) in &mut installment_rows {
            *editable = self.installment_finances(*entry)?.is_some();
        }
        let linked_staff = self.linked_club_staff(id)?;
        let club = self.profile_club(id)?;
        let drafts = self.club_profiles.edits.get(&id);
        let bytes = |field: &Field| {
            drafts
                .and_then(|map| map.get(field.key))
                .map(|patch| patch.after.as_ref())
                .or_else(|| row.bytes(field))
        };
        let mut fields: Vec<_> = club_fields()
            .filter_map(|field| {
                if !self.club_profiles.supports(&row, field) {
                    return None;
                }
                let field_bytes = bytes(field)?;
                let board_max = if field.kind == Kind::BoardPosition {
                    if !(1..=i32::from(i8::MAX)).contains(&i32_at(field_bytes, 0)) {
                        return None;
                    }
                    let (_, count, _) = league?;
                    Some(self.club_profiles.board_position_max(club, division, count)?)
                } else {
                    None
                };
                let rival_reciprocal = (field.kind == Kind::Rival)
                    .then(|| i32_at(field_bytes, 0))
                    .filter(|&other| other >= 0 && other != id)
                    .and_then(|other| self.club(other).filter(|rival| rival.indexed))
                    .map(|rival| self.effective_rivals(rival).contains(&id));
                let detail = self
                    .record_details(id, &row, field)?
                    .filter(|_| !matches!(field.kind, Kind::MatchRecordDate(..) | Kind::MatchRecordOpponent(..)))
                    .map(|(date, opponent)| {
                        let (date, opponent) = if let Some(period) = field.record_period()
                            && let Some([_, date_field, opponent_field]) = ATTENDANCE_RECORDS[period as usize]
                                .iter()
                                .chain(&GATE_RECORDS[period as usize])
                                .chain(&SCORE_RECORDS[period as usize])
                                .find(|[value, ..]| value.key == field.key)
                        {
                            (
                                bytes(date_field)
                                    .and_then(|date| Date::decode(date.try_into().unwrap()))
                                    .unwrap_or(date),
                                bytes(opponent_field).map_or(opponent, |club| i32_at(club, 0)),
                            )
                        } else {
                            (date, opponent)
                        };
                        let date = date.iso();
                        let opponent = self
                            .club(opponent)
                            .map_or_else(|| format!("#{opponent}"), |club| club.name.clone());
                        let fixture =
                            format!("{}/{}/{} · {opponent}", &date[8..], &date[5..7], &date[..4]);
                        match row.appearance_age(field, field_bytes) {
                            Some(age) => format!("{age} anos · {fixture}"),
                            None => fixture,
                        }
                    })
                    .or_else(|| {
                        row.record_value_year(field)
                            .map(|year| {
                                let year = field.record_year_field().and_then(bytes)
                                    .map_or(year, |value| u16::from_le_bytes(value.try_into().unwrap()));
                                format!("Temporada de {year}")
                            })
                    })
                    .or_else(|| match field.kind {
                        Kind::Rival => rival_reciprocal.map(|reciprocal| {
                            if reciprocal {
                                "Os dois clubes registram a rivalidade.".into()
                            } else {
                                "Apenas este clube registra a rivalidade.".into()
                            }
                        }),
                        Kind::Name(_) => self
                            .club_profiles
                            .club_name_restriction(field, &club.name)
                            .map(str::to_owned),
                        Kind::StadiumOwnership => Some(
                            "A propriedade corresponde ao vínculo deste clube com o estádio principal."
                                .into(),
                        ),
                        Kind::MatchDay => Some(
                            "O jogo aplica a preferência aos jogos em casa da liga ao avaliar o calendário, conforme a disponibilidade da data. Partidas já avaliadas mantêm o agendamento ao exportar."
                                .into(),
                        ),
                        Kind::PublicListing => Some(
                            "O jogo usa esta opção ao calcular dividendos e ao processar eventos financeiros."
                                .into(),
                        ),
                        Kind::SeasonTicketGateShare => Some(
                            "De 0 a 87,5%. O jogo desconta essa proporção da receita de bilheteria nos jogos em casa da divisão do clube."
                                .into(),
                        ),
                        Kind::BoardPosition => Some(
                            "O jogo pode recalcular esta posição ao definir as metas da temporada.".into(),
                        ),
                        Kind::AverageAttendance(RecordPeriod::Season) => Some(
                            row.season_attendance.as_ref().map_or_else(
                                || "O acumulador da temporada não confere com a média gravada.".into(),
                                |stats| format!("{} partidas contabilizadas. O jogo atualiza a média após novas partidas.", stats.games),
                            ),
                        ),
                        Kind::LeaguePlace(_) | Kind::LeaguePlaceYear => row.league_place_context(field).and_then(|(competition, year)| {
                            let competition = field.place_competition_field().and_then(bytes)
                                .map_or(competition, |value| i32_at(value, 0));
                            let league = self.club_profiles.divisions.get(&competition)?;
                            Some(if field.kind == Kind::LeaguePlaceYear {
                                league.label.clone()
                            } else if year == 0 {
                                format!("{} · O jogo atualiza a marca conforme a classificação.", league.label)
                            } else {
                                let year = field.record_year_field().and_then(bytes)
                                    .map_or(year, |year| u16::from_le_bytes(year.try_into().unwrap()));
                                format!("{} · Temporada de {year}", league.label)
                            })
                        }),
                        _ => None,
                    });
                let (min, max) = field.bounds();
                let edits_year = matches!(field.kind, Kind::LeaguePlaceYear | Kind::TotalRecordYear);
                let year_max = self.current_date.filter(|_| edits_year)
                    .map(|date| i32::from(date.year()));
                Some(ClubField {
                    key: field.key.into(),
                    label: field.label,
                    section: field.section,
                    control: field.control(),
                    value: field.value(field_bytes),
                    display: self.display_club_field(field, field_bytes),
                    editable: self.club_profiles.editable(club, &row, field)
                        && (!edits_year || year_max.is_some()),
                    min: board_max.map(|_| 1).or(min),
                    max: board_max.or(year_max).or_else(|| match (field.kind, row.league_place_context(field), league.as_ref()) {
                        (Kind::LeaguePlace(RecordPeriod::Season), Some((competition, _)), Some((_, count, _))) if competition == division => Some((*count as i32).min(LEAGUE_PLACE_MAX)),
                        _ => Self::match_goals_max(&row, field),
                    })
                        .or_else(|| {
                            (field.kind == Kind::AverageAttendance(RecordPeriod::Season))
                                .then(|| row.season_attendance.as_ref().map(SeasonAttendance::max_average))
                                .flatten()
                        })
                        .or(max),
                    max_length: match field.kind {
                        Kind::Name(size) => Some(size - 1),
                        _ => None,
                    },
                    optional: field.key != "stadium"
                        && matches!(
                            field.kind,
                            Kind::Rival
                                | Kind::StaffPreference { .. }
                                | Kind::Colour
                                | Kind::Stadium
                        ),
                    ledger: field.ledger,
                    detail,
                    rival_reciprocal,
                })
            })
            .collect();
        let mut read = |key: &'static str, label, section, value: Option<String>| {
            let value = value.unwrap_or_else(|| "—".into());
            fields.push(ClubField {
                key: key.into(),
                label,
                section,
                control: "text",
                display: value.clone(),
                value,
                editable: false,
                min: None,
                max: None,
                max_length: None,
                optional: false,
                ledger: None,
                detail: None,
                rival_reciprocal: None,
            });
        };
        read(
            "country",
            "País",
            IDENTITY,
            self.countries
                .iter()
                .find(|country| country.id == club.nation)
                .map(|country| country.label.clone()),
        );
        let [stadium, reserve_stadium] = self.club_profiles.linked_stadiums(club);
        if let Some(city) = self.club_profiles.ground_city(stadium) {
            read(
                "city",
                "Cidade do estádio",
                IDENTITY,
                Some(city.label.clone()),
            );
        }
        if row.finance_status_known {
            let reputation = u16::from_le_bytes(bytes(&REPUTATION).unwrap().try_into().unwrap());
            if (1..=10_000).contains(&reputation) {
                read(
                    "season_ticket_base_price",
                    "Preço-base do carnê (£/unidade)",
                    STADIUM,
                    Some((80 + reputation / 25).to_string()),
                );
                let professional_price = reputation / 500 + 4;
                let ticket_price = match bytes(&PROFESSIONAL_STATUS).unwrap()[0] {
                    1 => Some(format!("£{professional_price}")),
                    2 | 3 => Some(format!(
                        "£{professional_price} contra profissional · £{} contra semiprofissional ou amador",
                        professional_price - 1
                    )),
                    _ => None,
                };
                if let Some(ticket_price) = ticket_price {
                    read(
                        "match_ticket_base_price",
                        "Preço-base do ingresso",
                        STADIUM,
                        Some(ticket_price),
                    );
                }
            }
        }
        let mut staff = Vec::new();
        let mut staff_ids = BTreeSet::new();
        let staff_swap = self.club_profiles.staff_roles.get(&id);
        let staff_club_move = self.club_profiles.staff_club_move.as_ref();
        let incoming_staff = staff_club_move.filter(|edit| edit.clubs[1] == id);
        let pending_hire = self.club_profiles.staff_hires.get(&id);
        let pending_release = self.club_profiles.staff_releases.get(&id);
        let outgoing_staff = staff_club_move.filter(|edit| edit.clubs[0] == id);
        let incoming_manager = self
            .club_profiles
            .managers
            .as_ref()
            .and_then(|market| market.incoming_manager(id));
        let staff_role_members: Vec<_> = if let Some(linked_staff) = &linked_staff
            && !self.club_profiles.has_staff_role_exchange(id)
        {
            self.staff_role_targets(id, &row.club, &linked_staff.members)
                .filter_map(|slot| {
                    let person = self.person(slot.staff)?;
                    Some(ClubOption {
                        id: slot.staff,
                        label: person.name.clone(),
                        detail: Some(slot.role.into()),
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        let staff_role_vacancies = if !staff_role_members.is_empty()
            && self.club_profiles.save_version.is_some()
            && let Some(linked_staff) = &linked_staff
        {
            available_staff_roles(&row.club, linked_staff)
                .map(|slot| ClubOption {
                    id: i32::from(slot.job),
                    label: slot.role.into(),
                    detail: None,
                })
                .collect()
        } else {
            Vec::new()
        };
        let assistant = i32_at(&row.club, ASSISTANT_SLOT);
        let staff_role_options = if staff_role_members
            .iter()
            .any(|member| member.id == assistant)
        {
            staff_role_members
                .iter()
                .filter(|member| member.id != assistant)
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        for (key, label, role, offset, count, _) in STAFF_SLOTS {
            let people: Vec<_> = (0..count)
                .filter_map(|slot| {
                    let position = offset + 4 * slot;
                    if pending_release.is_some_and(|release| release.slot == position) {
                        return None;
                    }
                    if position == MANAGER_SLOT
                        && let Some(manager) = incoming_manager
                    {
                        return self.person(manager);
                    }
                    if outgoing_staff.is_some_and(|edit| edit.slots[0] == position) {
                        return None;
                    }
                    if let Some(edit) = incoming_staff.filter(|edit| edit.slots[1] == position) {
                        return self.person(edit.staff);
                    }
                    if let Some(hire) = pending_hire.filter(|hire| hire.slot == position) {
                        return self.person(hire.staff);
                    }
                    let person = staff_swap
                        .and_then(|swap| {
                            swap.slots
                                .iter()
                                .position(|slot| slot.offset == position)
                                .map(|index| swap.slots[1 - index].staff)
                        })
                        .unwrap_or_else(|| i32_at(&row.club, position));
                    self.person(person)
                })
                .filter(|person| {
                    person.club == Some(id)
                        || offset == MANAGER_SLOT && incoming_manager == Some(person.id)
                        || incoming_staff.is_some_and(|edit| edit.staff == person.id)
                        || pending_hire.is_some_and(|hire| hire.staff == person.id)
                })
                .collect();
            let names: Vec<_> = people.iter().map(|person| person.name.as_str()).collect();
            read(
                key,
                label,
                "squad",
                (!names.is_empty()).then(|| names.join(" · ")),
            );
            for person in people {
                if !staff_ids.insert(person.id) {
                    continue;
                }
                let contract = pending_hire
                    .filter(|hire| hire.staff == person.id)
                    .map(|hire| ContractRecord::terms(hire.contract[12..54].try_into().unwrap()))
                    .or_else(|| {
                        self.club_staff_contracts
                            .get(&person.id)
                            .and_then(|contract| contract.terms)
                            .map(|terms| ContractRecord::terms(terms.raw))
                    });
                let editable = self.editable_staff_contract(club, person.id);
                let staff_terms = &self.club_profiles.staff_terms;
                let wage = staff_terms
                    .get(&(id, person.id, StaffTerm::Wage))
                    .map(|edit| i32_at(&edit.after, 0))
                    .or_else(|| contract.as_ref().map(|terms| terms.wage))
                    .filter(|&wage| wage >= 0);
                let ends_on = staff_terms
                    .get(&(id, person.id, StaffTerm::End))
                    .map(|edit| StaffTerm::End.display(&edit.after))
                    .or_else(|| contract.as_ref().and_then(|terms| terms.ends_on.clone()));
                staff.push(ClubStaffRow {
                    id: person.id,
                    name: person.name.clone(),
                    role,
                    wage,
                    rolling: contract.as_ref().is_some_and(|terms| terms.rolling),
                    ends_on,
                    max_wage: editable.map(|_| MAX_WAGE),
                    can_edit_end: editable
                        .is_some_and(|contract| self.can_edit_staff_end(contract)),
                });
            }
        }
        read(
            "division",
            "Divisão atual",
            HISTORY,
            self.club_profiles
                .divisions
                .get(&division)
                .map(|item| item.label.clone()),
        );
        if secondary >= 0
            && let Some(competition) = self.club_profiles.divisions.get(&secondary)
        {
            read(
                "secondary_competition",
                "Competição secundária cadastrada",
                HISTORY,
                Some(competition.label.clone()),
            );
        }
        if let Some((year, members, fixtures)) = league {
            read(
                "league_season",
                "Temporada da divisão",
                HISTORY,
                Some(format!("{year} · {members} clubes inscritos")),
            );
            if let Some(schedule) = fixtures {
                let (played, total) = (schedule.played, schedule.total);
                read(
                    "league_schedule",
                    if schedule.promotion.is_some() {
                        "Calendário da fase regular"
                    } else {
                        "Calendário da divisão"
                    },
                    HISTORY,
                    Some(format!("{played} de {total} partidas disputadas")),
                );
                match schedule.promotion {
                    Some(PromotionSchedule::Groups {
                        group_played,
                        final_played,
                    }) => {
                        read(
                            "league_promotion_groups",
                            "Grupos de acesso",
                            HISTORY,
                            Some(format!("{group_played} de 24 partidas disputadas")),
                        );
                        if let Some(played) = final_played {
                            read(
                                "league_promotion_final",
                                "Final da divisão",
                                HISTORY,
                                Some(format!("{played} de 2 partidas disputadas")),
                            );
                        }
                    }
                    Some(PromotionSchedule::EnglishPlayoff { played }) => read(
                        "league_promotion_playoff",
                        "Playoffs de acesso",
                        HISTORY,
                        Some(format!("{played} de 5 partidas disputadas")),
                    ),
                    Some(PromotionSchedule::Playoff { played }) => read(
                        "league_promotion_playoff",
                        "Playoffs de acesso",
                        HISTORY,
                        Some(format!("{played} de 4 partidas disputadas")),
                    ),
                    None => {}
                }
            }
        }
        if let Some(calendar) = &group_calendar {
            read(
                "league_season",
                "Temporada da divisão",
                HISTORY,
                Some(if calendar.groups_per_phase == 1 {
                    format!(
                        "{} · {} clubes inscritos",
                        calendar.year, calendar.clubs_per_group
                    )
                } else {
                    format!(
                        "{} · {} grupos de {} clubes",
                        calendar.year, calendar.groups_per_phase, calendar.clubs_per_group
                    )
                }),
            );
            let rows: &[(_, _)] = if calendar.regular_phase.is_some() {
                &[("league_schedule", "Calendário do grupo inicial")]
            } else if calendar.phases.len() == 1 {
                &[("league_schedule", "Calendário do grupo")]
            } else if calendar.groups_per_phase == 1 {
                &[
                    ("league_schedule", "Calendário da primeira fase"),
                    ("league_group_second_phase", "Calendário da segunda fase"),
                ]
            } else {
                &[
                    ("league_schedule", "Calendário do grupo · primeira fase"),
                    (
                        "league_group_second_phase",
                        "Calendário do grupo · segunda fase",
                    ),
                ]
            };
            for (&(key, label), &(played, total)) in rows.iter().zip(&calendar.phases) {
                read(
                    key,
                    label,
                    HISTORY,
                    Some(format!("{played} de {total} partidas disputadas")),
                );
            }
            if let Some((played, total)) = calendar.regular_phase {
                read(
                    "league_regular_phase",
                    "Calendário da fase de liga",
                    HISTORY,
                    Some(format!("{played} de {total} partidas disputadas")),
                );
            }
        }
        if no_compatible_calendar {
            read(
                "division_swap_calendar",
                "Troca de divisão",
                HISTORY,
                Some(
                    "Nenhum clube da divisão vizinha tem um calendário compatível para a troca."
                        .into(),
                ),
            );
        }
        let group_campaign = group_calendar
            .as_ref()
            .and_then(|calendar| calendar.campaign);
        let combined_campaign = group_calendar
            .as_ref()
            .is_some_and(|calendar| calendar.regular_phase.is_some_and(|(played, _)| played > 0));
        if let Some(campaign) = standing.or(group_campaign) {
            let standing = campaign.total;
            let has_promotion = league.is_some_and(|(_, _, schedule)| {
                schedule.is_some_and(|schedule| schedule.promotion.is_some())
            });
            read(
                "league_standing",
                if combined_campaign {
                    "Campanha acumulada"
                } else if let Some(calendar) = &group_calendar {
                    match (calendar.groups_per_phase, calendar.phases.as_slice()) {
                        (1, [_, (1.., _)]) => "Campanha na segunda fase",
                        (1, _) => "Campanha na primeira fase",
                        (_, [_, (1.., _)]) => "Campanha no grupo · segunda fase",
                        (_, [_, _]) => "Campanha no grupo · primeira fase",
                        _ => "Campanha no grupo",
                    }
                } else if has_promotion {
                    "Campanha na fase regular"
                } else {
                    "Campanha no campeonato"
                },
                HISTORY,
                Some(format!(
                    "{} pts · {} jogos · {} V · {} E · {} D · {} GP · {} GC",
                    standing.points,
                    standing.played,
                    standing.won,
                    standing.drawn,
                    standing.lost,
                    standing.goals_for,
                    standing.goals_against,
                )),
            );
            for (key, label, venue) in [
                ("league_standing_home", "Campanha em casa", campaign.home),
                (
                    "league_standing_away",
                    "Campanha fora de casa",
                    campaign.away,
                ),
            ] {
                read(
                    key,
                    label,
                    HISTORY,
                    Some(format!(
                        "{} jogos · {} V · {} E · {} D · {} GP · {} GC",
                        venue.played,
                        venue.won,
                        venue.drawn,
                        venue.lost,
                        venue.goals_for,
                        venue.goals_against,
                    )),
                );
            }
            if let Some(position) = campaign.position
                && (group_campaign.is_some()
                    || league.is_some_and(|(_, _, schedule)| {
                        schedule.is_some_and(|schedule| schedule.played > 0)
                    }))
            {
                read(
                    "league_position",
                    if combined_campaign {
                        "Posição na tabela acumulada"
                    } else if group_calendar
                        .as_ref()
                        .is_some_and(|calendar| calendar.groups_per_phase > 1)
                    {
                        "Posição no grupo"
                    } else if group_campaign.is_some() {
                        "Posição na fase"
                    } else if has_promotion {
                        "Posição na fase regular"
                    } else {
                        "Posição no campeonato"
                    },
                    HISTORY,
                    Some(format!("{position}º")),
                );
            }
        }
        if let Some((_, finance)) = &row.finance {
            if row.finance_status_known {
                let balance = i64::from_le_bytes(bytes(&BALANCE).unwrap().try_into().unwrap());
                let reputation = i64::from(u16::from_le_bytes(
                    bytes(&REPUTATION).unwrap().try_into().unwrap(),
                ));
                let receivership = bytes(&RECEIVERSHIP).unwrap()[0];
                read(
                    "financial_status",
                    "Situação financeira",
                    FINANCE,
                    financial_status(balance, reputation, receivership).map(str::to_owned),
                );
                if row.board.is_some()
                    && let Some((rate, basis_points)) = monthly_interest_rate(balance, reputation)
                {
                    read(
                        "monthly_interest_rate",
                        "Taxa de juros mensal pelo saldo atual",
                        FINANCE,
                        Some(rate.into()),
                    );
                    read(
                        "monthly_interest_estimate",
                        "Juros mensais estimados pelo saldo atual (£)",
                        FINANCE,
                        Some((balance * basis_points / 10_000).to_string()),
                    );
                }
            }
            read(
                "wages",
                "Folha salarial gravada (£/semana)",
                FINANCE,
                Some(i32_at(finance, 12).to_string()),
            );
            if let Some(weeks) = budget_weeks {
                read(
                    "transfer_budget_weeks",
                    "Horizonte da folha na verba de transferências (semanas)",
                    FINANCE,
                    Some(weeks.to_string()),
                );
            }
            if let Some(budget) = saved_transfer_budget {
                read(
                    "saved_transfer_budget_estimate",
                    "Verba de transferências estimada (£)",
                    FINANCE,
                    Some(budget.to_string()),
                );
            }
            if let Some(budget) = prepared_transfer_budget {
                read(
                    "prepared_transfer_budget_estimate",
                    "Verba com alterações pendentes (£)",
                    FINANCE,
                    Some(budget.to_string()),
                );
            }
            if row.finance_status_known {
                for (payroll, key, label, change_key, change_label) in [
                    (
                        self.roster_payroll(id, &row.club),
                        "payroll_players",
                        "Salários contratuais do elenco (£/semana)",
                        "payroll_players_change",
                        "Variação dos salários preparados do elenco (£/semana)",
                    ),
                    (
                        self.staff_payroll(id, &row.club),
                        "payroll_staff",
                        "Salários de preparadores, olheiros e fisioterapeutas (£/semana)",
                        "payroll_staff_change",
                        "Variação dos salários preparados da comissão (£/semana)",
                    ),
                ] {
                    let Some(payroll) = payroll else {
                        continue;
                    };
                    read(key, label, FINANCE, Some(payroll.weekly.to_string()));
                    if payroll.staged_delta != 0 {
                        read(
                            change_key,
                            change_label,
                            FINANCE,
                            Some(format!("{:+}", payroll.staged_delta)),
                        );
                    }
                }
            }
            if row.finance_status_known
                && let Some(rows) = self.transfer_installments(id)
            {
                if !rows.is_empty() {
                    read(
                        "installments_next_closing_month",
                        "Mês previsto do próximo pagamento de parcelas",
                        FINANCE,
                        self.current_date.and_then(|date| date.month_year_after(0)),
                    );
                }
                let mut next = [0_i64; 2];
                let mut pending = [0_i64; 2];
                let reserve =
                    i64::from(i32_at(finance, INSTALLMENT_RESERVE)) + installment_reserve_delta;
                for entry in rows {
                    let edit = self.club_profiles.installments.get(&entry.offset);
                    let amount = i64::from(edit.map_or(entry.amount, |edit| edit.amount));
                    let months = i64::from(edit.map_or(entry.months, |edit| edit.months));
                    let direction = usize::from(entry.seller == id);
                    next[direction] += amount;
                    pending[direction] += amount * months;
                }
                for (key, label, amount) in [
                    ("installments_payable", "Total a pagar (£)", pending[0]),
                    ("installments_receivable", "Total a receber (£)", pending[1]),
                    (
                        "installments_next_payment",
                        "A pagar no próximo fechamento (£)",
                        next[0],
                    ),
                    (
                        "installments_next_receipt",
                        "A receber no próximo fechamento (£)",
                        next[1],
                    ),
                    (
                        "installments_reserve",
                        "Reserva líquida das parcelas (£)",
                        reserve,
                    ),
                ] {
                    read(key, label, FINANCE, Some(amount.to_string()));
                }
            }
        }
        let chairman_swap = self.club_profiles.chairman_swaps.get(&id);
        let board_staff = |offset| {
            if let Some(swap) = chairman_swap {
                let [chairman, director] = swap.slots;
                if offset == chairman.offset {
                    return director.staff;
                }
                if offset == director.offset {
                    return chairman.staff;
                }
            }
            i32_at(&row.club, offset)
        };
        let chairman_swap_options = linked_staff
            .as_ref()
            .and_then(|linked| self.chairman_swap_slots(id, &row.club, linked))
            .map_or_else(Vec::new, |(_, directors)| {
                directors
                    .filter_map(|slot| self.person(slot.staff))
                    .map(|person| ClubOption {
                        id: person.id,
                        label: person.name.clone(),
                        detail: None,
                    })
                    .collect()
            });
        read(
            "chairman",
            "Presidente",
            FINANCE,
            self.person(board_staff(CHAIRMAN_SLOT))
                .filter(|person| person.club == Some(id))
                .map(|person| person.name.clone()),
        );
        let directors: Vec<_> = DIRECTOR_SLOTS
            .into_iter()
            .filter_map(|offset| self.person(board_staff(offset)))
            .filter(|person| person.club == Some(id))
            .map(|person| person.name.as_str())
            .collect();
        if !directors.is_empty() {
            read(
                "directors",
                "Diretores",
                FINANCE,
                Some(directors.join(" · ")),
            );
        }
        if row.finance_status_known {
            fields.push(ClubField {
                key: INVESTMENT_CREDIT.into(),
                label: "Valor do crédito (£)",
                section: FINANCE,
                control: "number",
                value: String::new(),
                display: String::new(),
                editable: true,
                min: Some(1),
                max: Some(i32::MAX),
                max_length: None,
                optional: true,
                ledger: None,
                detail: Some(
                    "O crédito é somado ao saldo e a Investimentos no mês e na temporada atuais."
                        .into(),
                ),
                rival_reciprocal: None,
            });
        }
        for (original, editable) in installment_rows {
            let draft = self.club_profiles.installments.get(&original.offset);
            let amount = draft.map_or(original.amount, |edit| edit.amount);
            let months = draft.map_or(original.months, |edit| edit.months);
            let seller = id == original.seller;
            let other = if seller {
                original.buyer
            } else {
                original.seller
            };
            let other = self
                .club(other)
                .map_or_else(|| format!("Clube #{other}"), |club| club.name.clone());
            for (term, label, value, max, detail) in [
                (
                    "amount",
                    "Valor da parcela mensal (£)",
                    amount,
                    i32::MAX,
                    Some(format!(
                        "{} · {other}",
                        if seller { "A receber de" } else { "A pagar a" }
                    )),
                ),
                (
                    "months",
                    "Parcelas mensais restantes",
                    i32::from(months),
                    126,
                    self.current_date
                        .zip(months.checked_sub(1))
                        .and_then(|(date, elapsed)| date.month_year_after(elapsed))
                        .map(|month| format!("Último fechamento previsto: {month}.")),
                ),
            ] {
                fields.push(ClubField {
                    key: format!("{INSTALLMENT_PREFIX}{term}_{}", original.offset).into(),
                    label,
                    section: FINANCE,
                    control: "number",
                    value: value.to_string(),
                    display: value.to_string(),
                    editable,
                    min: Some(1),
                    max: Some(max),
                    max_length: None,
                    optional: false,
                    ledger: None,
                    detail,
                    rival_reciprocal: None,
                });
            }
        }
        for (ground, prefix) in [(stadium, ""), (reserve_stadium, RESERVE_GROUND_PREFIX)] {
            if ground == stadium && !prefix.is_empty() {
                continue;
            }
            let Some(values) = self.club_profiles.ground_values(ground) else {
                continue;
            };
            fields.extend(GROUND_FIELDS.into_iter().zip(values).map(
                |((key, label, _, width), value)| {
                    ClubField {
                        key: if prefix.is_empty() {
                            key.into()
                        } else {
                            format!("{prefix}{key}").into()
                        },
                        label,
                        section: STADIUM,
                        control: match (key, width) {
                            (GROUND_CITY, _) => "cities",
                            (GROUND_NEARBY, _) => "stadiums",
                            (_, 1) => "yes_no",
                            _ => "number",
                        },
                        value: if width == 1 {
                            match value {
                                0 => "0".into(),
                                255 => "1".into(),
                                _ => String::new(),
                            }
                        } else {
                            value.to_string()
                        },
                        display: self.display_ground_field(key, value),
                        editable: club.indexed
                            && (key != GROUND_CITY || !self.club_profiles.cities.is_empty())
                            && (key != GROUND_NEARBY || self.club_profiles.save_version.is_some())
                            && (width != 1 || matches!(value, 0 | 255)),
                        min: (!matches!(key, GROUND_CITY | GROUND_NEARBY) && width != 1)
                            .then_some(0),
                        max: (!matches!(key, GROUND_CITY | GROUND_NEARBY) && width != 1)
                            .then_some(i32::MAX),
                        max_length: None,
                        optional: key == GROUND_NEARBY,
                        ledger: None,
                        detail: (key == GROUND_NEARBY)
                            .then(|| "O calendário considera a ligação nos dois sentidos.".into()),
                        rival_reciprocal: None,
                    }
                },
            ));
        }
        let linked_team = self.linked_team(id);
        let mut last_division_options = Vec::new();
        if fields
            .iter()
            .any(|field| field.control == "divisions" && field.editable)
        {
            last_division_options.extend(
                self.club_profiles
                    .domestic_divisions
                    .iter()
                    .filter(|&(_, nation)| *nation == club.nation)
                    .map(|(id, _)| self.club_profiles.divisions[id].clone()),
            );
            last_division_options.sort_by_key(|option| fold_search(&option.label));
        }
        Ok(ClubProfile {
            id,
            name: latin1(bytes(&FIELDS[0]).unwrap()),
            fields,
            financial_news: self
                .club_profiles
                .financial_news
                .range((id, 1)..=(id, u8::MAX))
                .map(|(&(_, variant), event)| ClubFinancialNews {
                    label: FINANCIAL_NEWS_LABELS[usize::from(variant - 1)],
                    date: event.date.iso(),
                    amount: event.amount,
                    transfer_budget: event.transfer_budget,
                })
                .collect(),
            installment_start,
            installment_total,
            installment_page_size: INSTALLMENT_PAGE_SIZE,
            colours: self.club_profiles.colours.values().cloned().collect(),
            ground: self
                .club_profiles
                .stadiums
                .get(&stadium)
                .map(|item| self.stadium_option(item)),
            ground_clubs: self.ground_clubs(stadium),
            alternate_ground: (reserve_stadium != stadium)
                .then(|| self.club_profiles.stadiums.get(&reserve_stadium))
                .flatten()
                .map(|item| self.stadium_option(item)),
            alternate_ground_clubs: if reserve_stadium != stadium && reserve_stadium >= 0 {
                self.ground_clubs(reserve_stadium)
            } else {
                Vec::new()
            },
            linked_team: linked_team.and_then(|link| {
                let partner = self.club(link.partner)?;
                let name = self
                    .club_profiles
                    .edits
                    .get(&partner.id)
                    .and_then(|fields| fields.get("name"))
                    .map_or_else(|| partner.name.clone(), |patch| latin1(&patch.after));
                Some(ClubOption {
                    id: partner.id,
                    label: name,
                    detail: Some(
                        if link.is_senior {
                            "Equipe vinculada"
                        } else {
                            "Clube principal"
                        }
                        .into(),
                    ),
                })
            }),
            linked_team_unresolved: club.has_linked_team && linked_team.is_none(),
            needs_club_name_catalog: self.club_profiles.needs_club_name_catalog(),
            staff,
            staff_role_options,
            can_hire_staff: self.staff_hiring_available(id)
                && linked_staff.as_ref().is_some_and(|linked| {
                    available_staff_roles(&row.club, linked).next().is_some()
                }),
            staff_role_members,
            staff_role_vacancies,
            chairman_swap_options,
            can_swap_manager: self.can_swap_manager(club),
            last_division_options,
            honour_add_year_max: self.honour_add_year_max(id),
            board_goal_options: if row.board.is_some() {
                BOARD_GOALS
                    .into_iter()
                    .map(|(id, label)| ClubOption {
                        id: i32::from(id),
                        label: label.into(),
                        detail: None,
                    })
                    .collect()
            } else {
                Vec::new()
            },
            state_swap_options: state_swap_side.map_or_else(Vec::new, |side| {
                let mut options: Vec<_> = self
                    .clubs
                    .iter()
                    .filter(|other| self.state_swap_side(other) == Some(1 - side))
                    .map(|other| ClubOption {
                        id: other.id,
                        label: other.name.clone(),
                        detail: self
                            .club_profiles
                            .divisions
                            .get(&other.secondary_competition)
                            .map(|item| item.label.clone()),
                    })
                    .collect();
                options.sort_by_cached_key(|item| fold_search(&item.label));
                options
            }),
            division_swap_options: if !swap_candidates.is_empty() {
                let mut options: Vec<_> = self
                    .clubs
                    .iter()
                    .filter(|other| swap_candidates.contains_key(&other.id))
                    .map(|other| ClubOption {
                        id: other.id,
                        label: other.name.clone(),
                        detail: self
                            .club_profiles
                            .divisions
                            .get(&other.division)
                            .map(|division| division.label.clone()),
                    })
                    .collect();
                options.sort_by_key(|option| fold_search(&option.label));
                options
            } else {
                Vec::new()
            },
        })
    }

    fn encode_club_field(&self, id: i32, field: &Field, value: &str) -> Result<Box<[u8]>> {
        if let Kind::Name(size) = field.kind {
            let value = value.trim();
            if value.is_empty()
                || value.chars().count() >= size
                || value.chars().any(|c| c.is_control() || u32::from(c) > 255)
            {
                return Err(invalid(format!(
                    "Digite de 1 a {} caracteres Latin-1.",
                    size - 1
                )));
            }
            if let Some(reason) = self.club_profiles.club_name_restriction(field, value) {
                return Err(invalid(reason));
            }
            let mut bytes = vec![0; size];
            for (byte, ch) in bytes.iter_mut().zip(value.chars()) {
                *byte = ch as u8;
            }
            return Ok(bytes.into_boxed_slice());
        }
        if field.kind == Kind::StadiumOwnership {
            return match (value, self.club_profiles.save_version) {
                ("0", _) => Ok([0].into()),
                ("1", Some(ClubSaveVersion::Official)) => Ok([1].into()),
                ("1", Some(ClubSaveVersion::Restructures)) => Ok([255].into()),
                _ => Err(invalid(
                    "Selecione Sim ou Não para a propriedade do estádio.",
                )),
            };
        }
        if field.kind == Kind::PublicListing {
            return match value {
                "0" => Ok([0].into()),
                "1" => Ok([1].into()),
                _ => Err(invalid("Selecione Sim ou Não para ações em bolsa.")),
            };
        }
        if field.kind == Kind::Ledger64 {
            let total = value
                .parse::<i64>()
                .ok()
                .filter(|&total| total >= 0)
                .ok_or_else(|| invalid("Informe um valor inteiro não negativo em libras."))?;
            return Ok(total.to_le_bytes().into());
        }
        if matches!(
            field.kind,
            Kind::MatchRecordDate(..) | Kind::SequenceDate(..) | Kind::TransferRecordDate(_)
        ) {
            let date = Date::parse(value).map_err(|_| invalid("Informe uma data válida."))?;
            if self.current_date.is_some_and(|current| date > current) {
                return Err(invalid(
                    "A data deve ser igual ou anterior à data da carreira.",
                ));
            }
            return Ok(date.encode().into());
        }
        if matches!(field.kind, Kind::AverageRating(_)) {
            let rating = value
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|rating| (1.0..=10.0).contains(rating))
                .ok_or_else(|| invalid("Informe uma nota média de 1 a 10."))?;
            return Ok((rating as f32).to_le_bytes().into());
        }
        if field.kind == Kind::SeasonTicketGateShare {
            let percent = value
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|percent| {
                    (0.0..=f64::from(MAX_SEASON_TICKET_GATE_SHARE) * 100.0).contains(percent)
                })
                .ok_or_else(|| invalid("Informe uma proporção de 0 a 87,5%."))?;
            return Ok(((percent / 100.0) as f32).to_le_bytes().into());
        }
        if let Kind::ScoreRecord(_, rule) = field.kind {
            let score = value
                .split_once(['-', '–'])
                .and_then(|(scored, conceded)| {
                    Some([
                        scored.trim().parse::<u8>().ok()?,
                        conceded.trim().parse::<u8>().ok()?,
                    ])
                })
                .filter(|score| score.iter().all(|&goals| goals <= i8::MAX as u8))
                .ok_or_else(|| invalid("Informe dois números de 0 a 127 no formato 4–1."))?;
            if !rule.accepts(score) {
                let message = match rule {
                    ScoreRule::Win => "O placar deve ser uma vitória do clube.",
                    ScoreRule::Loss => "O placar deve ser uma derrota do clube.",
                    ScoreRule::Any => unreachable!(),
                };
                return Err(invalid(message));
            }
            return Ok(score.into());
        }
        if let Some(offset) = field.holder_identity_offset() {
            let staff = value.parse::<i32>().ok();
            let player = staff
                .and_then(|staff| self.person(staff))
                .and_then(|person| self.player(person.record_player?).ok())
                .filter(|player| self.record_staff_id(player) == staff)
                .ok_or_else(|| invalid("Selecione um jogador válido para o recorde."))?;
            let mut snapshot = vec![0; field.size()];
            let (prefix, identity) = snapshot.split_at_mut(offset);
            if offset != 0 {
                prefix.copy_from_slice(&player.birth[..8]);
            }
            for (bytes, value) in identity[..16]
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(player.name_ids.into_iter().chain([player.staff_id]))
            {
                bytes.copy_from_slice(&value.to_le_bytes());
            }
            identity[16..].copy_from_slice(&player.birth[..8]);
            return Ok(snapshot.into_boxed_slice());
        }
        let number: i32 = value
            .parse()
            .map_err(|_| invalid("Informe um número inteiro ou selecione uma opção."))?;
        if let (Some(min), Some(max)) = field.bounds()
            && !(min..=max).contains(&number)
        {
            return Err(invalid(format!("Informe um inteiro de {min} a {max}.")));
        }
        if field.kind == Kind::MatchDay && !matches!(number, 4..=6 | 255) {
            return Err(invalid(
                "Selecione sexta-feira, sábado, domingo ou sem preferência.",
            ));
        }
        let valid = match field.kind {
            Kind::Colour => number == -1 || self.club_profiles.colours.contains_key(&number),
            Kind::StaffPreference { .. } => number == -1 || self.person(number).is_some(),
            Kind::Rival => {
                number == -1
                    || (number >= 0
                        && id != number
                        && self.club(number).is_some_and(|club| club.indexed))
            }
            Kind::TransferRecordClub(_) | Kind::MatchRecordOpponent(..) => {
                id != number && self.club(number).is_some_and(|club| club.indexed)
            }
            Kind::Stadium => {
                (number == -1 && field.key == "reserve_stadium")
                    || self.club_profiles.stadiums.contains_key(&number)
            }
            Kind::LastDivision | Kind::LeaguePlaceCompetition => {
                self.club_profiles.domestic_divisions.get(&number)
                    == Some(&self.profile_club(id)?.nation)
            }
            _ => true,
        };
        if !valid {
            return Err(invalid("Selecione uma referência válida para este clube."));
        }
        Ok(i64::from(number).to_le_bytes()[..field.size()].into())
    }

    fn prepare_installments(
        &mut self,
        id: i32,
        changes: &BTreeMap<String, String>,
    ) -> Result<Option<BTreeMap<u64, InstallmentEdit>>> {
        let mut values = BTreeMap::<u64, [Option<(&str, i32)>; 2]>::new();
        for (key, value) in changes {
            let Some(key_body) = key.strip_prefix(INSTALLMENT_PREFIX) else {
                continue;
            };
            let invalid_key = || invalid("Campo de parcelamento desconhecido.").at(key);
            let (term, offset) = key_body.split_once('_').ok_or_else(invalid_key)?;
            let offset = offset.parse().map_err(|_| invalid_key())?;
            let (slot, max) = match term {
                "amount" => (0, i32::MAX),
                "months" => (1, 126),
                _ => return Err(invalid_key()),
            };
            let value = value
                .parse::<i32>()
                .ok()
                .filter(|value| (1..=max).contains(value))
                .ok_or_else(|| invalid(format!("Informe um inteiro de 1 a {max}.")).at(key))?;
            if values.entry(offset).or_default()[slot]
                .replace((key, value))
                .is_some()
            {
                return Err(invalid_key());
            }
        }
        if values.is_empty() {
            return Ok(None);
        }
        let mut edits = self.club_profiles.installments.clone();
        for (offset, [amount, months]) in values {
            let key = amount.or(months).unwrap().0;
            let unavailable = || {
                invalid("As reservas dos clubes precisam corresponder aos compromissos em aberto.")
                    .at(key)
            };
            let rows = self.transfer_installments(id).ok_or_else(unavailable)?;
            let original = rows[rows
                .binary_search_by_key(&offset, |row| row.offset)
                .map_err(|_| unavailable())?];
            let finances = self
                .installment_finances(original)?
                .ok_or_else(unavailable)?;
            let draft = edits.get(&offset);
            let amount = amount.map_or_else(
                || draft.map_or(original.amount, |edit| edit.amount),
                |(_, value)| value,
            );
            let months = months.map_or_else(
                || draft.map_or(original.months, |edit| edit.months),
                |(_, value)| value as u8,
            );
            if amount == original.amount && months == original.months {
                edits.remove(&offset);
                continue;
            }
            amount.checked_mul(i32::from(months)).ok_or_else(|| {
                invalid("O total das parcelas deve caber em £2.147.483.647.").at(key)
            })?;
            let revised = original.revised_reserve(finances.contribution, amount)
                .ok_or_else(|| invalid("A reserva depende de dados de pagamentos anteriores que o save não identifica.")
                    .at(format!("{INSTALLMENT_PREFIX}amount_{offset}")))?;
            edits.insert(
                offset,
                InstallmentEdit {
                    original,
                    amount,
                    months,
                    reserves: finances.reserves,
                    reserve_delta: revised - finances.contribution,
                },
            );
        }
        installment_reserve_patches(edits.values())?;
        Ok(Some(edits))
    }

    fn validate_ticket_capacity(
        &self,
        club: &Club,
        stadium: i32,
        tickets: i32,
        capacity: i32,
        field: &str,
    ) -> Result<()> {
        let restores_original = stadium == club.stadiums[0]
            && self.club_profiles.saved_tickets.get(&club.id) == Some(&tickets)
            && self
                .club_profiles
                .stadium_data
                .get(&stadium)
                .is_some_and(|values| values[0] == capacity);
        if capacity > 0 && tickets > capacity && !restores_original {
            return Err(invalid(format!(
                "{} tem {tickets} carnês para um estádio de {capacity} lugares.",
                club.name
            ))
            .at(field));
        }
        Ok(())
    }

    fn validate_shared_ground_tickets(
        &self,
        stadium: i32,
        capacity: i32,
        changing_club: Option<i32>,
        field: &str,
    ) -> Result<()> {
        if self
            .club_profiles
            .ground_values(stadium)
            .map(|values| values[0])
            == Some(capacity)
        {
            return Ok(());
        }
        for club in &self.clubs {
            if club.indexed
                && Some(club.id) != changing_club
                && self.club_profiles.linked_stadiums(club)[0] == stadium
                && let Some(tickets) = self
                    .club_profiles
                    .prepared_tickets(club.id)
                    .or_else(|| self.club_profiles.saved_tickets.get(&club.id).copied())
            {
                self.validate_ticket_capacity(club, stadium, tickets, capacity, field)?;
            }
        }
        Ok(())
    }

    fn expand_investment_credit(
        &self,
        id: i32,
        row: &ClubRecord,
        changes: &BTreeMap<String, String>,
        credit: &str,
    ) -> Result<BTreeMap<String, String>> {
        let fields = [&BALANCE, &INVESTMENT_LEDGER[0], &INVESTMENT_LEDGER[2]];
        if !row.finance_status_known {
            return Err(
                invalid("Crédito de investimentos indisponível neste save.").at(INVESTMENT_CREDIT)
            );
        }
        if fields.iter().any(|field| changes.contains_key(field.key)) {
            return Err(invalid(
                "Prepare as edições de saldo e Investimentos antes de lançar o crédito.",
            )
            .at(INVESTMENT_CREDIT));
        }
        let credit = credit
            .parse::<i32>()
            .ok()
            .filter(|&amount| amount > 0)
            .ok_or_else(|| {
                invalid("Informe um valor inteiro positivo para o crédito.").at(INVESTMENT_CREDIT)
            })?;
        let mut expanded = changes.clone();
        expanded.remove(INVESTMENT_CREDIT);
        let existing = self.club_profiles.edits.get(&id);
        for field in fields {
            let (min, max) = field.bounds();
            let total = existing
                .and_then(|edits| edits.get(field.key))
                .map(|patch| patch.after.as_ref())
                .or_else(|| row.bytes(field))
                .and_then(|bytes| field.value(bytes).parse::<i32>().ok())
                .and_then(|value| value.checked_add(credit))
                .filter(|value| {
                    min.zip(max)
                        .is_some_and(|(min, max)| (min..=max).contains(value))
                })
                .ok_or_else(|| {
                    invalid(format!(
                        "O crédito deixa {} fora da faixa aceita.",
                        field.label
                    ))
                    .at(INVESTMENT_CREDIT)
                })?;
            expanded.insert(field.key.to_owned(), total.to_string());
        }
        Ok(expanded)
    }

    fn quick_balance_values(&mut self, id: i32) -> Result<(i32, i32)> {
        let row = self.club_profile_row(id)?;
        let club = self.profile_club(id)?;
        let saved = row
            .bytes(&BALANCE)
            .filter(|_| self.club_profiles.editable(club, &row, &BALANCE))
            .and_then(|bytes| BALANCE.value(bytes).parse::<i32>().ok())
            .ok_or_else(|| invalid("O saldo deste clube está indisponível para edição rápida."))?;
        let before = self
            .club_profiles
            .edits
            .get(&id)
            .and_then(|fields| fields.get(BALANCE.key))
            .and_then(|patch| BALANCE.value(&patch.after).parse::<i32>().ok())
            .unwrap_or(saved);
        Ok((saved, before))
    }

    pub(super) fn plan_rival_balance(&mut self, id: i32, target: i32) -> Option<(i32, i32)> {
        if !(-BALANCE_LIMIT..0).contains(&target)
            || self.quick_squad.balance_before.contains_key(&id)
            || self.quick_squad.rival_balances.contains_key(&id)
        {
            return None;
        }
        let (saved, before) = self.quick_balance_values(id).ok()?;
        (before > target && saved != target).then_some((before, target))
    }

    pub(super) fn plan_quick_balance(&mut self, id: i32, credit: i32) -> Result<(i32, i32)> {
        let (saved, before) = self.quick_balance_values(id)?;
        let after = before
            .checked_add(credit)
            .filter(|amount| credit > 0 && (-BALANCE_LIMIT..=BALANCE_LIMIT).contains(amount))
            .ok_or_else(|| {
                invalid("O aporte deve ser positivo e manter o saldo dentro da faixa aceita.")
            })?;
        if after == saved {
            return Err(invalid(
                "O aporte cancelaria o saldo preparado. Desfaça essa edição ou escolha outro valor.",
            ));
        }
        Ok((before, after))
    }

    pub fn stage_club(&mut self, id: i32, changes: &BTreeMap<String, String>) -> Result<()> {
        let row = self.club_profile_row(id)?;
        let expanded = changes
            .get(INVESTMENT_CREDIT)
            .map(|credit| self.expand_investment_credit(id, &row, changes, credit))
            .transpose()?;
        let changes = expanded.as_ref().unwrap_or(changes);
        let record_division = self.effective_club_division(self.profile_club(id)?);
        let season_place_max = if LEAGUE_PLACES[RecordPeriod::Season as usize]
            .iter()
            .any(|field| {
                changes.contains_key(field.key)
                    && row
                        .league_place_context(field)
                        .is_some_and(|(competition, _)| competition == record_division)
            }) {
            self.club_profiles
                .league_members(&mut self.source, &self.clubs, record_division)?
                .map(|(_, members)| (members.len() as i32).min(LEAGUE_PLACE_MAX))
        } else {
            None
        };
        let installment_edits = self.prepare_installments(id, changes)?;
        let board_max = if changes.contains_key(BOARD_POSITION.key) && row.board.is_some() {
            let division = self.effective_club_division(self.profile_club(id)?);
            let league =
                self.club_profiles
                    .league_members(&mut self.source, &self.clubs, division)?;
            league.and_then(|(_, members)| {
                self.club(id).and_then(|club| {
                    self.club_profiles
                        .board_position_max(club, division, members.len())
                })
            })
        } else {
            None
        };
        let club = self.profile_club(id)?;
        let existing = self.club_profiles.edits.get(&id);
        let stadiums = self.club_profiles.linked_stadiums(club);
        let mut grounds = [None; 2];
        let mut updates = BTreeMap::new();
        let mut staff_terms = BTreeMap::new();
        for (key, value) in changes {
            if key.starts_with(INSTALLMENT_PREFIX) {
                continue;
            }
            if let Some((field, staff)) = StaffTerm::from_key(key) {
                let unavailable = || invalid("Contrato da comissão indisponível.").at(key);
                let staff = staff.parse::<i32>().map_err(|_| unavailable())?;
                if self
                    .club_profiles
                    .staff_releases
                    .get(&id)
                    .is_some_and(|release| release.staff == staff)
                    || self
                        .club_profiles
                        .staff_club_move
                        .as_ref()
                        .is_some_and(|edit| edit.staff == staff)
                {
                    return Err(unavailable());
                }
                if !STAFF_SLOTS.into_iter().any(|(_, _, _, start, count, _)| {
                    (0..count).any(|slot| i32_at(&row.club, start + 4 * slot) == staff)
                }) {
                    return Err(unavailable());
                }
                let contract = self
                    .editable_staff_contract(club, staff)
                    .ok_or_else(unavailable)?;
                let terms = contract.terms.unwrap();
                let mut updated = ContractRecord::terms(terms.raw);
                let range = match field {
                    StaffTerm::Wage => {
                        updated.wage = value.parse().map_err(|_| {
                            invalid(format!(
                                "Informe um salário semanal entre £0 e £{MAX_WAGE}."
                            ))
                            .at(key)
                        })?;
                        0..4
                    }
                    StaffTerm::End => {
                        if !self.can_edit_staff_end(contract) {
                            return Err(unavailable());
                        }
                        updated.ends_on = Some(value.clone());
                        STAFF_END_BYTES
                    }
                };
                let raw = terms
                    .prepare(updated, self.current_date)
                    .map_err(|error| error.at(key))?;
                let before = &terms.raw[range.clone()];
                let after = &raw[range.clone()];
                let patch = (before != after).then(|| Patch {
                    offset: contract.offset + TERMS_OFFSET + range.start as u64,
                    before: before.into(),
                    after: after.into(),
                });
                staff_terms.insert((id, staff, field), patch);
                continue;
            }
            let ground_key = key.strip_prefix(RESERVE_GROUND_PREFIX);
            let role = usize::from(ground_key.is_some());
            let ground_key = ground_key.unwrap_or(key);
            if let Some(slot) = GROUND_FIELDS
                .iter()
                .position(|(field, ..)| *field == ground_key)
            {
                let link = [MAIN_STADIUM, RESERVE_STADIUM][role].key;
                if changes.contains_key(link) {
                    return Err(invalid("Prepare primeiro a troca de estádio. Depois, edite os dados do estádio escolhido.").at(link));
                }
                let stadium = stadiums[role];
                let values = grounds[role]
                    .or_else(|| self.club_profiles.ground_values(stadium))
                    .filter(|_| club.indexed && (role == 0 || stadium != stadiums[0]))
                    .ok_or_else(|| invalid("Estádio indisponível neste save.").at(key))?;
                let original = self.club_profiles.stadium_data[&stadium][slot];
                let parsed = value.parse::<i32>().ok();
                let number = if ground_key == GROUND_CITY {
                    parsed
                        .filter(|value| {
                            *value == original || self.club_profiles.cities.contains_key(value)
                        })
                        .ok_or_else(|| {
                            invalid("Selecione uma cidade do catálogo deste save.").at(key)
                        })?
                } else if ground_key == GROUND_NEARBY {
                    if self.club_profiles.save_version.is_none() {
                        return Err(
                            invalid("Edição indisponível para este formato de save.").at(key)
                        );
                    }
                    parsed
                        .filter(|&value| {
                            value == original
                                || value == -1
                                || (value != stadium
                                    && self.club_profiles.stadiums.contains_key(&value))
                        })
                        .ok_or_else(|| {
                            invalid("Escolha outro estádio do catálogo ou remova o vínculo.")
                                .at(key)
                        })?
                } else if GROUND_FIELDS[slot].3 == 1 {
                    if !matches!(original, 0 | 255) {
                        return Err(invalid(
                            "A opção do estádio usa um valor desconhecido neste save.",
                        )
                        .at(key));
                    }
                    match parsed {
                        Some(0) => 0,
                        Some(1) => 255,
                        _ => return Err(invalid("Selecione Sim ou Não.").at(key)),
                    }
                } else {
                    parsed
                        .filter(|&value| value >= 0 || value == original)
                        .ok_or_else(|| {
                            invalid("Informe um inteiro entre zero e 2.147.483.647.").at(key)
                        })?
                };
                let mut values = values;
                values[slot] = number;
                grounds[role] = Some(values);
                continue;
            }
            let field = club_fields()
                .find(|field| field.key == key)
                .ok_or_else(|| invalid("Campo desconhecido na ficha de clube."))?;
            if !self.club_profiles.editable(club, &row, field)
                || !self.club_profiles.supports(&row, field)
                || self.record_details(id, &row, field).is_none()
            {
                return Err(invalid("Campo indisponível neste save.").at(key));
            }
            let unavailable = || invalid("Campo indisponível neste save.").at(key);
            let before = row.bytes(field).ok_or_else(unavailable)?;
            let offset = row.offset(field, club).ok_or_else(unavailable)?;
            let patch = if *value == field.value(before) {
                None
            } else {
                let after = match field.kind {
                    Kind::BoardGoal => value
                        .parse::<u8>()
                        .ok()
                        .filter(|goal| BOARD_GOALS.iter().any(|&(allowed, _)| allowed == *goal))
                        .map(|goal| vec![before[0] & 0x80 | goal].into_boxed_slice())
                        .ok_or_else(|| invalid("Selecione um objetivo da temporada.")),
                    Kind::BoardFinanceGoal => match value.as_str() {
                        "0" => Ok(vec![before[0] & !8].into_boxed_slice()),
                        "1" => Ok(vec![before[0] | 8].into_boxed_slice()),
                        _ => Err(invalid("Selecione Sim ou Não para a meta financeira.")),
                    },
                    Kind::BoardPosition => {
                        let max = board_max
                            .filter(|_| (1..=i32::from(i8::MAX)).contains(&i32_at(before, 0)))
                            .ok_or_else(|| {
                                invalid("Colocação esperada indisponível neste save.").at(key)
                            })?;
                        value
                            .parse::<i32>()
                            .ok()
                            .filter(|position| (1..=max).contains(position))
                            .map(|position| Box::from(position.to_le_bytes()) as Box<[u8]>)
                            .ok_or_else(|| invalid(format!("Informe uma colocação de 1 a {max}.")))
                    }
                    Kind::LeaguePlace(period) => {
                        let max = season_place_max
                            .filter(|_| {
                                period == RecordPeriod::Season
                                    && row.league_place_context(field).is_some_and(
                                        |(competition, _)| competition == record_division,
                                    )
                            })
                            .unwrap_or(LEAGUE_PLACE_MAX);
                        value
                            .parse::<i32>()
                            .ok()
                            .filter(|position| (1..=max).contains(position))
                            .map(|position| Box::from([(position - 1) as u8]) as Box<[u8]>)
                            .ok_or_else(|| invalid(format!("Informe uma colocação de 1 a {max}.")))
                    }
                    Kind::LeaguePlaceYear | Kind::TotalRecordYear => {
                        let max = self.current_date.ok_or_else(unavailable)?.year() as u16;
                        value
                            .parse::<u16>()
                            .ok()
                            .filter(|year| (1..=max).contains(year))
                            .map(|year| Box::from(year.to_le_bytes()) as Box<[u8]>)
                            .ok_or_else(|| invalid(format!("Informe um ano de 1 a {max}.")))
                    }
                    Kind::LeaguePlaceCompetition if value == &field.value(before) => {
                        Ok(before.into())
                    }
                    _ => self.encode_club_field(id, field, value),
                }
                .map_err(|error| error.at(key))?;
                if matches!(
                    field.kind,
                    Kind::PlayerRecordHolder(_, PlayerRecordLayout::AppearanceAge)
                ) && !row.appearance_age(field, &after).is_some_and(|age| age > 0)
                {
                    return Err(invalid(
                        "O jogador precisa ter uma data de nascimento válida anterior à partida.",
                    )
                    .at(key));
                }
                if let Some(max) = Self::match_goals_max(&row, field)
                    && i32::from(after[0]) > max
                {
                    return Err(invalid(format!(
                        "A marca deve ficar entre 1 e {max}, conforme o placar."
                    ))
                    .at(key));
                }
                (after.as_ref() != before).then(|| Patch {
                    offset,
                    before: before.into(),
                    after,
                })
            };
            if field.kind == Kind::AverageAttendance(RecordPeriod::Season) {
                let stats = row.season_attendance.as_ref().ok_or_else(unavailable)?;
                let total = patch
                    .as_ref()
                    .map(|patch| {
                        let after = stats.total_for(i32_at(&patch.after, 0)).ok_or_else(|| {
                            invalid(format!("Informe uma média até {}.", stats.max_average()))
                                .at(key)
                        })?;
                        Ok::<_, crate::Error>(Patch::bytes(
                            stats.total_offset,
                            stats.total.to_le_bytes(),
                            after.to_le_bytes(),
                        ))
                    })
                    .transpose()?;
                updates.insert(SEASON_ATTENDANCE_TOTAL, total);
            }
            updates.insert(field.key, patch);
        }
        let effective = |field: &Field| {
            match updates.get(field.key) {
                Some(patch) => patch.as_ref(),
                None => existing.and_then(|map| map.get(field.key)),
            }
            .map(|patch| patch.after.as_ref())
            .or_else(|| row.bytes(field))
        };
        for field in FIELDS
            .iter()
            .filter(|field| matches!(field.kind, Kind::Rival | Kind::StaffPreference { .. }))
        {
            if updates.get(field.key).is_some_and(Option::is_some)
                || (existing.is_some_and(|map| map.contains_key(field.key))
                    && !updates.contains_key(field.key))
            {
                let target = i32_at(effective(field).unwrap(), 0);
                if target >= 0
                    && FIELDS.iter().any(|other| {
                        other.kind == field.kind
                            && other.offset != field.offset
                            && i32_at(effective(other).unwrap(), 0) == target
                    })
                {
                    let message = if field.kind == Kind::Rival {
                        "O clube já ocupa outra vaga de rival."
                    } else {
                        "A pessoa já ocupa outra vaga nesta lista."
                    };
                    return Err(invalid(message).at(field.key));
                }
            }
        }
        for [[high, ..], [low, ..]] in &ATTENDANCE_RECORDS {
            if let Some(changed) = [high, low]
                .into_iter()
                .find(|field| updates.contains_key(field.key))
                && self.record_match(id, &row, high).is_some()
                && self.record_match(id, &row, low).is_some()
                && i32_at(effective(high).unwrap(), 0) < i32_at(effective(low).unwrap(), 0)
            {
                return Err(invalid(
                    "O menor público deve ser igual ou inferior ao maior público.",
                )
                .at(changed.key));
            }
        }
        for [best, worst] in &LEAGUE_PLACES {
            let competitions = [
                best.place_competition_field(),
                worst.place_competition_field(),
            ];
            if let Some(changed) = [best, worst]
                .into_iter()
                .chain(competitions.into_iter().flatten())
                .find(|field| updates.contains_key(field.key))
                && let (Some((best_competition, _)), Some((worst_competition, _))) = (
                    row.league_place_context(best),
                    row.league_place_context(worst),
                )
                && competitions[0]
                    .and_then(effective)
                    .map_or(best_competition, |bytes| i32_at(bytes, 0))
                    == competitions[1]
                        .and_then(effective)
                        .map_or(worst_competition, |bytes| i32_at(bytes, 0))
                && effective(best).unwrap()[0] > effective(worst).unwrap()[0]
            {
                return Err(invalid(
                    "A melhor colocação deve ser igual ou superior à pior na mesma competição.",
                )
                .at(changed.key));
            }
        }
        for [_, start, end] in SEQUENCE_RECORDS.iter().flatten() {
            if let Some(changed) = [start, end]
                .into_iter()
                .find(|field| updates.contains_key(field.key))
                && let (Some(first), Some(last)) = (effective(start), effective(end))
                && Date::decode(first.try_into().unwrap()) > Date::decode(last.try_into().unwrap())
            {
                return Err(
                    invalid("O início deve ser igual ou anterior ao fim da sequência.")
                        .at(changed.key),
                );
            }
        }
        for [wins, losses, unbeaten, winless] in &SEQUENCE_RECORDS {
            for (subset, total, message) in [
                (
                    &wins[0],
                    &unbeaten[0],
                    "As vitórias seguidas não podem superar os jogos sem perder.",
                ),
                (
                    &losses[0],
                    &winless[0],
                    "As derrotas seguidas não podem superar os jogos sem ganhar.",
                ),
            ] {
                if let Some(changed) = [subset, total]
                    .into_iter()
                    .find(|field| updates.contains_key(field.key))
                    && row.has_sequence(subset, subset.offset).is_some()
                    && row.has_sequence(total, total.offset).is_some()
                    && i32_at(effective(subset).unwrap(), 0) > i32_at(effective(total).unwrap(), 0)
                {
                    return Err(invalid(message).at(changed.key));
                }
            }
        }
        let main_stadium = i32_at(effective(&MAIN_STADIUM).unwrap(), 0);
        let ground = stadiums
            .iter()
            .zip(grounds)
            .find_map(|(&stadium, values)| values.filter(|_| main_stadium == stadium));
        let capacity_changed = ground.is_some_and(|values| {
            self.club_profiles
                .ground_values(main_stadium)
                .is_some_and(|current| current[0] != values[0])
        });
        let tickets = match updates.get(SEASON_TICKET_HOLDERS.key) {
            Some(patch) => patch.as_ref().map(|patch| i32_at(&patch.after, 0)),
            None => self.club_profiles.prepared_tickets(id),
        }
        .or_else(|| self.club_profiles.saved_tickets.get(&id).copied());
        if (capacity_changed
            || updates.contains_key(MAIN_STADIUM.key)
            || updates.contains_key(SEASON_TICKET_HOLDERS.key))
            && let Some(tickets) = tickets
            && let Some([capacity, ..]) =
                ground.or_else(|| self.club_profiles.ground_values(main_stadium))
        {
            let field = if updates.contains_key(SEASON_TICKET_HOLDERS.key) {
                SEASON_TICKET_HOLDERS.key
            } else if updates.contains_key(MAIN_STADIUM.key) {
                MAIN_STADIUM.key
            } else {
                "capacity"
            };
            self.validate_ticket_capacity(club, main_stadium, tickets, capacity, field)?;
        }
        let mut ground_edits = Vec::new();
        for ((stadium, values), (seats_field, capacity_field)) in
            stadiums.into_iter().zip(grounds).zip([
                ("seats", "capacity"),
                ("alternate_seats", "alternate_capacity"),
            ])
        {
            if let Some(values) = values {
                let edit = self
                    .club_profiles
                    .make_ground_edit(stadium, id, values, seats_field)?;
                self.validate_shared_ground_tickets(stadium, values[0], Some(id), capacity_field)?;
                ground_edits.push((stadium, edit));
            }
        }
        for (stadium, edit) in ground_edits {
            self.club_profiles.put_ground_edit(stadium, edit);
        }
        let edits = self.club_profiles.edits.entry(id).or_default();
        let balance_changed = updates.get(BALANCE.key).is_some_and(|patch| {
            patch.as_ref().map(|patch| patch.after.as_ref())
                != edits.get(BALANCE.key).map(|patch| patch.after.as_ref())
        });
        if balance_changed {
            self.quick_squad.balance_before.remove(&id);
            self.quick_squad.detach_rival_balance(id);
        }
        for (field, patch) in updates {
            if let Some(patch) = patch {
                edits.insert(field, patch);
            } else {
                edits.remove(field);
            }
        }
        if edits.is_empty() {
            self.club_profiles.edits.remove(&id);
        }
        for (key, patch) in staff_terms {
            let (club, staff, field) = key;
            if field == StaffTerm::End
                && self
                    .club_profiles
                    .staff_terms
                    .get(&key)
                    .map(|patch| &patch.after)
                    != patch.as_ref().map(|patch| &patch.after)
            {
                self.club_profiles.staff_renewal_undo.remove(&(club, staff));
            }
            if let Some(patch) = patch {
                self.club_profiles.staff_terms.insert(key, patch);
            } else {
                self.club_profiles.staff_terms.remove(&key);
            }
        }
        if let Some(edits) = installment_edits {
            self.club_profiles.installments = edits;
        }
        Ok(())
    }

    pub fn undo_club_field(&mut self, id: i32, key: &str, ground: Option<i32>) -> Result<()> {
        if let Some(batch) = key
            .strip_prefix("staff_renewal_batch_")
            .and_then(|value| value.parse::<u32>().ok())
        {
            let members: Vec<_> = self
                .club_profiles
                .staff_renewal_undo
                .iter()
                .filter_map(|(&(club, staff), undo)| {
                    (club == id && undo.batch == batch).then_some(staff)
                })
                .collect();
            if members.is_empty() {
                return Err(super::quick_squad::stale_preview());
            }
            for staff in members {
                self.undo_staff_renewal_end(id, staff);
            }
            return Ok(());
        }
        if key == BALANCE.key
            && let Some(before) = self
                .quick_squad
                .balance_before
                .get(&id)
                .copied()
                .or_else(|| self.quick_squad.rival_balances.get(&id).map(|cash| cash.1))
        {
            self.stage_club(id, &BTreeMap::from([(key.into(), before.to_string())]))?;
            return Ok(());
        }
        if let Some(offset) = key
            .strip_prefix("completed_clause_")
            .and_then(|offset| offset.parse::<u64>().ok())
        {
            let edits = &mut self.club_profiles.completed_clauses;
            if !edits
                .get(&offset)
                .is_some_and(|edit| [edit.payer, edit.original.recipient].contains(&id))
            {
                return Err(invalid("Alteração da cláusula indisponível."));
            }
            edits.remove(&offset);
            return Ok(());
        }
        if let Some(offset) = key
            .strip_prefix(INSTALLMENT_EDIT_PREFIX)
            .and_then(|offset| offset.parse::<u64>().ok())
        {
            let edits = &mut self.club_profiles.installments;
            if !edits
                .get(&offset)
                .is_some_and(|edit| [edit.original.buyer, edit.original.seller].contains(&id))
            {
                return Err(invalid("Alteração de parcelas indisponível."));
            }
            installment_reserve_patches(
                edits
                    .iter()
                    .filter_map(|(&key, edit)| (key != offset).then_some(edit)),
            )?;
            edits.remove(&offset);
            return Ok(());
        }
        if key == "staff_manager_appointment" {
            if let Some(market) = &mut self.club_profiles.managers {
                market.appointments.remove(&id);
            }
            return Ok(());
        }
        if matches!(
            key,
            "national_manager_offer"
                | "national_manager_departure"
                | "national_manager_replacement"
        ) {
            if let Some(market) = &mut self.club_profiles.managers
                && market
                    .national_appointment
                    .as_ref()
                    .is_some_and(|edit| edit.club == id)
            {
                market.national_appointment = None;
            }
            return Ok(());
        }
        if key == "staff_release" {
            self.club_profiles.staff_releases.remove(&id);
            return Ok(());
        }
        if key == "staff_hire" {
            if self.club_profiles.staff_hires.remove(&id).is_some() {
                return Ok(());
            }
            return Err(invalid("Contratação pendente indisponível."));
        }
        if key == "staff_club_move" {
            if self
                .club_profiles
                .staff_club_move
                .as_ref()
                .is_some_and(|edit| edit.clubs.contains(&id))
            {
                self.club_profiles.staff_club_move = None;
                return Ok(());
            }
            return Err(invalid("Mudança de clube pendente indisponível."));
        }
        if key == "manager_swap" {
            if let Some(market) = &mut self.club_profiles.managers
                && market
                    .swap
                    .as_ref()
                    .is_some_and(|swap| swap.clubs.contains(&id))
            {
                market.swap = None;
                return Ok(());
            }
            return Err(invalid("Troca de treinadores pendente indisponível."));
        }
        if let Some((field, staff)) = StaffTerm::from_key(key) {
            if field == StaffTerm::End
                && let Ok(staff) = staff.parse()
                && self.undo_staff_renewal_end(id, staff)
            {
                return Ok(());
            }
            return staff
                .parse::<i32>()
                .ok()
                .and_then(|staff| self.club_profiles.staff_terms.remove(&(id, staff, field)))
                .map(|_| ())
                .ok_or_else(|| invalid("Alteração do contrato da comissão indisponível."));
        }
        if matches!(key, "staff_role_swap" | "chairman_swap") {
            let edits = if key == "chairman_swap" {
                &mut self.club_profiles.chairman_swaps
            } else {
                &mut self.club_profiles.staff_roles
            };
            return edits
                .remove(&id)
                .map(|_| ())
                .ok_or_else(|| invalid("Alteração de cargo pendente indisponível."));
        }
        if id == -328
            && key == "qualification_repair"
            && self.club_profiles.uefa_repair.take().is_some()
        {
            return Ok(());
        }
        if id == -328 && key == "qualification_quota" && !self.club_profiles.quota_edits.is_empty()
        {
            self.club_profiles.quota_edits.clear();
            return Ok(());
        }
        if id == -328
            && let Some(direct) = key
                .strip_prefix("qualification_")
                .and_then(|v| v.parse::<i32>().ok())
        {
            return self
                .club_profiles
                .qualification_edits
                .remove(&direct)
                .map(|_| ())
                .ok_or_else(|| invalid("Troca de classificação pendente indisponível."));
        }
        if key == "cup_entries" {
            return id
                .checked_neg()
                .and_then(|cup| self.club_profiles.cup_edits.remove(&cup))
                .map(|_| ())
                .ok_or_else(|| invalid("Troca de participantes pendente indisponível."));
        }
        if key == "league_ranking" {
            return id
                .checked_neg()
                .and_then(|id| self.club_profiles.ranking_edits.remove(&id))
                .map(|_| ())
                .ok_or_else(|| invalid("Alteração de desempate pendente indisponível."));
        }
        if key == "extra_promotion" && (-9..=-7).contains(&id) {
            return self
                .club_profiles
                .extra_promotions
                .remove(&-id)
                .map(|_| ())
                .ok_or_else(|| invalid("Alteração de vagas pendente indisponível."));
        }
        if matches!(key, "league_movement" | "league_movement_preview") {
            return id
                .checked_neg()
                .and_then(|upper| self.club_profiles.movement_edits.remove(&upper))
                .map(|_| ())
                .ok_or_else(|| invalid("Alteração de vagas pendente indisponível."));
        }
        if key == "points_deduction" {
            return self
                .club_profiles
                .deduction_edits
                .remove(&id)
                .map(|_| ())
                .ok_or_else(|| invalid("Desconto de pontos pendente indisponível."));
        }
        if let Some(game) = key.strip_prefix("fixture_date_") {
            if self
                .club_profiles
                .fixture_edits
                .get(game)
                .is_some_and(|edit| edit.home == id)
            {
                self.club_profiles.fixture_edits.remove(game);
                return Ok(());
            }
            return Err(invalid("Remarcação pendente indisponível."));
        }
        if key == "division_swap" {
            if self
                .club_profiles
                .division_swap
                .as_ref()
                .is_some_and(|swap| swap.clubs.contains(&id))
            {
                self.club_profiles.division_swap = None;
                return Ok(());
            }
            return Err(invalid("Troca de divisão pendente indisponível."));
        }
        if key == STATE_SWAP {
            if self
                .club_profiles
                .state_swap
                .as_ref()
                .is_some_and(|swap| swap.changes.iter().any(|c| c.0 == id))
            {
                self.club_profiles.state_swap = None;
                return Ok(());
            }
            return Err(invalid("Troca de estaduais pendente indisponível."));
        }
        if let Some(stadium) = ground {
            let slot = GROUND_FIELDS
                .iter()
                .position(|(field, ..)| *field == key)
                .ok_or_else(|| invalid("Campo desconhecido na ficha do estádio."))?;
            let current = self
                .club_profiles
                .ground_edits
                .get(&stadium)
                .ok_or_else(|| invalid("A alteração do estádio já foi desfeita."))?;
            let mut values = current.values;
            values[slot] = self.club_profiles.stadium_data[&stadium][slot];
            let edit =
                self.club_profiles
                    .make_ground_edit(stadium, current.owner, values, "seats")?;
            self.validate_shared_ground_tickets(stadium, values[0], None, key)?;
            self.club_profiles.put_ground_edit(stadium, edit);
            return Ok(());
        }
        let field = club_fields()
            .find(|field| field.key == key)
            .ok_or_else(|| invalid("Campo desconhecido na ficha de clube."))?;
        let row = self.club_profile_row(id)?;
        let before = row
            .bytes(field)
            .ok_or_else(|| invalid("Campo indisponível neste save."))?;
        self.stage_club(id, &BTreeMap::from([(key.to_owned(), field.value(before))]))
    }

    pub fn club_changes(&self) -> Vec<ClubChange> {
        let mut changes: Vec<_> = self
            .club_profiles
            .edits
            .iter()
            .flat_map(|(&id, edits)| {
                club_fields().filter_map(move |field| {
                    let patch = edits.get(field.key)?;
                    let club = self.club(id)?;
                    let label = if field.kind == Kind::StadiumOwnership {
                        let stadium = self.club_profiles.linked_stadiums(club)[0];
                        self.club_profiles.stadiums.get(&stadium).map_or_else(
                            || field.label.into(),
                            |item| format!("{} · {}", field.label, item.label).into(),
                        )
                    } else {
                        field.label.into()
                    };
                    Some(ClubChange {
                        id,
                        name: club.name.clone(),
                        field: field.key.into(),
                        label,
                        section: field.section,
                        before: self.display_club_field(field, &patch.before),
                        after: self.display_club_field(field, &patch.after),
                        ground_id: None,
                        ground_name: None,
                        ground_clubs: Vec::new(),
                        honour_id: None,
                        honour_competition: None,
                        staff_renewal_batch: None,
                        rival_batch: (field.key == BALANCE.key)
                            .then(|| self.quick_squad.rival_balances.get(&id).map(|cash| cash.0))
                            .flatten(),
                        honour_clubs: Vec::new(),
                    })
                })
            })
            .collect();
        for edit in self.club_profiles.completed_clauses.values() {
            let row = edit.original;
            let Some(person) = self.person(row.staff) else {
                continue;
            };
            let (payer, recipient) = (
                self.club(edit.payer).unwrap(),
                self.club(row.recipient).unwrap(),
            );
            let owner = if edit.initiator == payer.id {
                payer
            } else {
                recipient
            };
            let describe = |terms| match terms {
                CompletedTransferTerms::ResalePercent(percent) => {
                    format!("{percent}% da próxima venda")
                }
                CompletedTransferTerms::LeagueAppearances { amount, games } => {
                    let matches = if games == 1 {
                        "jogo na liga"
                    } else {
                        "jogos na liga"
                    };
                    format!("£{amount} após {games} {matches}")
                }
                CompletedTransferTerms::InternationalAppearances { amount, games } => {
                    let matches = if games == 1 {
                        "internacionalização"
                    } else {
                        "internacionalizações"
                    };
                    format!("£{amount} após {games} {matches}")
                }
            };
            changes.push(ClubChange {
                id: owner.id,
                name: owner.name.clone(),
                field: format!("completed_clause_{}", row.offset).into(),
                label: format!(
                    "Cláusula de {} · {} → {}",
                    person.name, payer.name, recipient.name
                )
                .into(),
                section: FINANCE,
                before: describe(row.terms),
                after: describe(edit.terms),
                ground_id: None,
                ground_name: None,
                ground_clubs: Vec::new(),
                honour_id: None,
                honour_competition: None,
                staff_renewal_batch: None,
                rival_batch: None,
                honour_clubs: Vec::new(),
            });
        }
        for edit in self.club_profiles.installments.values() {
            let row = edit.original;
            let buyer = self.club(row.buyer).unwrap();
            let seller = self.club(row.seller).unwrap();
            let ordinal = self
                .transfer_installments(buyer.id)
                .and_then(|rows| rows.iter().position(|entry| entry.offset == row.offset))
                .unwrap()
                + 1;
            changes.push(ClubChange {
                id: buyer.id,
                name: buyer.name.clone(),
                field: format!("{INSTALLMENT_EDIT_PREFIX}{}", row.offset).into(),
                label: format!("Compromisso {ordinal} · A pagar a {}", seller.name).into(),
                section: FINANCE,
                before: format!("{} × £{}", row.months, row.amount),
                after: format!("{} × £{}", edit.months, edit.amount),
                ground_id: None,
                ground_name: None,
                ground_clubs: Vec::new(),
                honour_id: None,
                honour_competition: None,
                staff_renewal_batch: None,
                rival_batch: None,
                honour_clubs: Vec::new(),
            });
        }
        changes.extend(self.fixture_changes());
        changes.extend(self.quota_change());
        changes.extend(self.qualification_changes());
        changes.extend(self.cup_changes());
        changes.extend(self.ranking_changes());
        changes.extend(self.movement_changes());
        changes.extend(self.extra_promotion_changes());
        changes.extend(self.deduction_changes());
        if let Some(swap) = &self.club_profiles.division_swap {
            let division_name =
                |club: &Club| self.club_profiles.divisions[&club.division].label.clone();
            for i in 0..2 {
                let club = self.club(swap.clubs[i]).unwrap();
                let other = self.club(swap.clubs[1 - i]).unwrap();
                let mut before = division_name(club);
                let mut after = division_name(other);
                if let Some(groups) = swap.groups {
                    before.push_str(&format!(" · {}", groups[i]));
                    after.push_str(&format!(" · {}", groups[1 - i]));
                }
                if let Some(change) = swap.reschedule.filter(|change| change.club == club.id)
                    && let Some(opponent) = self.club(change.opponent)
                {
                    before.push_str(&format!(
                        " · Data original do jogo herdado contra {} em {}",
                        opponent.name,
                        change.before.iso()
                    ));
                    after.push_str(&format!(
                        " · Jogo contra {} em {}",
                        opponent.name,
                        change.after.iso()
                    ));
                }
                changes.push(ClubChange {
                    id: club.id,
                    name: club.name.clone(),
                    field: "division_swap".into(),
                    label: if swap.groups.is_some() {
                        "Troca de grupo"
                    } else {
                        "Troca de divisão"
                    }
                    .into(),
                    section: HISTORY,
                    before,
                    after,
                    ground_id: None,
                    ground_name: None,
                    ground_clubs: Vec::new(),
                    honour_id: None,
                    honour_competition: None,
                    staff_renewal_batch: None,
                    rival_batch: None,
                    honour_clubs: Vec::new(),
                });
            }
        }
        if let Some(swap) = &self.club_profiles.state_swap {
            for &(id, from, to) in &swap.changes {
                let club = self.club(id).unwrap();
                changes.push(ClubChange {
                    id: club.id,
                    name: club.name.clone(),
                    field: STATE_SWAP.into(),
                    label: if from == -1 {
                        "Inscrição no estadual da próxima temporada"
                    } else {
                        "Troca de estadual para a próxima temporada"
                    }
                    .into(),
                    section: HISTORY,
                    before: self
                        .club_profiles
                        .divisions
                        .get(&from)
                        .map_or_else(|| "—".into(), |d| d.label.clone()),
                    after: self.club_profiles.divisions[&to].label.clone(),
                    ground_id: None,
                    ground_name: None,
                    ground_clubs: Vec::new(),
                    honour_id: None,
                    honour_competition: None,
                    staff_renewal_batch: None,
                    rival_batch: None,
                    honour_clubs: Vec::new(),
                });
            }
        }
        for (field, section, id, swap) in self
            .club_profiles
            .staff_roles
            .iter()
            .map(|(&id, swap)| ("staff_role_swap", "squad", id, swap))
            .chain(
                self.club_profiles
                    .chairman_swaps
                    .iter()
                    .map(|(&id, swap)| ("chairman_swap", FINANCE, id, swap)),
            )
        {
            let [left, right] = swap.slots;
            let (Some(club), Some(first)) = (self.club(id), self.person(left.staff)) else {
                continue;
            };
            let (label, second) = if right.staff == -1 {
                ("Mudança de cargo", "Vaga livre")
            } else if let Some(second) = self.person(right.staff) {
                let label = if field == "chairman_swap" {
                    "Troca na diretoria"
                } else {
                    "Troca de cargos"
                };
                (label, second.name.as_str())
            } else {
                continue;
            };
            let roles = |first: &str, second: &str| {
                format!("{} · {first}\n{} · {second}", left.role, right.role)
            };
            changes.push(ClubChange {
                id,
                name: club.name.clone(),
                field: field.into(),
                label: label.into(),
                section,
                before: roles(&first.name, second),
                after: roles(second, &first.name),
                ground_id: None,
                ground_name: None,
                ground_clubs: Vec::new(),
                honour_id: None,
                honour_competition: None,
                staff_renewal_batch: None,
                rival_batch: None,
                honour_clubs: Vec::new(),
            });
        }
        for (&(id, staff, field), patch) in &self.club_profiles.staff_terms {
            let (Some(club), Some(person)) = (self.club(id), self.person(staff)) else {
                continue;
            };
            changes.push(ClubChange {
                id,
                name: club.name.clone(),
                field: format!("{}{staff}", field.prefix()).into(),
                label: format!("{} · {}", field.label(), person.name).into(),
                section: "squad",
                before: field.display(&patch.before),
                after: field.display(&patch.after),
                ground_id: None,
                ground_name: None,
                ground_clubs: Vec::new(),
                honour_id: None,
                honour_competition: None,
                staff_renewal_batch: (field == StaffTerm::End)
                    .then(|| {
                        self.club_profiles
                            .staff_renewal_undo
                            .get(&(id, staff))
                            .map(|undo| undo.batch)
                    })
                    .flatten(),
                rival_batch: None,
                honour_clubs: Vec::new(),
            });
        }
        if let Some(market) = &self.club_profiles.managers {
            if let Some(edit) = &market.national_appointment
                && let Some(club) = self.club(edit.club)
            {
                let (field, before, after) = match &edit.action {
                    NationalAction::Offer { scheduled, .. } => {
                        ("national_manager_offer", "—".into(), scheduled.iso())
                    }
                    NationalAction::Departure { incumbent, .. } => (
                        "national_manager_departure",
                        incumbent.clone(),
                        "Dispensa programada".into(),
                    ),
                    NationalAction::Replacement { incumbent, .. } => (
                        "national_manager_replacement",
                        incumbent.clone(),
                        "Proposta preparada".into(),
                    ),
                };
                changes.push(ClubChange {
                    id: club.id,
                    name: club.name.clone(),
                    field: field.into(),
                    label: edit.team.clone().into(),
                    section: "squad",
                    before,
                    after,
                    ground_id: None,
                    ground_name: None,
                    ground_clubs: Vec::new(),
                    honour_id: None,
                    honour_competition: None,
                    staff_renewal_batch: None,
                    rival_batch: None,
                    honour_clubs: Vec::new(),
                });
            }
            for (&id, appointment) in &market.appointments {
                let (Some(club), Some(person)) = (self.club(id), self.person(appointment.staff))
                else {
                    continue;
                };
                changes.push(ClubChange {
                    id,
                    name: club.name.clone(),
                    field: "staff_manager_appointment".into(),
                    label: person.name.clone().into(),
                    section: "squad",
                    before: "—".into(),
                    after: format!(
                        "{} · £{}/semana · {}",
                        appointment.scheduled.iso(),
                        appointment.wage,
                        appointment.end.iso()
                    ),
                    ground_id: None,
                    ground_name: None,
                    ground_clubs: Vec::new(),
                    honour_id: None,
                    honour_competition: None,
                    staff_renewal_batch: None,
                    rival_batch: None,
                    honour_clubs: Vec::new(),
                });
            }
        }
        for (&id, release) in &self.club_profiles.staff_releases {
            let (Some(club), Some(person)) = (self.club(id), self.person(release.staff)) else {
                continue;
            };
            changes.push(ClubChange {
                id,
                name: club.name.clone(),
                field: "staff_release".into(),
                label: person.name.clone().into(),
                section: "squad",
                before: club.name.clone(),
                after: "Sem clube".into(),
                ground_id: None,
                ground_name: None,
                ground_clubs: Vec::new(),
                honour_id: None,
                honour_competition: None,
                staff_renewal_batch: None,
                rival_batch: None,
                honour_clubs: Vec::new(),
            });
        }
        for (&target, hire) in &self.club_profiles.staff_hires {
            let (Some(club), Some(person)) = (self.club(target), self.person(hire.staff)) else {
                continue;
            };
            let terms = ContractRecord::terms(hire.contract[12..54].try_into().unwrap());
            changes.push(ClubChange {
                id: club.id,
                name: club.name.clone(),
                field: "staff_hire".into(),
                label: person.name.clone().into(),
                section: "squad",
                before: "—".into(),
                after: format!(
                    "{} · £{} · {}",
                    club.name,
                    terms.wage,
                    terms.ends_on.unwrap_or_default()
                ),
                ground_id: None,
                ground_name: None,
                ground_clubs: Vec::new(),
                honour_id: None,
                honour_competition: None,
                staff_renewal_batch: None,
                rival_batch: None,
                honour_clubs: Vec::new(),
            });
        }
        if let Some(edit) = &self.club_profiles.staff_club_move
            && let [Some(source), Some(target)] = edit.clubs.map(|id| self.club(id))
            && let Some(person) = self.person(edit.staff)
        {
            changes.push(ClubChange {
                id: source.id,
                name: source.name.clone(),
                field: "staff_club_move".into(),
                label: person.name.clone().into(),
                section: "squad",
                before: source.name.clone(),
                after: target.name.clone(),
                ground_id: None,
                ground_name: None,
                ground_clubs: Vec::new(),
                honour_id: None,
                honour_competition: None,
                staff_renewal_batch: None,
                rival_batch: None,
                honour_clubs: Vec::new(),
            });
        }
        if let Some(market) = &self.club_profiles.managers
            && let Some(swap) = &market.swap
        {
            for id in swap.clubs {
                let (Some(club), Some(next)) = (
                    self.club(id),
                    market
                        .incoming_manager(id)
                        .and_then(|staff| self.person(staff)),
                ) else {
                    continue;
                };
                let Some(before) = self.person(club.manager) else {
                    continue;
                };
                changes.push(ClubChange {
                    id,
                    name: club.name.clone(),
                    field: "manager_swap".into(),
                    label: "Treinador principal".into(),
                    section: "squad",
                    before: before.name.clone(),
                    after: next.name.clone(),
                    ground_id: None,
                    ground_name: None,
                    ground_clubs: Vec::new(),
                    honour_id: None,
                    honour_competition: None,
                    staff_renewal_batch: None,
                    rival_batch: None,
                    honour_clubs: Vec::new(),
                });
            }
        }
        for (&stadium, edit) in &self.club_profiles.ground_edits {
            let ground = &self.club_profiles.stadiums[&stadium];
            let clubs = self.ground_clubs(stadium);
            let owner = self
                .club(edit.owner)
                .filter(|club| self.club_profiles.linked_stadiums(club).contains(&stadium))
                .or_else(|| {
                    self.clubs
                        .iter()
                        .find(|club| self.club_profiles.linked_stadiums(club).contains(&stadium))
                })
                .unwrap_or_else(|| self.club(edit.owner).unwrap());
            let original = self.club_profiles.stadium_data[&stadium];
            for ((field, label, ..), (before, after)) in GROUND_FIELDS
                .into_iter()
                .zip(original.into_iter().zip(edit.values))
            {
                if before != after {
                    let mut affected = clubs.clone();
                    if field == GROUND_NEARBY {
                        for linked in [before, after].into_iter().filter(|&id| id >= 0) {
                            affected.extend(self.ground_clubs(linked));
                        }
                        affected.sort_unstable();
                        affected.dedup();
                    }
                    changes.push(ClubChange {
                        id: owner.id,
                        name: owner.name.clone(),
                        field: field.into(),
                        label: label.into(),
                        section: STADIUM,
                        before: self.display_ground_field(field, before),
                        after: self.display_ground_field(field, after),
                        ground_id: Some(stadium),
                        ground_name: Some(ground.label.clone()),
                        ground_clubs: affected,
                        honour_id: None,
                        honour_competition: None,
                        staff_renewal_batch: None,
                        rival_batch: None,
                        honour_clubs: Vec::new(),
                    });
                }
            }
        }
        let table = &self.club_profiles.honours;
        let changed = table
            .edits
            .iter()
            .filter(|&(id, _)| {
                !table.additions.contains_key(id) && !table.removals.contains_key(id)
            })
            .map(|(&id, edit)| (id, edit.owner, Some(table.records[id].fields())))
            .chain(
                table
                    .additions
                    .iter()
                    .map(|(&id, &(owner, _))| (id, owner, None)),
            )
            .chain(
                table
                    .removals
                    .iter()
                    .map(|(&id, &owner)| (id, owner, Some(table.records[id].fields()))),
            );
        for (id, owner, original) in changed {
            let record = table.record(id).unwrap();
            let removal = table.removals.contains_key(&id);
            let current = if removal {
                None
            } else {
                Some(table.fields(id))
            };
            let podium = |fields: ResultFields| {
                let names = fields.clubs.map(|id| self.honour_club_name(id));
                format!(
                    "Ano {}\nCampeão · {}\nVice · {}\n3º lugar · {}",
                    fields.year, names[0], names[1], names[2]
                )
            };
            let mut clubs = Vec::new();
            let before = original.map_or([EMPTY; 3], |fields| fields.clubs);
            let after = current.map_or([EMPTY; 3], |fields| fields.clubs);
            for club in before.into_iter().chain(after) {
                if club >= 0
                    && !clubs.contains(&club)
                    && (original.map(|fields| fields.year) != current.map(|fields| fields.year)
                        || before
                            .iter()
                            .zip(after)
                            .any(|(&before, after)| (before == club) != (after == club)))
                {
                    clubs.push(club);
                }
            }
            changes.push(ClubChange {
                id: owner,
                name: self.honour_club_name(owner),
                field: if removal { "podium_removal" } else { "podium" }.into(),
                label: if removal {
                    "Remoção de pódio"
                } else {
                    "Pódio"
                }
                .into(),
                section: "history",
                before: original.map_or_else(|| "Sem registro".into(), podium),
                after: current.map_or_else(|| "Sem registro".into(), podium),
                ground_id: None,
                ground_name: None,
                ground_clubs: Vec::new(),
                honour_id: Some(id),
                honour_competition: Some(
                    self.club_profiles.divisions[&record.competition()]
                        .label
                        .clone(),
                ),
                staff_renewal_batch: None,
                rival_batch: None,
                honour_clubs: clubs
                    .into_iter()
                    .map(|id| self.honour_club_name(id))
                    .collect(),
            });
        }
        changes
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn targets_the_balance_within_the_adjustment_range_and_game_rules() {
        let mut input = super::TransferBudget {
            official: false,
            country: Some(*b"BRA"),
            balance: 500_000_000,
            adjustment: 0,
            weeks: 0,
            wages: 0,
            installments: 0,
            spending: 0,
            capacity: None,
            owns_stadium: false,
            professional: true,
            continental: false,
            listed: false,
            training: 0,
            attendance: 0,
            reputation: 0,
            division_reputation: 0,
            manager_reputation: None,
        };
        assert_eq!(
            super::adjustment_for_balance(&input),
            Some((9_000_000, 500_000_000))
        );
        input.official = true;
        assert_eq!(
            super::adjustment_for_balance(&input),
            Some((super::BALANCE_LIMIT, 374_625_000))
        );

        input.official = false;
        input.balance = 10_000;
        input.reputation = 5_001;
        // With division reputation zero, negative raw amounts jump to the 50,000 floor.
        assert_eq!(super::adjustment_for_balance(&input), Some((0, 10_000)));
        input.adjustment = -15_000;
        assert_eq!(super::adjustment_for_balance(&input), Some((0, 10_000)));
        input.division_reputation = 1_700;
        let (adjustment, estimate) = super::adjustment_for_balance(&input).unwrap();
        assert_eq!(estimate, 20_000);
        assert_eq!(
            super::project_transfer_budget(super::TransferBudget {
                adjustment,
                ..input
            }),
            Some(estimate)
        );
        input.balance = 0;
        assert_eq!(super::adjustment_for_balance(&input), None);
    }

    #[test]
    fn applies_each_official_country_budget_limit_at_its_boundary() {
        let cases = [
            (*b"ARG", 5_000_000, 2_500_000, 20),
            (*b"BRA", 2_500_000, 2_500_000, 4),
            (*b"BEL", 15_000_000, 15_000_000, 4),
            (*b"POR", 15_000_000, 15_000_000, 4),
            (*b"FRA", 17_500_000, 17_500_000, 4),
        ];
        for (country, raw_limit, capped_limit, reduction_step) in cases {
            let estimate = |official, adjustment| {
                super::project_transfer_budget(super::TransferBudget {
                    official,
                    country: Some(country),
                    balance: 0,
                    adjustment,
                    weeks: 0,
                    wages: 0,
                    installments: 0,
                    spending: 0,
                    capacity: None,
                    owns_stadium: false,
                    professional: true,
                    continental: false,
                    listed: false,
                    training: 0,
                    attendance: 0,
                    reputation: 0,
                    division_reputation: 0,
                    manager_reputation: None,
                })
            };
            let first_increase = raw_limit + reduction_step;
            assert_eq!(estimate(true, raw_limit - 1), Some(capped_limit - 1));
            assert_eq!(estimate(true, raw_limit), Some(capped_limit));
            assert_eq!(estimate(true, first_increase - 1), Some(capped_limit));
            assert_eq!(estimate(true, first_increase), Some(capped_limit + 1));
            assert_eq!(
                estimate(false, first_increase),
                Some(i64::from(first_increase))
            );
        }
    }

    #[test]
    fn applies_budget_floor_to_clubs_above_the_reputation_threshold() {
        let input = |reputation| super::TransferBudget {
            official: true,
            country: Some(*b"ENG"),
            balance: -10_000_000,
            adjustment: 0,
            weeks: 0,
            wages: 0,
            installments: 0,
            spending: 0,
            capacity: None,
            owns_stadium: false,
            professional: true,
            continental: false,
            listed: false,
            training: 0,
            attendance: 0,
            reputation,
            division_reputation: 18,
            manager_reputation: None,
        };
        assert_eq!(super::project_transfer_budget(input(9_000)), Some(847_058));
        assert_eq!(super::project_transfer_budget(input(5_001)), Some(50_000));
        assert_eq!(super::project_transfer_budget(input(5_000)), Some(0));
    }

    #[test]
    fn truncates_base_budget_threshold_before_applying_manager_reputation() {
        let input = super::TransferBudget {
            official: true,
            country: Some(*b"ENG"),
            balance: 15_000_000,
            adjustment: 0,
            weeks: 0,
            wages: 0,
            installments: 0,
            spending: 0,
            capacity: None,
            owns_stadium: false,
            professional: true,
            continental: false,
            listed: false,
            training: 0,
            attendance: 0,
            reputation: 6_001,
            division_reputation: 0,
            manager_reputation: Some(5_000),
        };
        assert_eq!(super::project_transfer_budget(input), Some(12_749_999));
    }

    #[test]
    fn applies_official_budget_cap_when_country_is_missing() {
        let input = super::TransferBudget {
            official: true,
            country: None,
            balance: 100_000_000,
            adjustment: 0,
            weeks: 0,
            wages: 0,
            installments: 0,
            spending: 12_000_000,
            capacity: None,
            owns_stadium: false,
            professional: true,
            continental: false,
            listed: false,
            training: 0,
            attendance: 0,
            reputation: 6_000,
            division_reputation: 0,
            manager_reputation: None,
        };
        assert_eq!(super::project_transfer_budget(input), Some(37_500_000));
    }

    #[test]
    fn applies_english_budget_factors_with_portuguese_country_code() {
        for country in [*b"ENG", *b"ING"] {
            let input = super::TransferBudget {
                official: true,
                country: Some(super::budget_country_code(country, "Inglaterra")),
                balance: 15_778_716,
                adjustment: -2_000_000,
                weeks: 16,
                wages: 551_703,
                installments: 0,
                spending: 0,
                capacity: Some(55_000),
                owns_stadium: false,
                professional: true,
                continental: true,
                listed: true,
                training: 19,
                attendance: 50_000,
                reputation: 9_100,
                division_reputation: 18,
                manager_reputation: Some(5_418),
            };
            assert_eq!(super::project_transfer_budget(input), Some(12_937_860));
        }
    }

    #[test]
    fn resolves_localized_country_codes_for_budget_rules() {
        for (code, label, expected) in [
            (*b"ALE", "Alemanha", *b"GER"),
            (*b"DIN", "Dinamarca", *b"DEN"),
            (*b"ESC", "Escócia", *b"SCO"),
            (*b"EUA", "Estados Unidos", *b"USA"),
            (*b"PGA", "País de Gales", *b"WAL"),
            (*b"SUE", "Suécia", *b"SWE"),
            (*b"ARG", "Argélia", *b"ALG"),
            (*b"ARG", "Argentina", *b"ARG"),
            (*b"IRN", "Irlanda do Norte", *b"NIR"),
            (*b"IRN", "Iran", *b"IRN"),
        ] {
            assert_eq!(super::budget_country_code(code, label), expected);
        }
    }

    #[test]
    fn recognizes_dutch_budget_rules_under_both_saved_country_codes() {
        for (official, code, expected) in
            [(true, *b"HOL", 20_917_500), (false, *b"NED", 31_170_000)]
        {
            assert_eq!(
                super::project_transfer_budget(super::TransferBudget {
                    official,
                    country: Some(code),
                    balance: 0,
                    adjustment: 30_000_000,
                    weeks: 0,
                    wages: 0,
                    installments: 0,
                    spending: 0,
                    capacity: None,
                    owns_stadium: false,
                    professional: true,
                    continental: true,
                    listed: false,
                    training: 0,
                    attendance: 0,
                    reputation: 6_000,
                    division_reputation: 0,
                    manager_reputation: None,
                }),
                Some(expected)
            );
        }
    }

    use super::*;

    #[test]
    fn exports_swapped_venues_with_the_effective_stadium_links() {
        let stage_swap = |profiles: &mut ClubProfiles| {
            profiles.division_swap = Some(DivisionSwap {
                groups: None,
                clubs: [1, 2],
                stadiums: [[10, 11], [20, -1]],
                patches: vec![Patch::bytes(80, 1_i32.to_le_bytes(), 2_i32.to_le_bytes())],
                venues: vec![
                    DivisionSwapVenue::new(100, 10, 1, 0),
                    DivisionSwapVenue::new(179, 11, 1, 1),
                    DivisionSwapVenue::new(258, 20, 0, 0),
                ],
                reschedule: None,
            });
        };
        let stage_stadium = |profiles: &mut ClubProfiles| {
            profiles.edits.insert(
                2,
                BTreeMap::from([(
                    MAIN_STADIUM.key,
                    Patch::bytes(40, 20_i32.to_le_bytes(), 30_i32.to_le_bytes()),
                )]),
            );
        };
        let exported = |profiles: &ClubProfiles| {
            profiles
                .patches()
                .map(|patch| (patch.offset, i32_at(&patch.after, 0)))
                .collect::<BTreeMap<_, _>>()
        };
        let mut stadium_first = ClubProfiles::default();
        stage_stadium(&mut stadium_first);
        stage_swap(&mut stadium_first);
        let mut swap_first = ClubProfiles::default();
        stage_swap(&mut swap_first);
        stage_stadium(&mut swap_first);
        let expected = BTreeMap::from([(40, 30), (80, 2), (100, 30), (179, 30), (258, 10)]);
        assert_eq!(exported(&stadium_first), expected);
        assert_eq!(exported(&swap_first), expected);

        let edits = swap_first.edits.get_mut(&2).unwrap();
        edits.insert(
            RESERVE_STADIUM.key,
            Patch::bytes(44, (-1_i32).to_le_bytes(), 31_i32.to_le_bytes()),
        );
        assert_eq!(
            exported(&swap_first),
            BTreeMap::from([(40, 30), (44, 31), (80, 2), (100, 30), (179, 31), (258, 10)])
        );

        swap_first
            .edits
            .get_mut(&2)
            .unwrap()
            .remove(MAIN_STADIUM.key);
        assert_eq!(
            exported(&swap_first),
            BTreeMap::from([(44, 31), (80, 2), (100, 20), (179, 31), (258, 10)])
        );

        swap_first
            .edits
            .get_mut(&2)
            .unwrap()
            .remove(RESERVE_STADIUM.key);
        assert_eq!(
            exported(&swap_first),
            BTreeMap::from([(80, 2), (100, 20), (179, 20), (258, 10)])
        );
    }

    #[test]
    fn selects_the_latest_financial_news_from_complete_records() {
        let date = Date::parse("2027-03-12").unwrap();
        let mut data = (NEWS_INBOX_CAPACITY as u32).to_le_bytes().to_vec();
        for (id, club, variant, amount, budget, today) in [
            (50_i32, 0_i32, 6_i32, 90_000_i32, 180_000_i32, date),
            (51, 0, 6, 150_000, 300_000, date),
            (49, 0, 6, 10_000, 20_000, date),
            (52, 0, 6, 200_000, 400_000, date.next_day().unwrap()),
            (53, 1, 6, 250_000, 500_000, date),
            (54, 0, 4, 100_000, 0, date),
        ] {
            let mut row = [0; 223];
            row[..4].copy_from_slice(&0x1779_i32.to_le_bytes());
            row[5..9].copy_from_slice(&club.to_le_bytes());
            row[9..13].copy_from_slice(&amount.to_le_bytes());
            row[13..17].copy_from_slice(&budget.to_le_bytes());
            row[17..21].copy_from_slice(&variant.to_le_bytes());
            row[205..213].copy_from_slice(&today.encode());
            row[214..218].copy_from_slice(&id.to_le_bytes());
            data.extend(row);
        }
        for (id, flag, amount) in [
            (60_i32, 0_i32, 300_000_i32),
            (61, 1, 600_000),
            (62, -1, 700_000),
            (63, 2, 900_000),
        ] {
            let mut row = [0; 223];
            row[..4].copy_from_slice(&0x177c_i32.to_le_bytes());
            row[9..13].copy_from_slice(&amount.to_le_bytes());
            row[13..17].copy_from_slice(&flag.to_le_bytes());
            row[205..213].copy_from_slice(&date.encode());
            row[214..218].copy_from_slice(&id.to_le_bytes());
            data.extend(row);
        }
        let inbox_table = 4 + NEWS_ROW_SIZE * NEWS_INBOX_CAPACITY;
        data.resize(inbox_table, 0);
        let wrapped = 4 + 99 * NEWS_ROW_SIZE;
        data.copy_within(4..4 + NEWS_ROW_SIZE, wrapped);
        data[wrapped + 17..wrapped + 21].copy_from_slice(&7_i32.to_le_bytes());
        let inactive = 4 + 50 * NEWS_ROW_SIZE;
        data.copy_within(4..4 + NEWS_ROW_SIZE, inactive);
        data[inactive + 9..inactive + 13].copy_from_slice(&1_000_000_i32.to_le_bytes());
        data[inactive + 214..inactive + 218].copy_from_slice(&99_i32.to_le_bytes());
        for number in [1_i32, 0, 10, 0, 100] {
            data.extend(number.to_le_bytes());
        }
        let block = Block {
            offset: 0,
            size: data.len() as u64,
        };
        let mut input = std::io::Cursor::new(data);
        let news = read_financial_news(&mut input, block, 1, date).unwrap();
        assert_eq!(news.len(), 5);
        assert_eq!(news[&(0, 4)].amount, 100_000);
        assert_eq!(news[&(0, 4)].transfer_budget, None);
        assert_eq!(news[&(0, 6)].amount, 150_000);
        assert_eq!(news[&(0, 6)].transfer_budget, Some(300_000));
        assert_eq!(news[&(0, 6)].date, date);
        assert_eq!(news[&(0, SEASON_END_PAYMENT_NEWS)].amount, 300_000);
        assert_eq!(news[&(0, SHAREHOLDER_DIVIDEND_NEWS)].amount, 700_000);
        assert_eq!(news[&(0, SHAREHOLDER_DIVIDEND_NEWS)].transfer_budget, None);
        assert_eq!(news[&(0, 7)].amount, 90_000);
        let truncated = Block {
            size: block.size - 1,
            ..block
        };
        assert!(
            read_financial_news(&mut input, truncated, 1, date)
                .unwrap()
                .is_empty()
        );
        input.get_mut()[inbox_table + 8..inbox_table + 12].copy_from_slice(&100_i32.to_le_bytes());
        assert!(
            read_financial_news(&mut input, block, 1, date)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn preserves_prepared_names_if_a_replacement_catalog_conflicts() {
        let mut profiles = ClubProfiles {
            save_version: Some(ClubSaveVersion::Restructures),
            ..ClubProfiles::default()
        };
        let full = &FIELDS[0];
        let short = &FIELDS[1];
        assert_eq!(
            profiles.club_name_restriction(full, "Fulham"),
            Some(MISSING_NAME_CATALOG)
        );
        assert_eq!(profiles.club_name_restriction(short, "Fulham"), None);
        profiles
            .set_installation_club_names(["Arsenal"].into_iter())
            .unwrap();
        assert_eq!(
            profiles.club_name_restriction(full, "arsenal"),
            Some(INSTALLATION_NAME_DETAIL)
        );
        assert_eq!(profiles.club_name_restriction(full, "Fulham"), None);
        profiles.edits.insert(
            1,
            BTreeMap::from([("name", Patch::bytes(0, *b"Fulham\0\0", *b"Fulham X"))]),
        );
        for conflicting_name in ["Fulham", "Fulham X"] {
            assert!(
                profiles
                    .set_installation_club_names([conflicting_name].into_iter())
                    .is_err()
            );
        }
        assert_eq!(
            profiles.club_name_restriction(full, "arsenal"),
            Some(INSTALLATION_NAME_DETAIL)
        );
        assert_eq!(profiles.edits.len(), 1);
    }

    #[test]
    fn combines_shared_installment_reserves_and_rejects_overflow() {
        let edit = |offset, reserves, reserve_delta| InstallmentEdit {
            original: PendingInstallment {
                offset,
                buyer: 1,
                seller: 2,
                amount: 210,
                months: 8,
            },
            amount: 400,
            months: 8,
            reserves,
            reserve_delta,
        };
        let first = edit(100, [(10, -150), (50, 50)], 40);
        let second = edit(113, [(10, -150), (60, 100)], 30);
        let patches = installment_reserve_patches([&first, &second].into_iter()).unwrap();
        assert_eq!(
            patches
                .iter()
                .map(|p| (p.offset, i32_at(&p.before, 0), i32_at(&p.after, 0)))
                .collect::<Vec<_>>(),
            [(10, -150, -220), (50, 50, 90), (60, 100, 130)]
        );
        let overflow = edit(126, [(10, i32::MIN), (50, 50)], 1);
        assert!(installment_reserve_patches([&overflow].into_iter()).is_err());
    }

    #[test]
    fn classifies_finances_at_the_game_thresholds_and_on_intervention() {
        for (balance, reputation, intervention, expected) in [
            (16_250_001, 4_500, 0, "Rico"),
            (16_250_000, 4_500, 0, "Estável"),
            (8_000_001, 4_500, 0, "Estável"),
            (8_000_000, 4_500, 0, "Regular"),
            (-1_125_000, 4_500, 0, "Regular"),
            (-1_125_001, 4_500, 0, "Inseguro"),
            (-1_250_001, 5_000, 0, "Inseguro"),
            (-9_250_000, 4_500, 1, "Inseguro"),
            (-9_250_001, 4_500, 0, "Inseguro"),
            (-9_250_001, 4_500, 1, "Falido"),
            (-9_250_001, 4_500, 2, "Inseguro"),
        ] {
            assert_eq!(
                financial_status(balance, reputation, intervention),
                Some(expected)
            );
        }
        assert_eq!(financial_status(i64::MIN, 4_500, 0), None);
        assert_eq!(financial_status(0, 4_500, 3), None);
    }

    #[test]
    fn selects_monthly_interest_at_the_game_thresholds() {
        for (balance, expected) in [
            (1, "0,25% a receber"),
            (0, "Sem juros"),
            (-1, "1,20% a pagar"),
            (-4_499_999, "1,20% a pagar"),
            (-4_500_000, "1,80% a pagar"),
            (-11_249_999, "1,80% a pagar"),
            (-11_250_000, "2,40% a pagar"),
        ] {
            assert_eq!(
                monthly_interest_rate(balance, 4_500).map(|(label, _)| label),
                Some(expected)
            );
        }
        assert_eq!(monthly_interest_rate(i64::MIN, 4_500), None);
        assert_eq!(monthly_interest_rate(-1, 10_001), None);
    }

    #[test]
    fn prefers_the_active_league_file_after_localized_resave() {
        let mut profiles = ClubProfiles::default();
        let english = "English Premier Division_7.tmp";
        let localized = "Primeira Liga Inglesa_7.tmp";
        let block = Block {
            offset: 100,
            size: 80,
        };
        profiles.division_swap_format = Some((block, ClubSaveVersion::Official));
        let club = Club {
            id: 898,
            name: "Bolton Wanderers".into(),
            search: "bolton wanderers".into(),
            manager: -1,
            indexed: true,
            offset: 0,
            nation: 61,
            division: 7,
            reputation: 0,
            secondary_competition: -1,
            stadiums: [-1; 2],
            rivals: [-1; 3],
            has_linked_team: false,
            inbound_loans: 0,
            roster: [-1; super::super::CLUB_ROSTER_SIZE],
        };
        let tier =
            |profiles: &ClubProfiles| profiles.division_swap_tier(&club).map(|(_, tier)| tier);
        profiles
            .league_files
            .insert(7, vec![(english.into(), block)]);
        assert_eq!(profiles.league_file(7).unwrap().0, english);
        assert_eq!(tier(&profiles), Some(0));
        profiles
            .league_files
            .get_mut(&7)
            .unwrap()
            .push((localized.into(), block));
        assert!(profiles.league_file(7).is_none());
        assert_eq!(tier(&profiles), None);
        profiles.divisions.insert(
            7,
            ClubOption {
                id: 7,
                label: "Primeira Liga Inglesa".into(),
                detail: None,
            },
        );
        assert_eq!(profiles.league_file(7).unwrap().0, localized);
        assert_eq!(tier(&profiles), Some(0));
    }
}
