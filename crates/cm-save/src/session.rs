use crate::{
    AttributeValue, Block, CallUp, CareerRow, CareerStats, Error, Index, LoanOptions,
    NewLoanRequest, PreferenceIds, PreferenceTarget, Preferences, Result, ScheduledTransferRequest,
    TransferConditions, TransferExchangeRequest, TransferKind, TransferRequest,
    active_stats::{ACTIVE_FIRST, ACTIVE_LEAGUE, ActiveStats},
    attributes::{Attributes, FIELDS, GOALKEEPER},
    club_calendar::{archive_cutoff, argentine_archive_year, english_premier_division},
    contracts::{
        AcceptedOffers, AgreedTerms, CONTRACT_FLAGS_OFFSET, ContractExpansion, ContractRecord,
        ContractState, ContractTerms, Contracts, LINK_SIZE, LINK_START, LOAN_CUP_OFFSET,
        LOAN_END_OFFSET, LOAN_PARENT_OFFSET, LOAN_WAGE_SHARE_OFFSET, LoanContract, LoanPeriod,
        MAX_WAGE, PlannedLoan, PlayerContracts, ROLE_OFFSET, SCHEDULED_SLOT_OFFSET, SHIRT_OFFSET,
        TERMS_OFFSET, TERMS_SIZE, TRANSFER_OFFSET, loan_record, read_contract_links,
        read_contracts,
    },
    date::Date,
    history::{History, LoanHistory, export_loan_history},
    i32_at, invalid, latin1,
    national::{CallUpChange, CallUpPlan, NationalTeams},
    open_source,
    preferences::{
        CLUB_MANAGER, EMPTY, Person, PreferenceRecord, RECORD_SIZE, RawPreferences,
        STAFF_REFERENCE, field_offset, is_club_list,
    },
    squad::{
        ASKING_PRICE_OFFSET, FITNESS_OFFSETS, FitnessRecord, INJURY_DAYS_OFFSET,
        INJURY_LINK_OFFSET, MORALE_OFFSET, SquadState, VacantInjury, read_fitness,
    },
    suspensions::{
        BAN_SIZE, DisciplineCreation, ENTRY_SIZE as DISCIPLINE_ENTRY_SIZE, NewSuspension,
        Suspension, SuspensionLink, SuspensionRecord, read_suspensions,
    },
    tactics::{SELECTION_SIZE, clear_from_selection, selection_offset, selections},
    transfers::{
        ExistingContractLink, ExistingTransferChange, FutureDeal, PlannedTransfer,
        PlannedTransferContract, ReleaseQueue, TransferBatch, TransferLayout,
    },
    u32_at,
};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, hash_map::Entry},
    fs::{self, File},
    io::{self, BufReader, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[path = "attribute_copy.rs"]
mod attribute_copy;
#[path = "club_links.rs"]
mod club_links;
#[path = "club_profile.rs"]
mod club_profile;
#[path = "future.rs"]
mod future;
#[path = "integrity.rs"]
mod integrity;
pub use integrity::{PreferenceFinding, PreferenceIssue};
#[path = "player_interest.rs"]
mod player_interest;
#[path = "player_position.rs"]
mod player_position;
#[path = "player_search.rs"]
mod player_search;
#[path = "quick_squad.rs"]
mod quick_squad;
#[path = "recruitment.rs"]
mod recruitment;
#[path = "retirement.rs"]
mod retirement;
#[path = "undo.rs"]
mod undo;
pub use attribute_copy::{AttributeCopyDraft, AttributeCopyRow};
pub(crate) use club_profile::financial_wealth_band;
pub use club_profile::{
    ClubChange, ClubDirectoryEntry, ClubField, ClubFinancialNews, ClubHonour, ClubOption,
    ClubOverview, ClubPodium, ClubProfile, ClubStaffRow, CompetitionCalendar, CompetitionGame,
    CompetitionStanding, CupEntryOptions, LeagueImpact, MovementRule, QualificationAllocation,
    QualificationPair, StaffActions, StaffAttribute, StaffAttributeChange, StaffDirectoryEntry,
    StaffImprovementPreset, StaffImprovementPreview, StaffOrder, StaffProfile, StaffRenewalPreview,
    StaffSearch,
};
pub use player_position::PlayerPosition;
pub use player_search::{
    PlayerContractFilters, PlayerSearchField, PlayerStatRange, player_search_fields,
};
pub use quick_squad::{
    LegendOptions, PlayerTransformation, QuickAttributePreset, QuickPresetFit, QuickSquadAction,
    QuickSquadField, QuickSquadPreview, QuickSquadRow, QuickSuggestionSide, TransformationSummary,
};
pub use recruitment::{
    AvailabilityIssue, DepthPlayer, InternalCandidate, PlanPlayer, PlanSection,
    RecruitmentCandidate, RecruitmentDepth, RecruitmentSelection, SquadNeed, SquadPlan,
    SquadReport,
};

const CLUB_SIZE: usize = 581;
const CLUB_NATION_OFFSET: usize = 83;
const CLUB_DIVISION_OFFSET: usize = 87;
const CLUB_ROSTER_OFFSET: usize = 215;
const CLUB_ROSTER_SIZE: usize = 50;
const STAFF_SIZE: usize = 110;
const NAME_SIZE: usize = 60;
const PLAYER_SIZE: usize = 70;
const STAFF_CLUB_OFFSET: usize = 57;
const STAFF_SQUAD_OFFSET: usize = 94;
const STAFF_PLAYER_OFFSET: usize = 97;
const STAFF_EURO_REGISTRATION_OFFSET: usize = 109;
const CLUB_SQUAD_MASK: u8 = 3;
const CLUB_FIRST_TEAM: u8 = 1;
const CLUB_RESERVES: u8 = 2;
// Editor choice only. A linked team uses a different club ID, not different squad bits.
const LINKED_RESERVES: u8 = 3;
const CLUB_LINKED_TEAM_OFFSET: usize = 580;
const SECONDARY_COMPETITION_OFFSET: usize = 96;
const HUMAN_MANAGER_SLOTS: u64 = 16;
const PLAYER_ABILITIES_OFFSET: usize = 5;
const STAFF_NAME_OFFSETS: [usize; 3] = [4, 8, 12];
const NAME_BLOCKS: [&str; 3] = ["first_names.dat", "second_names.dat", "common_names.dat"];
const NAME_DESCRIPTORS: [u64; 3] = [142, 209, 276];
const NAME_COUNT_OFFSET: usize = 55;
const BIRTH_OFFSET: usize = 16;
const NATION_OFFSETS: [usize; 2] = [26, 30];
const INTERNATIONAL_OFFSET: usize = 34;
const NATION_SIZE: usize = 290;
const GAME_DATE_OFFSET: u64 = 3944;
const SAVED_VERSION_OFFSET: u64 = 2004;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug)]
pub struct Club {
    pub id: i32,
    pub name: String,
    search: String,
    manager: i32,
    indexed: bool,
    offset: u64,
    nation: i32,
    division: i32,
    reputation: u16,
    secondary_competition: i32,
    stadiums: [i32; 2],
    rivals: [i32; 3],
    has_linked_team: bool,
    inbound_loans: usize,
    roster: [i32; CLUB_ROSTER_SIZE],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Abilities {
    pub ca: i16,
    pub pa: i16,
}

#[derive(Clone, Copy, Default)]
pub struct PlayerFilters<'a> {
    pub roles: &'a [&'a str],
    pub sides: &'a [&'a str],
    pub nationality: Option<i32>,
    pub age: (Option<i16>, Option<i16>),
    pub ca: (Option<i16>, Option<i16>),
    pub pa: (Option<i16>, Option<i16>),
    pub retirement: Option<&'a str>,
    pub affiliation: Option<PlayerAffiliation>,
    pub contract: PlayerContractFilters<'a>,
    pub stat_ranges: &'a [PlayerStatRange<'a>],
}

#[derive(Clone, Copy)]
pub enum PlayerAffiliation {
    AtClub,
    WithoutClub,
    OnLoan,
}

#[derive(Clone, Copy, Debug)]
pub enum PlayerOrder {
    NameDescending,
    PositionAscending,
    PositionDescending,
    CurrentAscending,
    CurrentDescending,
    PotentialAscending,
    PotentialDescending,
    ScoutRatingAscending,
    ScoutRatingDescending,
    AgeAscending,
    AgeDescending,
}

impl Abilities {
    fn decode(bytes: [u8; 4]) -> Self {
        Self {
            ca: i16::from_le_bytes([bytes[0], bytes[1]]),
            pa: i16::from_le_bytes([bytes[2], bytes[3]]),
        }
    }

    fn encode(self) -> [u8; 4] {
        let [c1, c2] = self.ca.to_le_bytes();
        let [p1, p2] = self.pa.to_le_bytes();
        [c1, c2, p1, p2]
    }
}

#[derive(Debug)]
pub struct Player {
    pub id: i32,
    pub name: String,
    pub club_id: Option<i32>,
    pub abilities: Abilities,
    pub editable: bool,
    retirement: retirement::Retirement,
    academy_arrival: Option<Date>,
    offset: u64,
    staff_offset: u64,
    staff_id: i32,
    without_club: bool,
    no_loan_link: bool,
    name_ids: [i32; 3],
    birth: [u8; 10],
    nations: [i32; 2],
    international: InternationalRecord,
    national_team: i32,
    national_job: u8,
    national_date: [u8; 8],
    squad_flags: u8,
    euro_registration: u8,
    attributes: Attributes,
    preference_id: i32,
    morale: u8,
    asking_price: i32,
    fitness: Option<FitnessRecord>,
    contracts: PlayerContracts,
    suspensions: Vec<SuspensionRecord>,
    search: String,
}

pub struct Page<T> {
    pub total: usize,
    pub items: Vec<T>,
}

pub struct ClubTransferClause {
    pub id: u64,
    pub player: String,
    pub recipient: ClubOption,
    pub payer: Option<ClubOption>,
    pub terms: crate::transfers::CompletedTransferTerms,
    pub appearances: Option<i16>,
    pub games_options: Vec<u8>,
    pub editable: bool,
    pub pending: bool,
}

pub struct Identity {
    pub birth_date: Option<String>,
    pub nationalities: [String; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InternationalRecord {
    pub caps: u8,
    pub goals: u8,
    pub primary_only: Option<bool>,
}

pub struct FutureTransfer<'a> {
    pub kind: TransferKind,
    pub club_id: i32,
    pub club: &'a str,
    pub date: String,
    pub fee: i32,
    pub conditions: TransferConditions,
    pub exchanges: Vec<TransferParticipant<'a>>,
    pub wage: Option<i32>,
    pub contract_end: Option<String>,
}

pub struct TransferParticipant<'a> {
    pub player_id: i32,
    pub name: &'a str,
    pub wage: Option<i32>,
    pub contract_end: Option<String>,
}

struct ScheduledTransferLinks<'a> {
    deal: &'a FutureDeal,
    terms: AgreedTerms,
    exchange: Option<(&'a Player, AgreedTerms)>,
}

impl ScheduledTransferLinks<'_> {
    fn editable(&self) -> bool {
        std::iter::once(self.terms)
            .chain(self.exchange.map(|(_, terms)| terms))
            .all(|terms| {
                terms.native
                    && terms.wage.is_some()
                    && terms.fixed_end.is_some_and(|end| end > self.deal.date)
            })
    }
}

pub struct PendingLoan<'a> {
    pub club: &'a str,
    pub club_id: i32,
    pub end: String,
    pub wage_share: i32,
    pub allow_cup_matches: bool,
    pub allow_parent_matches: bool,
}

pub struct ProfileEdit<'a> {
    pub abilities: Abilities,
    pub names: [&'a str; 3],
    pub birth_date: &'a str,
    pub nationalities: [&'a str; 2],
    pub international: Option<InternationalRecord>,
    pub attributes: &'a [(&'a str, i32)],
    pub preferences: Option<PreferenceIds>,
    pub squad_state: Option<SquadState>,
    pub suspensions: Option<&'a [(u16, u16)]>,
    pub new_suspension: Option<NewSuspension>,
    pub contract: Option<ContractTerms>,
    pub trial_end: Option<&'a str>,
    pub loan_end: Option<&'a str>,
    pub loan_recall: bool,
    pub loan_options: LoanOptions,
    pub new_loan: Option<NewLoanRequest<'a>>,
    pub release_compensation: Option<i32>,
    pub transfer: Option<TransferRequest<'a>>,
}

struct Country {
    id: i32,
    code: [u8; 3],
    continent: i32,
    national_stadium: i32,
    active_league: bool,
    national_management_rating: i32,
    label: String,
    search: String,
    archive_year: Option<u16>,
    admits_foreign_loans: bool,
    english_loan_rules: bool,
    english_work_permits: bool,
    eu_nationality: bool,
    swiss_nationality: bool,
    has_reserve_squad: bool,
    interest_region: u8,
    interest_language: u8,
    interest_economic_band: i8,
    interest_transfer_class: i8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct IdentityEdit {
    birth: [u8; 10],
    nations: [i32; 2],
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct LoanEdit {
    end: Date,
    recall: bool,
    options: LoanOptions,
}

impl LoanEdit {
    fn original(period: LoanPeriod) -> Self {
        Self {
            end: period.end,
            recall: false,
            options: LoanOptions::default(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Change {
    pub player_id: i32,
    pub before: Abilities,
    pub after: Abilities,
}

#[derive(Clone, Copy)]
struct EnglishLoanRules {
    seasonal: u8,
    simultaneous: usize,
    restricted_division: Option<i32>,
}

pub struct Session {
    source: BufReader<File>,
    length: u64,
    clubs: Vec<Club>,
    club_lookup: HashMap<i32, usize>,
    club_links: HashMap<i32, club_links::LinkedTeam>,
    official_club_links: HashMap<i32, club_links::LinkedTeam>,
    club_profiles: club_profile::ClubProfiles,
    club_tactics: Option<ClubTactics>,
    human_staff_range: std::ops::Range<u64>,
    players: Vec<Player>,
    player_lookup: HashMap<i32, usize>,
    edits: BTreeMap<i32, Abilities>,
    names: [NameTable; 3],
    name_growth: [Option<NameGrowth>; 3],
    name_edits: BTreeMap<i32, [Option<NameEdit>; 3]>,
    current_date: Option<Date>,
    countries: Vec<Country>,
    identity_edits: BTreeMap<i32, IdentityEdit>,
    international_edits: BTreeMap<i32, InternationalRecord>,
    national_teams: Option<NationalTeams>,
    call_up_edits: BTreeMap<i32, i32>,
    attribute_edits: BTreeMap<i32, BTreeMap<usize, i32>>,
    preference_audit: integrity::Audit,
    preferences: HashMap<i32, PreferenceRecord>,
    preference_edits: BTreeMap<i32, RawPreferences>,
    preference_batch: BTreeSet<i32>,
    squad_edits: BTreeMap<i32, SquadState>,
    quick_squad: quick_squad::QuickSquad,
    vacant_injuries: Vec<VacantInjury>,
    suspension_edits: BTreeMap<i32, BTreeMap<u16, u16>>,
    new_suspensions: BTreeMap<i32, NewSuspension>,
    discipline_decoded: bool,
    discipline_creation: Option<(DisciplineCreation, u64)>,
    contract_edits: BTreeMap<i32, [u8; TERMS_SIZE]>,
    loan_edits: BTreeMap<i32, LoanEdit>,
    release_queue: Option<(ReleaseQueue, TransferLayout)>,
    english_loan_rules: Option<EnglishLoanRules>,
    release_edits: BTreeMap<i32, i32>,
    accepted_offers: Option<AcceptedOffers>,
    transfer_edits: BTreeMap<i32, PlannedTransfer>,
    pub(crate) scheduled_transfer_edits: BTreeMap<i32, ExistingTransferChange>,
    new_loan_edits: BTreeMap<i32, PlannedLoan>,
    forecasts: Option<retirement::Forecasts>,
    concern_links: Vec<[(i32, u32); 2]>,
    concern_edits: BTreeMap<i32, u64>,
    retirement_flags: Vec<u8>,
    retirement_edits: BTreeMap<i32, Option<Date>>,
    general_links: Option<u64>,
    history: Option<History>,
    active_stats: Option<ActiveStats>,
    history_edits: BTreeMap<i32, BTreeMap<u32, CareerStats>>,
    people: Vec<Person>,
    people_lookup: HashMap<i32, Option<usize>>,
    club_staff_contracts: BTreeMap<i32, ContractState>,
    interest_fifa_rules: Option<bool>,
    interest_languages: Option<player_interest::LanguageTable>,
}

struct NameTable {
    texts: Vec<String>,
    countries: Vec<i32>,
    indexed_rows: bool,
}

struct ClubTactics {
    selections: Block,
    club_count: u64,
    staff_count: u64,
}

enum NameEdit {
    Reference(i32),
    New(String),
}

#[derive(Clone, Copy)]
struct NameGrowth {
    block: Block,
    entry_offset: u64,
    count_offset: u64,
}

#[derive(Clone)]
#[cfg_attr(test, derive(PartialEq))]
pub(crate) struct Patch {
    offset: u64,
    before: Box<[u8]>,
    after: Box<[u8]>,
}

impl Patch {
    pub(crate) fn bytes<const N: usize>(offset: u64, before: [u8; N], after: [u8; N]) -> Self {
        Self {
            offset,
            before: Box::new(before),
            after: Box::new(after),
        }
    }

    pub(crate) fn number(offset: u64, before: u32, after: u32) -> Self {
        Self::bytes(offset, before.to_le_bytes(), after.to_le_bytes())
    }
}

impl Session {
    pub fn open(path: &Path) -> Result<Self> {
        Self::open_with_installation(path, None)
    }

    pub fn open_with_installation(path: &Path, installation: Option<&Path>) -> Result<Self> {
        let file = open_source(path)?;
        let length = file.metadata()?.len();
        let mut source = BufReader::new(file);
        let index = Index::read(&mut source, length)?;
        if index
            .block("news.dat")
            .is_ok_and(|news| news.offset + news.size == length)
            && index.block("human_manager.dat").is_ok()
            && index.block("scout_manager.dat").is_ok()
            && index.block("finance.dat").is_err()
            && index.block("man_conf.dat").is_err()
        {
            return Err(invalid(
                "A gravação do save terminou antes dos blocos financeiros e da diretoria. Abra uma cópia anterior ou grave o jogo novamente.",
            ));
        }
        let current_date = read_current_date(&mut source, &index)?;
        let countries = read_countries(&mut source, &index, current_date)?;
        let english_loan_rules = read_english_loan_rules(&mut source, &index)?;
        let mut clubs = Vec::new();
        let mut club_ids = HashSet::new();
        let club_block = index.block("club.dat")?;
        visit_rows::<CLUB_SIZE>(&mut source, club_block, |offset, row| {
            let id = i32_at(row, 0);
            let name = latin1(&row[4..55]);
            let short = latin1(&row[56..82]);
            if !club_ids.insert(id) {
                return Err(invalid("O save contém clubes com o mesmo identificador."));
            }
            let search = fold_search(&format!("{name} {short}"));
            clubs.push(Club {
                id,
                name,
                search,
                manager: i32_at(row, CLUB_MANAGER),
                indexed: u64::try_from(id) == Ok((offset - club_block.offset) / CLUB_SIZE as u64),
                offset,
                nation: i32_at(row, CLUB_NATION_OFFSET),
                division: i32_at(row, CLUB_DIVISION_OFFSET),
                reputation: club_profile::saved_club_reputation(row),
                secondary_competition: i32_at(row, SECONDARY_COMPETITION_OFFSET),
                stadiums: club_profile::stadium_links(row),
                rivals: club_profile::rival_links(row),
                has_linked_team: row[CLUB_LINKED_TEAM_OFFSET] != 0,
                inbound_loans: 0,
                roster: std::array::from_fn(|index| i32_at(row, CLUB_ROSTER_OFFSET + 4 * index)),
            });
            Ok(())
        })?;
        clubs.sort_by(|a, b| a.search.cmp(&b.search).then(a.id.cmp(&b.id)));
        let club_lookup: HashMap<_, _> = clubs
            .iter()
            .enumerate()
            .map(|(i, club)| (club.id, i))
            .collect();
        let mut club_profiles =
            club_profile::ClubProfiles::read(&mut source, &index, current_date)?;
        let interest_rules = player_interest::InterestRules::for_save(&club_profiles);
        let interest_fifa_rules = if interest_rules.is_some() {
            player_interest::read_fifa_rules(&mut source, &index)?
        } else {
            None
        };
        let interest_languages = match (interest_fifa_rules, index.block("player stats.dat")) {
            (Some(_), Ok(block)) => player_interest::LanguageTable::read(&mut source, block)?,
            _ => None,
        };
        let names = [
            read_names(&mut source, &index, NAME_BLOCKS[0])?,
            read_names(&mut source, &index, NAME_BLOCKS[1])?,
            read_names(&mut source, &index, NAME_BLOCKS[2])?,
        ];
        let mut name_growth = [None; 3];
        for (field, table) in names.iter().enumerate() {
            if table.indexed_rows {
                name_growth[field] = name_growth_for(&mut source, &index, field)?;
            }
        }

        let mut records = HashMap::new();
        let player_block = index.block("player.dat")?;
        let mut players_indexed = true;
        visit_rows::<PLAYER_SIZE>(&mut source, player_block, |offset, row| {
            players_indexed &= u64::try_from(i32_at(row, 0))
                == Ok((offset - player_block.offset) / PLAYER_SIZE as u64);
            let id = i32_at(row, 0);
            let offset = offset + PLAYER_ABILITIES_OFFSET as u64;
            let abilities = Abilities::decode(row[5..9].try_into().unwrap());
            let attributes: [u8; 60] = row[9..69].try_into().unwrap();
            if records
                .insert(
                    id,
                    (offset, abilities, attributes, row[MORALE_OFFSET as usize]),
                )
                .is_some()
            {
                return Err(invalid(
                    "O save contém jogadores com o mesmo identificador.",
                ));
            }
            Ok(())
        })?;
        let mut linked: HashMap<i32, Player> = HashMap::new();
        let mut preference_audit = integrity::Audit::default();
        let mut preferences = read_preferences(&mut source, &mut preference_audit, &index)?;
        let collect_people = preference_audit.available || clubs.iter().any(|club| club.indexed);
        let mut people = Vec::new();
        let mut club_staff_contracts = BTreeMap::new();
        let staff_block = index.block("staff.dat")?;
        let (fitness_records, vacant_injuries) = match index.block("injury.dat") {
            Ok(block) => read_fitness(&mut source, block, staff_block.size / STAFF_SIZE as u64)?,
            Err(_) => (Vec::new(), Vec::new()),
        };
        let contracts = match index.block("contract.dat") {
            Ok(block) => read_contracts(&mut source, block)?,
            Err(_) => Contracts::default(),
        };
        let staff_count = staff_block.size / STAFF_SIZE as u64;
        let forecasts = retirement::read(&mut source, index.block("retire.dat").ok(), staff_count)?;
        let mut retirement_flags = Vec::new();
        let mut concern_links = Vec::new();
        let contract_links = match index.block("general.dat") {
            Ok(block) => read_contract_links(
                &mut source,
                block,
                staff_count,
                &mut retirement_flags,
                &mut concern_links,
            )?,
            Err(_) => None,
        };
        if english_loan_rules.is_some()
            && let Some(links) = &contract_links
        {
            for club in &mut clubs {
                club.inbound_loans = club
                    .roster
                    .iter()
                    .filter(|&&id| {
                        usize::try_from(id)
                            .ok()
                            .and_then(|id| links.get(id))
                            .is_some_and(|&link| contracts.is_inbound_loan(id, club.id, link))
                    })
                    .count();
            }
        }
        let mut discipline = match index.block("discipline.dat") {
            Ok(block) => {
                read_suspensions(&mut source, block, staff_block.size / STAFF_SIZE as u64)?
            }
            Err(_) => Default::default(),
        };
        let mut staff_in_order = true;
        visit_rows::<STAFF_SIZE>(&mut source, staff_block, |staff_offset, row| {
            let ordinal = (staff_offset - staff_block.offset) / STAFF_SIZE as u64;
            let staff_id = i32_at(row, 0);
            club_profiles.record_nonplayer_owner(i32_at(row, 105));
            staff_in_order &= u64::try_from(staff_id) == Ok(ordinal);
            if ordinal < (staff_block.size / STAFF_SIZE as u64).saturating_sub(HUMAN_MANAGER_SLOTS)
                && u64::try_from(staff_id) == Ok(ordinal)
                && let (Some(market), Some(today)) = (&mut club_profiles.managers, current_date)
            {
                market.record_staff(
                    staff_offset,
                    row,
                    contract_links.as_ref().map(|links| links[ordinal as usize]),
                    today,
                );
            }
            let id = i32_at(row, STAFF_PLAYER_OFFSET);
            let record = records.get(&id).filter(|_| id >= 0);
            if record.is_none() && !collect_people {
                return Ok(());
            }
            let preference_id = i32_at(row, STAFF_REFERENCE);
            if let Some(preference) = preferences.get_mut(&preference_id) {
                preference.owners += 1;
            } else if preference_id != EMPTY {
                preference_audit.count_offset = None;
            }
            let club = i32_at(row, STAFF_CLUB_OFFSET);
            let club_id = club_lookup.contains_key(&club).then_some(club);
            let name_ids = STAFF_NAME_OFFSETS.map(|field| i32_at(row, field));
            let [first, last, common] =
                std::array::from_fn(|field| name_at(&names[field].texts, name_ids[field]));
            let full = format!("{first} {last}").trim().to_owned();
            let search = fold_search(&format!("{common} {full}"));
            let display = if common.is_empty() { &full } else { common };
            if collect_people && staff_id >= 0 {
                let name = if display.is_empty() {
                    format!("Pessoa #{staff_id}")
                } else {
                    display.to_owned()
                };
                let club_name = club_id
                    .map(|id| clubs[club_lookup[&id]].name.as_str())
                    .unwrap_or_default();
                people.push(Person {
                    preference_link: record.map(|_| (id, preference_id)),
                    id: staff_id,
                    search: fold_search(&format!("{search} {name} {club_name} #{staff_id}")),
                    name,
                    club: club_id,
                    job: row[61],
                    unattached: club == -1,
                    record_player: (record.is_some() && u64::try_from(staff_id) == Ok(ordinal))
                        .then_some(id),
                });
                if record.is_none()
                    && matches!(row[61], 5..=10)
                    && u64::try_from(staff_id) == Ok(ordinal)
                    && let Some(club) = club_id
                    && let Some(contract) = contracts
                        .resolve(
                            staff_id,
                            club,
                            contract_links.as_ref().map(|links| links[ordinal as usize]),
                        )
                        .current
                        .filter(|record| record.terms.is_some())
                {
                    club_staff_contracts.insert(staff_id, contract);
                }
            }
            let Some(&(offset, abilities, player_attributes, morale)) = record else {
                return Ok(());
            };
            let name = if display.is_empty() {
                format!("Jogador #{id}")
            } else {
                display.to_owned()
            };
            let search = if search.trim().is_empty() {
                fold_search(&name)
            } else {
                search
            };
            let mut player = Player {
                id,
                name,
                club_id,
                abilities,
                editable: true,
                retirement: retirement::resolve(
                    staff_id,
                    ordinal,
                    &retirement_flags,
                    forecasts.as_ref(),
                ),
                academy_arrival: None,
                offset,
                staff_offset,
                staff_id,
                without_club: club == -1,
                no_loan_link: contract_links
                    .as_ref()
                    .and_then(|links| links.get(ordinal as usize))
                    .is_some_and(|links| links[1] == -1),
                name_ids,
                international: InternationalRecord {
                    caps: row[INTERNATIONAL_OFFSET],
                    goals: row[INTERNATIONAL_OFFSET + 1],
                    primary_only: None,
                },
                national_team: i32_at(row, 36),
                national_job: row[40],
                national_date: row[41..49].try_into().unwrap(),
                squad_flags: row[STAFF_SQUAD_OFFSET],
                euro_registration: row[STAFF_EURO_REGISTRATION_OFFSET],
                preference_id,
                morale,
                asking_price: i32_at(row, ASKING_PRICE_OFFSET),
                fitness: fitness_records.get(ordinal as usize).copied(),
                contracts: if u64::try_from(staff_id) == Ok(ordinal) {
                    contracts.resolve(
                        staff_id,
                        club_id.unwrap_or(-1),
                        contract_links.as_ref().map(|links| links[ordinal as usize]),
                    )
                } else if contract_links.is_none() {
                    contracts.resolve(staff_id, club_id.unwrap_or(-1), None)
                } else {
                    PlayerContracts::default()
                },
                suspensions: discipline
                    .records
                    .remove(&(ordinal as u32))
                    .unwrap_or_default(),
                birth: row[BIRTH_OFFSET..BIRTH_OFFSET + 10].try_into().unwrap(),
                nations: NATION_OFFSETS.map(|offset| i32_at(row, offset)),
                attributes: Attributes {
                    player: player_attributes,
                    staff: row[86..94].try_into().unwrap(),
                },
                search,
            };
            match linked.entry(id) {
                Entry::Vacant(entry) => {
                    entry.insert(player);
                }
                Entry::Occupied(mut entry) => {
                    entry.get_mut().editable = false;
                    // Prefer the person with a known club when old records share an ID.
                    if entry.get().club_id.is_none() && player.club_id.is_some() {
                        player.editable = false;
                        entry.insert(player);
                    }
                }
            }
            Ok(())
        })?;
        let mut players: Vec<_> = linked.into_values().collect();
        if staff_in_order && let (Ok(news), Some(today)) = (index.block("news.dat"), current_date) {
            let arrivals = club_profile::read_academy_arrivals(&mut source, news, today)?;
            for player in &mut players {
                player.academy_arrival = arrivals.get(&(player.staff_id, player.name_ids)).copied();
            }
        }
        let release_queue = if staff_in_order
            && contract_links.is_some()
            && let Ok(transfer) = index.block("transfer.dat")
            && let Ok(national) = index.block("nat_club.dat")
            && national.size.is_multiple_of(CLUB_SIZE as u64)
        {
            let layout = TransferLayout {
                clubs: (club_block.size + national.size) / CLUB_SIZE as u64,
                staff: staff_block.size / STAFF_SIZE as u64,
            };
            ReleaseQueue::read(
                &mut source,
                transfer,
                index.entry_offset("transfer.dat"),
                layout,
            )?
            .map(|queue| (queue, layout))
        } else {
            None
        };
        let accepted_offers = match index.block("contract.dat") {
            Ok(block) if release_queue.is_some() => {
                AcceptedOffers::read(&mut source, block, index.entry_offset("contract.dat"))?
            }
            _ => None,
        };
        let history = match (
            index.block("player stats.dat"),
            index.block("player stats history.tmp"),
        ) {
            (Ok(stats), Ok(archive)) if players_indexed && staff_in_order => History::read(
                &mut source,
                stats,
                archive,
                player_block.size / PLAYER_SIZE as u64,
            )?,
            _ => None,
        };
        let active_stats = match index.block("player stats.dat") {
            Ok(stats) if players_indexed && staff_in_order => ActiveStats::read(
                &mut source,
                stats,
                index.entry_offset("player stats.dat"),
                player_block.size / PLAYER_SIZE as u64,
            )?,
            _ => None,
        };
        let national_teams = if staff_in_order {
            NationalTeams::read(&mut source, &index, current_date)?
        } else {
            None
        };
        let club_tactics = match (index.block("tactics.dat"), index.block("nat_club.dat")) {
            (Ok(tactics), Ok(national))
                if staff_in_order && national.size.is_multiple_of(CLUB_SIZE as u64) =>
            {
                let club_count = (club_block.size + national.size) / CLUB_SIZE as u64;
                selections(&mut source, tactics)?
                    .filter(|block| block.size / SELECTION_SIZE as u64 >= club_count)
                    .map(|selections| ClubTactics {
                        selections,
                        club_count,
                        staff_count: staff_block.size / STAFF_SIZE as u64,
                    })
            }
            _ => None,
        };
        if let Some(teams) = &national_teams {
            for player in &mut players {
                player.international.primary_only = teams.primary_only(player.staff_id);
            }
        }
        let general_links = index
            .block("general.dat")
            .ok()
            .filter(|_| contract_links.is_some())
            .map(|block| block.offset + LINK_START);
        if !staff_in_order {
            club_profiles.managers = None;
            for player in &mut players {
                player.fitness = None;
                player.suspensions.clear();
            }
        }
        if clubs.is_empty() || players.is_empty() {
            return Err(invalid(
                "O save não contém clubes e jogadores reconhecíveis.",
            ));
        }
        players.sort_by_cached_key(|p| (fold_search(&p.name), p.id));
        let player_lookup = players.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
        if let Some(links) = &contract_links {
            club_profiles.index_staff_release_links(links, &club_staff_contracts);
        }
        people.sort_by_cached_key(|person| (fold_search(&person.name), person.id));
        let mut people_lookup = HashMap::new();
        for (i, person) in people.iter().enumerate() {
            people_lookup
                .entry(person.id)
                .and_modify(|unique| *unique = None)
                .or_insert(Some(i));
        }
        let official_club_links = if club_profiles.uses_official_club_names() {
            club_links::official_links(&clubs)
        } else {
            HashMap::new()
        };
        let staff_count = staff_block.size / STAFF_SIZE as u64;
        let human_staff_range = if staff_in_order
            && staff_count >= HUMAN_MANAGER_SLOTS
            && index.block("human_manager.dat").is_ok()
        {
            staff_count - HUMAN_MANAGER_SLOTS..staff_count
        } else {
            0..0
        };
        let mut session = Self {
            source,
            length,
            clubs,
            club_lookup,
            club_links: HashMap::new(),
            official_club_links,
            club_profiles,
            club_tactics,
            human_staff_range,
            players,
            player_lookup,
            edits: BTreeMap::new(),
            names,
            name_growth,
            name_edits: BTreeMap::new(),
            current_date,
            countries,
            identity_edits: BTreeMap::new(),
            international_edits: BTreeMap::new(),
            national_teams,
            call_up_edits: BTreeMap::new(),
            attribute_edits: BTreeMap::new(),
            preferences,
            preference_audit,
            preference_edits: BTreeMap::new(),
            preference_batch: BTreeSet::new(),
            squad_edits: BTreeMap::new(),
            quick_squad: Default::default(),
            vacant_injuries,
            suspension_edits: BTreeMap::new(),
            new_suspensions: BTreeMap::new(),
            discipline_decoded: staff_in_order && discipline.decoded,
            discipline_creation: discipline
                .creation
                .filter(|_| staff_in_order)
                .map(|creation| (creation, index.entry_offset("discipline.dat"))),
            contract_edits: BTreeMap::new(),
            loan_edits: BTreeMap::new(),
            release_queue,
            english_loan_rules,
            release_edits: BTreeMap::new(),
            accepted_offers,
            transfer_edits: BTreeMap::new(),
            scheduled_transfer_edits: BTreeMap::new(),
            new_loan_edits: BTreeMap::new(),
            forecasts,
            concern_links: if staff_in_order {
                concern_links
            } else {
                Vec::new()
            },
            concern_edits: BTreeMap::new(),
            retirement_flags,
            retirement_edits: BTreeMap::new(),
            general_links,
            history,
            active_stats,
            history_edits: BTreeMap::new(),
            people,
            people_lookup,
            club_staff_contracts,
            interest_fifa_rules,
            interest_languages,
        };
        if matches!(
            interest_rules,
            Some(player_interest::InterestRules::Restructures2627)
        ) && installation
            .and_then(|folder| session.load_club_links(folder).ok())
            .is_none_or(|count| count == 0)
        {
            session.detect_club_links(path);
        }
        Ok(session)
    }

    pub fn club(&self, id: i32) -> Option<&Club> {
        self.club_lookup.get(&id).map(|&i| &self.clubs[i])
    }

    pub fn player(&self, id: i32) -> Result<&Player> {
        self.player_lookup
            .get(&id)
            .map(|&i| &self.players[i])
            .ok_or_else(|| invalid("Jogador não encontrado neste save. Atualize a busca."))
    }

    pub fn has_career_history(&self, player: &Player) -> bool {
        self.history
            .as_ref()
            .is_some_and(|history| !history.entries(player.id).is_empty())
            || self
                .active_stats
                .as_ref()
                .is_some_and(|stats| stats.entries(player.id).next().is_some())
    }

    fn career_row(&self, player: &Player, id: u32) -> CareerRow<'_> {
        let current = id >= ACTIVE_FIRST;
        let (year, club_id, category, original, can_edit) = if current {
            let category = (id - ACTIVE_FIRST + 1) as u8;
            (
                0,
                player.club_id.unwrap_or(-1),
                category,
                self.active_stats.as_ref().unwrap().original(player.id, id),
                category != 6,
            )
        } else {
            let history = self.history.as_ref().unwrap();
            let (year, club, category, original) = history.row(id);
            (
                year,
                club,
                category,
                original,
                history.possible(player.id, id),
            )
        };
        CareerRow {
            id,
            current,
            year,
            club_id,
            category,
            original,
            club: self.club(club_id).map(|club| club.name.as_str()),
            pending: self
                .history_edits
                .get(&player.id)
                .and_then(|entries| entries.get(&id))
                .copied(),
            editable: player.editable && can_edit,
        }
    }

    pub fn career_history(
        &self,
        player: &Player,
        start: usize,
        limit: usize,
    ) -> Page<CareerRow<'_>> {
        let current = self
            .active_stats
            .iter()
            .flat_map(|stats| stats.entries(player.id));
        let archive = self
            .history
            .as_ref()
            .map_or(&[][..], |history| history.entries(player.id));
        let total = current.clone().count() + archive.len();
        Page {
            total,
            items: current
                .chain(archive.iter().copied().rev())
                .skip(start)
                .take(limit)
                .map(|id| self.career_row(player, id))
                .collect(),
        }
    }

    pub fn pending_career_history(&self, player: &Player) -> Vec<CareerRow<'_>> {
        let Some(edits) = self.history_edits.get(&player.id) else {
            return Vec::new();
        };
        edits
            .keys()
            .rev()
            .map(|&id| self.career_row(player, id))
            .collect()
    }

    pub fn stage_career_history(&mut self, id: i32, edits: &[(u32, CareerStats)]) -> Result<()> {
        let player = self.player(id)?;
        let unavailable = || invalid("Histórico de carreira indisponível para edição.");
        if !player.editable {
            return Err(unavailable());
        }
        let mut pending = self.history_edits.get(&id).cloned().unwrap_or_default();
        let (current, archived): (Vec<_>, Vec<_>) = edits
            .iter()
            .copied()
            .partition(|(id, _)| *id >= ACTIVE_FIRST);
        let active = pending.split_off(&ACTIVE_FIRST);
        if !archived.is_empty() {
            pending = self
                .history
                .as_ref()
                .ok_or_else(unavailable)?
                .prepare(id, &archived, pending)?;
        }
        let active = if current.is_empty() {
            active
        } else {
            self.active_stats
                .as_ref()
                .ok_or_else(unavailable)?
                .prepare(id, &current, active)?
        };
        pending.extend(active);
        self.league_total_after(player, &pending)?;
        if self.new_loan_edits.contains_key(&id) {
            self.loan_history(player, Some(&pending))?;
        }
        if pending.is_empty() {
            self.history_edits.remove(&id);
        } else {
            self.history_edits.insert(id, pending);
        }
        Ok(())
    }

    fn league_total_after(
        &self,
        player: &Player,
        edits: &BTreeMap<u32, CareerStats>,
    ) -> Result<Option<[i16; 2]>> {
        let unavailable = || invalid("O acumulado de liga pelo clube está indisponível.");
        let mut delta = [0; 2];
        if let Some(&after) = edits.get(&ACTIVE_LEAGUE) {
            let active = self.active_stats.as_ref().ok_or_else(unavailable)?;
            delta = after.league_delta(active.original(player.id, ACTIVE_LEAGUE));
        }
        if let (Some(club), Some(history)) = (player.club_id, &self.history) {
            for (&row, &after) in edits.range(..ACTIVE_FIRST) {
                let (_, row_club, category, before) = history.row(row);
                if row_club == club && category == 2 {
                    for (total, difference) in delta.iter_mut().zip(after.league_delta(before)) {
                        *total += difference;
                    }
                }
            }
        }
        if delta == [0; 2] {
            return Ok(None);
        }
        let active = self.active_stats.as_ref().ok_or_else(unavailable)?;
        active.league_after(player.id, delta).map(Some)
    }

    pub fn clubs(&self, query: &str, start: usize, limit: usize) -> Page<&Club> {
        let query = fold_search(query);
        page(
            self.clubs
                .iter()
                .filter(|club| matches_query(&club.search, &query)),
            start,
            limit,
        )
    }

    pub fn players(
        &self,
        query: &str,
        club_id: Option<i32>,
        start: usize,
        limit: usize,
    ) -> Page<&Player> {
        self.players_in_squad(query, club_id, None, start, limit)
    }

    pub fn players_in_squad(
        &self,
        query: &str,
        club_id: Option<i32>,
        squad: Option<u8>,
        start: usize,
        limit: usize,
    ) -> Page<&Player> {
        self.find_players(query, club_id, squad, None, start, limit)
    }

    pub fn find_players(
        &self,
        query: &str,
        club_id: Option<i32>,
        squad: Option<u8>,
        order: Option<PlayerOrder>,
        start: usize,
        limit: usize,
    ) -> Page<&Player> {
        self.find_players_matching(query, order, start, limit, |player| {
            club_id.is_none_or(|id| self.prepared_player_club(player) == Some(id))
                && squad.is_none_or(|team| self.club_team(player) == team)
        })
    }

    pub fn filter_players(
        &self,
        query: &str,
        club_id: Option<i32>,
        order: Option<PlayerOrder>,
        filters: PlayerFilters<'_>,
        start: usize,
        limit: usize,
    ) -> Page<&Player> {
        let stat_ranges = player_search::resolve_stat_ranges(filters.stat_ranges);
        self.find_players_matching(query, order, start, limit, |player| {
            let new_loan = self.new_loan_edits.get(&player.id);
            let club = self.player_directory_club(player);
            let abilities = self.pending(player).unwrap_or(player.abilities);
            club_id.is_none_or(|id| club == Some(id))
                && filters
                    .affiliation
                    .is_none_or(|affiliation| match affiliation {
                        PlayerAffiliation::AtClub => club.is_some(),
                        PlayerAffiliation::WithoutClub => {
                            self.release_edits.contains_key(&player.id)
                                || (player.without_club
                                    && player.no_loan_link
                                    && new_loan.is_none())
                        }
                        PlayerAffiliation::OnLoan => {
                            new_loan.is_some() || player.contracts.loan.is_some()
                        }
                    })
                && filters
                    .retirement
                    .is_none_or(|key| self.effective_retirement(player).key() == key)
                && (filters.roles.is_empty() && filters.sides.is_empty()
                    || self
                        .player_position(player)
                        .matches_filters(filters.roles, filters.sides))
                && filters.nationality.is_none_or(|id| {
                    self.identity_edits
                        .get(&player.id)
                        .map_or(player.nations, |identity| identity.nations)
                        .contains(&id)
                })
                && matches_player_range(filters.age, || self.player_age(player))
                && matches_player_range(filters.ca, || valid_ability(abilities.ca))
                && matches_player_range(filters.pa, || valid_ability(abilities.pa))
                && self.matches_player_contract(player, filters.contract)
                && stat_ranges.as_ref().is_some_and(|ranges| {
                    ranges.is_empty()
                        || self.matches_player_stats(player, club, abilities.ca, ranges)
                })
        })
    }

    pub fn player_directory_club(&self, player: &Player) -> Option<i32> {
        if self.release_edits.contains_key(&player.id) {
            return None;
        }
        self.new_loan_edits
            .get(&player.id)
            .map(|loan| loan.destination)
            .or_else(|| self.prepared_player_club(player))
    }

    fn find_players_matching(
        &self,
        query: &str,
        order: Option<PlayerOrder>,
        start: usize,
        limit: usize,
        matches_filters: impl Fn(&Player) -> bool,
    ) -> Page<&Player> {
        let query = fold_search(query);
        let matches = self
            .players
            .iter()
            .filter(|p| matches_query(&p.search, &query) && matches_filters(p));
        let Some(order) = order else {
            return page(matches, start, limit);
        };
        let mut players: Vec<_> = matches.collect();
        let abilities = |player: &&Player| self.pending(player).unwrap_or(player.abilities);
        // IEEE-754 bits preserve order for the finite non-negative percentages.
        let scout_key = |player: &&Player| self.player_scout_rating(player).to_bits();
        match order {
            PlayerOrder::NameDescending => {
                players.sort_by_cached_key(|p| Reverse(fold_search(&p.name)))
            }
            PlayerOrder::PositionAscending => {
                players.sort_by_cached_key(|p| self.player_position(p).sort_key())
            }
            PlayerOrder::PositionDescending => {
                players.sort_by_cached_key(|p| Reverse(self.player_position(p).sort_key()))
            }
            PlayerOrder::CurrentAscending => players.sort_by_cached_key(|p| abilities(p).ca),
            PlayerOrder::CurrentDescending => {
                players.sort_by_cached_key(|p| Reverse(abilities(p).ca))
            }
            PlayerOrder::PotentialAscending => players.sort_by_cached_key(|p| abilities(p).pa),
            PlayerOrder::PotentialDescending => {
                players.sort_by_cached_key(|p| Reverse(abilities(p).pa))
            }
            PlayerOrder::ScoutRatingAscending => players.sort_by_cached_key(scout_key),
            PlayerOrder::ScoutRatingDescending => {
                players.sort_by_cached_key(|p| Reverse(scout_key(p)))
            }
            PlayerOrder::AgeAscending => players.sort_by_cached_key(|player| {
                let age = self.player_age(player);
                (age.is_none(), age)
            }),
            PlayerOrder::AgeDescending => players.sort_by_cached_key(|player| {
                let age = self.player_age(player);
                (age.is_none(), Reverse(age))
            }),
        }
        Page {
            total: players.len(),
            items: players.into_iter().skip(start).take(limit).collect(),
        }
    }

    pub fn transfer_exchange_players(
        &self,
        target_id: i32,
        buyer_id: i32,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Page<&Player> {
        let query = fold_search(query);
        page(
            self.players.iter().filter(|player| {
                player.club_id == Some(buyer_id)
                    && matches_query(&player.search, &query)
                    && self.can_exchange_player(player, target_id, buyer_id)
            }),
            start,
            limit,
        )
    }

    pub fn pending(&self, player: &Player) -> Option<Abilities> {
        self.edits.get(&player.id).copied()
    }

    pub fn names(&self, player: &Player) -> [&str; 3] {
        self.resolve_names(player.name_ids)
    }

    pub fn pending_names<'a>(&'a self, player: &Player) -> Option<[&'a str; 3]> {
        self.name_edits.get(&player.id).map(|edits| {
            std::array::from_fn(|field| match &edits[field] {
                Some(NameEdit::New(name)) => name,
                Some(NameEdit::Reference(id)) => name_at(&self.names[field].texts, *id),
                None => name_at(&self.names[field].texts, player.name_ids[field]),
            })
        })
    }

    fn resolve_names(&self, ids: [i32; 3]) -> [&str; 3] {
        std::array::from_fn(|field| name_at(&self.names[field].texts, ids[field]))
    }

    pub fn supports_new_names(&self) -> [bool; 3] {
        self.name_growth.map(|growth| growth.is_some())
    }

    pub fn name_matches(
        &self,
        field: usize,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<&str>> {
        let table = self
            .names
            .get(field)
            .ok_or_else(|| invalid("Campo de nome inválido."))?;
        let query = fold_search(query);
        let mut seen = HashSet::new();
        Ok(page(
            table.texts.iter().map(|name| name.trim()).filter(|name| {
                !name.is_empty() && matches_query(&fold_search(name), &query) && seen.insert(*name)
            }),
            start,
            limit,
        ))
    }

    pub fn stage_profile(&mut self, id: i32, abilities: Abilities, names: [&str; 3]) -> Result<()> {
        let player = self.player(id)?;
        let original = player.name_ids;
        let mut edits = [None, None, None];
        for (field, name) in names.into_iter().enumerate() {
            let table = &self.names[field].texts;
            let name = name.trim();
            if name == name_at(table, original[field]) {
                continue;
            }
            if field == 2 && name.is_empty() {
                if table.first().is_some_and(|entry| entry.trim().is_empty()) {
                    edits[field] = Some(NameEdit::Reference(0));
                    continue;
                }
                return Err(invalid(
                    "Este save não tem uma referência vazia para remover o nome comum.",
                )
                .at("name-2"));
            }
            let existing = table
                .iter()
                .position(|entry| !name.is_empty() && entry.trim() == name)
                .and_then(|index| i32::try_from(index).ok());
            edits[field] = Some(match existing {
                Some(id) => NameEdit::Reference(id),
                None if self.name_growth[field].is_some() => {
                    if name.is_empty()
                        || name.chars().count() > 49
                        || name
                            .chars()
                            .any(|ch| ch.is_control() || u8::try_from(ch).is_err())
                    {
                        return Err(invalid(format!(
                            "{} deve ter de 1 a 49 caracteres do alfabeto Latin-1.",
                            ["O primeiro nome", "O sobrenome", "O nome comum"][field]
                        ))
                        .at(format!("name-{field}")));
                    }
                    NameEdit::New(name.to_owned())
                }
                None => {
                    return Err(invalid(format!(
                        "Escolha {} existente nas sugestões do save.",
                        ["um primeiro nome", "um sobrenome", "um nome comum"][field]
                    ))
                    .at(format!("name-{field}")));
                }
            });
        }
        self.stage(id, abilities)?;
        if edits.iter().all(Option::is_none) {
            self.name_edits.remove(&id);
        } else {
            self.name_edits.insert(id, edits);
        }
        Ok(())
    }

    pub fn country_matches(&self, query: &str, start: usize, limit: usize) -> Page<&str> {
        let query = fold_search(query);
        page(
            self.countries
                .iter()
                .filter(|country| matches_query(&country.search, &query))
                .map(|country| country.label.as_str()),
            start,
            limit,
        )
    }

    pub fn player_nationalities(&self) -> Vec<ClubOption> {
        self.countries
            .iter()
            .map(|country| ClubOption {
                id: country.id,
                label: country.label.clone(),
                detail: None,
            })
            .collect()
    }

    pub fn player_age(&self, player: &Player) -> Option<i16> {
        let birth = self
            .identity_edits
            .get(&player.id)
            .map_or(player.birth, |identity| identity.birth);
        Date::decode(birth[..8].try_into().unwrap())?.age_at(self.current_date?)
    }

    pub fn retirement(&self, player: &Player) -> (&'static str, Option<String>) {
        self.effective_retirement(player).display()
    }

    pub fn academy_arrival(&self, player: &Player) -> Option<String> {
        player.academy_arrival.map(Date::iso)
    }

    pub fn current_date(&self) -> Option<String> {
        self.current_date.map(Date::iso)
    }

    pub(crate) fn transfer_installments(
        &self,
        club: i32,
    ) -> Option<&[crate::transfers::PendingInstallment]> {
        self.release_queue.as_ref()?.0.installments(club)
    }

    pub fn club_transfer_clauses(
        &self,
        club: i32,
        start: usize,
        limit: usize,
    ) -> Option<Page<ClubTransferClause>> {
        self.club(club).filter(|club| club.indexed)?;
        let rows = self.release_queue.as_ref()?.0.completed_clauses()?;
        let option = |club: &Club| ClubOption {
            id: club.id,
            label: club.name.clone(),
            detail: None,
        };
        let clauses = rows.iter().filter_map(|row| {
            let person = self.person(row.staff)?;
            let recipient = self.club(row.recipient).filter(|club| club.indexed)?;
            let payer = row
                .buyer
                .or_else(|| self.transfer_clause_contract_club(row.staff));
            let payer = payer
                .and_then(|id| self.club(id))
                .filter(|club| club.indexed);
            (recipient.id == club || payer.is_some_and(|payer| payer.id == club))
                .then_some((row, person, recipient, payer))
        });
        let page = page(clauses, start, limit);
        Some(Page {
            total: page.total,
            items: page
                .items
                .into_iter()
                .map(|(row, person, recipient, payer)| {
                    let pending = self.club_profiles.completed_clause_terms(row.offset);
                    let terms = pending.unwrap_or(row.terms);
                    let editable = self.editable_transfer_clause_payer(*row).is_some();
                    let appearances = editable
                        .then(|| self.transfer_clause_appearances(*row))
                        .flatten();
                    let games_options: Vec<u8> = appearances
                        .into_iter()
                        .flat_map(|count| row.milestones(count))
                        .collect();
                    let editable = editable
                        && (!games_options.is_empty()
                            || terms
                                .games()
                                .is_none_or(|games| row.allows_payment(games, appearances)));
                    ClubTransferClause {
                        id: row.offset,
                        player: person.name.clone(),
                        recipient: option(recipient),
                        payer: payer.map(option),
                        terms,
                        appearances,
                        games_options,
                        editable,
                        pending: pending.is_some(),
                    }
                })
                .collect(),
        })
    }

    fn transfer_clause_contract_club(&self, staff: i32) -> Option<i32> {
        let player = self.player(self.person(staff)?.record_player?).ok()?;
        player.contracts.primary.map(|contract| contract.club)
    }

    fn transfer_clause_appearances(
        &self,
        row: crate::transfers::CompletedTransferClause,
    ) -> Option<i16> {
        use crate::transfers::CompletedTransferTerms;
        if !self.club_profiles.uses_official_club_names()
            && !self.club_profiles.uses_installation_club_names()
        {
            return None;
        }
        let player = self.player(self.person(row.staff)?.record_player?).ok()?;
        if self.release_edits.contains_key(&player.id) {
            return None;
        }
        match row.terms {
            CompletedTransferTerms::LeagueAppearances { .. }
                if player.contracts.loan.is_none()
                    && !self.new_loan_edits.contains_key(&player.id) =>
            {
                let appearances = player.contracts.primary?.league_appearances;
                (appearances >= 0).then_some(appearances)
            }
            CompletedTransferTerms::InternationalAppearances { .. } => {
                let (original, pending) = self.international(player);
                pending
                    .unwrap_or(original)
                    .caps
                    .checked_sub(row.international_baseline?)
                    .map(i16::from)
            }
            _ => None,
        }
    }

    fn validate_transfer_clause_games(
        &self,
        row: crate::transfers::CompletedTransferClause,
        revised: crate::transfers::CompletedTransferTerms,
    ) -> Result<()> {
        if matches!(
            revised,
            crate::transfers::CompletedTransferTerms::ResalePercent(_)
        ) && revised != row.terms
            && let Some(id) = self
                .person(row.staff)
                .and_then(|person| person.record_player)
        {
            let fee = if let Some(change) = self.scheduled_transfer_edits.get(&id) {
                change.update.map(|deal| deal.fee)
            } else if let Some(deal) = self.transfer_edits.get(&id) {
                Some(deal.fee)
            } else {
                self.release_queue
                    .as_ref()
                    .and_then(|(queue, _)| queue.future_deal(row.staff))
                    .map(|deal| deal.fee)
            };
            if let Some(fee) = fee {
                revised.validate_resale(fee)?;
            }
        }
        if let Some(games) = revised.games()
            && revised != row.terms
            && !row.allows_payment(games, self.transfer_clause_appearances(row))
        {
            return Err(invalid(
                "Escolha um marco disponível acima do número de partidas já disputadas.",
            ));
        }
        Ok(())
    }

    fn validate_deal_payments(
        &self,
        player: &Player,
        caps: u8,
        new: Option<&PlannedTransfer>,
        change: Option<&ExistingTransferChange>,
    ) -> Result<()> {
        let Some((queue, _)) = &self.release_queue else {
            return Ok(());
        };
        let original = queue.future_deal(player.staff_id);
        let (fee, terms) = if let Some(deal) = new.or_else(|| change?.update.as_ref()) {
            (deal.fee, deal.conditions)
        } else if let Some(deal) = original.filter(|_| change.is_none()) {
            (deal.fee, deal.conditions)
        } else {
            return Ok(());
        };
        if original.is_none_or(|deal| {
            (terms.international_bonus, terms.international_games)
                != (
                    deal.conditions.international_bonus,
                    deal.conditions.international_games,
                )
        }) || caps > player.international.caps
        {
            terms.validate_caps(caps)?;
        }
        if original.is_none_or(|deal| fee != deal.fee)
            && let Some(row) = queue.completed_clauses().and_then(|rows| {
                rows.iter().find(|row| {
                    row.active
                        && row.staff == player.staff_id
                        && row.buyer == player.club_id
                        && row.buyer.is_some()
                })
            })
        {
            self.club_profiles
                .completed_clause_terms(row.offset)
                .unwrap_or(row.terms)
                .validate_resale(fee)
                .map_err(|error| error.at("transfer-fee"))?;
        }
        Ok(())
    }

    fn validate_caps_payment(&self, player: &Player, caps: u8) -> Result<()> {
        if caps != player.international.caps
            && let Some(rows) = self
                .release_queue
                .as_ref()
                .and_then(|(queue, _)| queue.completed_clauses())
            && let Some(row) = rows
                .iter()
                .find(|row| row.staff == player.staff_id && row.international_baseline.is_some())
        {
            let terms = self
                .club_profiles
                .completed_clause_terms(row.offset)
                .unwrap_or(row.terms);
            row.validate_caps(terms, player.international.caps, caps)?;
        }
        Ok(())
    }

    fn editable_transfer_clause_payer(
        &self,
        row: crate::transfers::CompletedTransferClause,
    ) -> Option<i32> {
        let payer = self.transfer_clause_contract_club(row.staff)?;
        (row.active
            && payer != row.recipient
            && row.buyer.is_none_or(|buyer| buyer == payer)
            && [payer, row.recipient]
                .into_iter()
                .all(|id| self.club(id).is_some_and(|club| club.indexed)))
        .then_some(payer)
    }

    pub fn has_country_catalog(&self) -> bool {
        !self.countries.is_empty()
    }

    pub fn identity(&self, player: &Player) -> Identity {
        self.resolve_identity(IdentityEdit {
            birth: player.birth,
            nations: player.nations,
        })
    }

    pub fn pending_identity(&self, player: &Player) -> Option<Identity> {
        self.identity_edits
            .get(&player.id)
            .map(|&edit| self.resolve_identity(edit))
    }

    pub fn international(
        &self,
        player: &Player,
    ) -> (InternationalRecord, Option<InternationalRecord>) {
        (
            player.international,
            self.international_edits.get(&player.id).copied(),
        )
    }

    pub fn call_up(&self, player: &Player) -> Option<CallUp<'_>> {
        self.national_teams.as_ref()?.call_up(
            player.staff_id,
            player.national_team,
            player.squad_flags,
        )
    }

    pub fn call_up_options(&self, player: &Player) -> Option<Vec<(i32, &str)>> {
        let teams = self.national_teams.as_ref()?;
        self.current_date?;
        if !player.editable {
            return None;
        }
        let current = self.current_call_up_id(player);
        match self.call_up(player)? {
            CallUp::Selected { .. } if player.national_job == 11 && teams.editable(current) => {
                Some(vec![(current, teams.team_name(current)?)])
            }
            CallUp::Free
                if player.national_job == 0 && self.squad_state(player).injury.is_none() =>
            {
                let (nations, birth) = self
                    .identity_edits
                    .get(&player.id)
                    .map_or((player.nations, player.birth), |edit| {
                        (edit.nations, edit.birth)
                    });
                let age = i16::from_le_bytes([birth[8], birth[9]]);
                let international = self
                    .international_edits
                    .get(&player.id)
                    .unwrap_or(&player.international);
                let mut teams: Vec<_> = teams
                    .candidates(nations, international.caps, international.primary_only, age)
                    .collect();
                teams.sort_unstable_by_key(|&(_, name)| name);
                (!teams.is_empty()).then_some(teams)
            }
            _ => None,
        }
    }

    pub fn pending_call_up(&self, player: &Player) -> Option<(i32, Option<&str>)> {
        let &target = self.call_up_edits.get(&player.id)?;
        Some((target, self.national_teams.as_ref()?.team_name(target)))
    }

    pub fn current_call_up_id(&self, player: &Player) -> i32 {
        NationalTeams::selection_id(player.national_team, player.squad_flags)
    }

    pub fn stage_call_up(&mut self, id: i32, target: i32) -> Result<()> {
        let player = self.player(id)?;
        let mut edits = self.call_up_edits.clone();
        if target == self.current_call_up_id(player) {
            edits.remove(&id);
        } else {
            edits.insert(id, target);
        }
        self.call_up_plan(&edits)?;
        self.call_up_edits = edits;
        Ok(())
    }

    fn call_up_plan(&mut self, edits: &BTreeMap<i32, i32>) -> Result<CallUpPlan> {
        if edits.is_empty() {
            return Ok(CallUpPlan::default());
        }
        let unavailable =
            || invalid("A convocação solicitada está indisponível para este jogador.");
        let today = self.current_date.ok_or_else(unavailable)?;
        let teams = self.national_teams.as_ref().ok_or_else(unavailable)?;
        let mut changes = Vec::new();
        let mut patches = Vec::new();
        for (&id, &target) in edits {
            let player = self.player(id)?;
            let options = self.call_up_options(player).ok_or_else(unavailable)?;
            let from = self.current_call_up_id(player);
            if target == -1 && from == -1
                || target != -1 && !options.iter().any(|&(team, _)| team == target)
            {
                return Err(unavailable());
            }
            let (link, flags) = if target == -1 {
                (-1, 0)
            } else {
                teams.selection_link(target).ok_or_else(unavailable)?
            };
            let offset = player.staff_offset;
            changes.push(CallUpChange {
                staff: player.staff_id,
                from,
                to: target,
                moving_club: self.new_loan_edits.contains_key(&id),
            });
            patches.push(Patch::number(
                offset + 36,
                player.national_team as u32,
                link as u32,
            ));
            patches.push(Patch::bytes(
                offset + 40,
                [player.national_job],
                [if target == -1 { 0 } else { 11 }],
            ));
            let club_squad = if self.new_loan_edits.contains_key(&id) {
                CLUB_FIRST_TEAM
            } else {
                self.club_team(player)
            };
            patches.push(Patch::bytes(
                offset + STAFF_SQUAD_OFFSET as u64,
                [player.squad_flags],
                [club_squad | flags],
            ));
            if target != -1 && player.national_date != today.encode() {
                patches.push(Patch::bytes(
                    offset + 41,
                    player.national_date,
                    today.encode(),
                ));
            }
        }
        let mut plan = teams.plan(&mut self.source, &changes)?;
        plan.patches.extend(patches);
        Ok(plan)
    }

    fn resolve_identity(&self, edit: IdentityEdit) -> Identity {
        Identity {
            birth_date: Date::decode(edit.birth[..8].try_into().unwrap()).map(Date::iso),
            nationalities: edit.nations.map(|id| {
                if id == -1 {
                    return String::new();
                }
                self.countries
                    .iter()
                    .find(|country| country.id == id)
                    .map_or_else(|| format!("#{id}"), |country| country.label.clone())
            }),
        }
    }

    pub fn stage_full_profile(
        &mut self,
        id: i32,
        abilities: Abilities,
        names: [&str; 3],
        birth_date: &str,
        nationalities: [&str; 2],
    ) -> Result<()> {
        let player = self.player(id)?;
        let original = IdentityEdit {
            birth: player.birth,
            nations: player.nations,
        };
        let edited = self.prepare_identity(original, birth_date, nationalities)?;
        self.stage_profile(id, abilities, names)?;
        if edited == original {
            self.identity_edits.remove(&id);
        } else {
            self.identity_edits.insert(id, edited);
        }
        Ok(())
    }

    fn prepare_identity(
        &self,
        original: IdentityEdit,
        birth_date: &str,
        nationalities: [&str; 2],
    ) -> Result<IdentityEdit> {
        let visible = self.resolve_identity(original);
        let mut edited = original;
        if birth_date != visible.birth_date.as_deref().unwrap_or_default() {
            let current = self
                .current_date
                .ok_or_else(|| invalid("A data da carreira está indisponível.").at("birth-date"))?;
            edited.birth = Date::parse(birth_date)
                .and_then(|date| date.birth_record(current))
                .map_err(|error| error.at("birth-date"))?;
        }
        for (field, name) in nationalities.into_iter().enumerate() {
            let name = name.trim();
            if name == visible.nationalities[field] {
                continue;
            }
            edited.nations[field] = if field == 1 && name.is_empty() && self.has_country_catalog() {
                -1
            } else {
                self.countries
                    .iter()
                    .find(|country| country.label == name)
                    .ok_or_else(|| {
                        invalid(format!(
                            "Escolha uma {} nas sugestões do save.",
                            ["nacionalidade primária", "nacionalidade secundária"][field]
                        ))
                        .at(format!("nation-{field}"))
                    })?
                    .id
            };
        }
        if edited.nations != original.nations
            && edited.nations[0] >= 0
            && edited.nations[0] == edited.nations[1]
        {
            return Err(
                invalid("Escolha uma nacionalidade secundária diferente da primária.")
                    .at("nation-1"),
            );
        }
        Ok(edited)
    }

    pub fn attributes<'a>(
        &'a self,
        player: &'a Player,
    ) -> impl Iterator<Item = AttributeValue> + 'a {
        let edits = self.attribute_edits.get(&player.id);
        let original_goalkeeper = FIELDS[GOALKEEPER].raw(&player.attributes);
        let goalkeeper = edits
            .and_then(|edits| edits.get(&GOALKEEPER))
            .copied()
            .unwrap_or(original_goalkeeper);
        let ca = self.pending(player).unwrap_or(player.abilities).ca;
        FIELDS.iter().enumerate().map(move |(index, &field)| {
            let original_raw = field.raw(&player.attributes);
            let original = field.display(original_raw, player.abilities.ca, original_goalkeeper);
            let raw = edits
                .and_then(|edits| edits.get(&index))
                .copied()
                .unwrap_or(original_raw);
            field.value(raw, original_raw, original, ca, goalkeeper)
        })
    }

    pub fn stage_with_attributes(
        &mut self,
        id: i32,
        abilities: Abilities,
        names: [&str; 3],
        birth_date: &str,
        nationalities: [&str; 2],
        inputs: &[(&str, i32)],
    ) -> Result<()> {
        let player = self.player(id)?;
        let mut targets = BTreeMap::new();
        for &(key, value) in inputs {
            let index = FIELDS
                .iter()
                .position(|f| f.key == key)
                .ok_or_else(|| invalid("Campo de atributo desconhecido."))?;
            if targets.insert(index, value).is_some() {
                return Err(invalid("O mesmo atributo foi enviado mais de uma vez."));
            }
        }
        let mut edits = self.attribute_edits.get(&id).cloned().unwrap_or_default();
        let goalkeeper = targets
            .get(&GOALKEEPER)
            .or_else(|| edits.get(&GOALKEEPER))
            .copied()
            .unwrap_or_else(|| FIELDS[GOALKEEPER].raw(&player.attributes));
        for (index, value) in targets {
            let field = FIELDS[index];
            let original = field.raw(&player.attributes);
            let raw = field
                .encode(value, original, abilities.ca, goalkeeper)
                .map_err(|error| error.at(format!("attribute-{}", field.key)))?;
            if raw == original {
                edits.remove(&index);
            } else {
                edits.insert(index, raw);
            }
        }
        self.stage_full_profile(id, abilities, names, birth_date, nationalities)?;
        let previous = self.attribute_edits.get(&id);
        self.quick_squad.detach(id, |field| match field {
            QuickSquadField::Attribute(index) => {
                previous.and_then(|fields| fields.get(&index)) != edits.get(&index)
            }
            _ => false,
        });
        if edits.is_empty() {
            self.attribute_edits.remove(&id);
        } else {
            self.attribute_edits.insert(id, edits);
        }
        Ok(())
    }

    pub(super) fn person(&self, id: i32) -> Option<&Person> {
        self.people_lookup
            .get(&id)
            .copied()
            .flatten()
            .map(|i| &self.people[i])
    }

    fn record_staff_id(&self, player: &Player) -> Option<i32> {
        self.person(player.staff_id)
            .filter(|person| person.record_player == Some(player.id) && player.editable)
            .map(|person| person.id)
    }

    pub fn club_record_players(&self, query: &str, start: usize, limit: usize) -> Page<ClubOption> {
        let query = fold_search(query);
        let players = page(
            self.players
                .iter()
                .filter(|player| matches_query(&player.search, &query))
                .filter_map(|player| Some((self.record_staff_id(player)?, player))),
            start,
            limit,
        );
        Page {
            total: players.total,
            items: players
                .items
                .into_iter()
                .map(|(id, player)| ClubOption {
                    id,
                    label: player.name.clone(),
                    detail: player
                        .club_id
                        .and_then(|id| self.club(id))
                        .map(|club| club.name.clone()),
                })
                .collect(),
        }
    }

    fn preference_target(&self, list: usize, id: i32) -> Option<PreferenceTarget> {
        if id == EMPTY {
            return None;
        }
        if is_club_list(list) {
            return Some(PreferenceTarget {
                id,
                name: self.club(id).map(|c| c.name.clone()),
                club: None,
            });
        }
        let person = self.person(id);
        Some(PreferenceTarget {
            id,
            name: person.map(|person| person.name.clone()),
            club: person
                .and_then(|person| person.club)
                .and_then(|id| self.club(id))
                .map(|club| club.name.clone()),
        })
    }

    pub fn preference_options(
        &self,
        list: usize,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<PreferenceTarget>> {
        if list >= 4 {
            return Err(invalid("Lista de preferências desconhecida."));
        }
        let query = fold_search(query);
        let choices = if is_club_list(list) {
            page(
                self.clubs
                    .iter()
                    .filter(|club| club.id >= 0 && matches_query(&club.search, &query))
                    .map(|club| club.id),
                start,
                limit,
            )
        } else {
            page(
                self.people
                    .iter()
                    .filter(|person| {
                        self.person(person.id).is_some() && matches_query(&person.search, &query)
                    })
                    .map(|person| person.id),
                start,
                limit,
            )
        };
        Ok(Page {
            total: choices.total,
            items: choices
                .items
                .into_iter()
                .filter_map(|id| self.preference_target(list, id))
                .collect(),
        })
    }

    pub fn preferences(&self, player: &Player) -> Option<Preferences> {
        let (original, editable) = self.preference_base(player)?;
        let targets = |lists: &RawPreferences| {
            std::array::from_fn(|list| lists[list].map(|id| self.preference_target(list, id)))
        };
        let club = player.club_id.and_then(|id| self.club(id));
        let manager = club.and_then(|club| {
            if let Some(manager) = self
                .club_profiles
                .managers
                .as_ref()
                .and_then(|market| market.incoming_manager(club.id))
            {
                return self.person(manager);
            }
            self.person(club.manager)
                .filter(|person| person.club == Some(club.id) && matches!(person.job, 5 | 12))
        });
        Some(Preferences {
            creating: player.preference_id == EMPTY,
            in_batch: self.preference_batch.contains(&player.id),
            original: targets(&original),
            pending: self.preference_edits.get(&player.id).map(targets),
            editable,
            current_club: club.and_then(|club| self.preference_target(0, club.id)),
            manager: manager.and_then(|person| self.preference_target(2, person.id)),
        })
    }

    fn prepare_preferences(
        &self,
        player: &Player,
        lists: PreferenceIds,
    ) -> Result<Option<RawPreferences>> {
        let (original, editable) = self.preference_base(player).ok_or_else(|| {
            invalid("Este jogador não tem um registro de preferências disponível.")
        })?;
        let lists = lists.map(|slots| slots.map(|id| id.unwrap_or(EMPTY)));
        if original == lists {
            return Ok(None);
        }
        if !editable {
            return Err(invalid(
                "O vínculo de preferências deste jogador é ambíguo.",
            ));
        }
        for (list, slots) in lists.iter().enumerate() {
            for (slot, &id) in slots.iter().enumerate() {
                if id == original[list][slot] || id == EMPTY {
                    continue;
                }
                let target_exists = if is_club_list(list) {
                    self.club(id).is_some()
                } else {
                    self.person(id).is_some()
                };
                if id < 0 || !target_exists {
                    return Err(invalid(
                        "Escolha um vínculo existente na busca de preferências.",
                    ));
                }
                if slots
                    .iter()
                    .enumerate()
                    .any(|(other, &value)| other != slot && value == id)
                {
                    return Err(invalid(
                        "Este vínculo já está na mesma lista de preferências.",
                    ));
                }
            }
        }
        Ok(Some(lists))
    }

    fn set_preference_edit(&mut self, id: i32, original: RawPreferences, lists: RawPreferences) {
        let previous = self.preference_edits.get(&id).unwrap_or(&original);
        self.quick_squad.detach(id, |field| {
            matches!(field, QuickSquadField::DislikedClub(slot) if previous[1][slot] != lists[1][slot])
        });
        if lists == original {
            self.preference_edits.remove(&id);
        } else {
            self.preference_edits.insert(id, lists);
        }
    }

    pub fn squad_state(&self, player: &Player) -> SquadState {
        SquadState {
            club_team: self
                .linked_team_assignment(player)
                .map(|(side, _, _)| side)
                .or_else(|| {
                    self.club_team_edit_offset(player)
                        .map(|_| player.squad_flags & CLUB_SQUAD_MASK)
                }),
            morale: player.morale,
            fitness: player.fitness.map(|record| record.values[0]),
            match_fitness: player.fitness.map(|record| record.values[1]),
            shirt_number: player.contracts.current.and_then(ContractState::number),
            squad_status: player
                .contracts
                .primary
                .map(|contract| (contract.role >> 4) & 7),
            transfer_status: player
                .contracts
                .primary
                .and_then(ContractState::transfer_status),
            asking_price: player.club_id.map(|_| player.asking_price),
            injury: player
                .fitness
                .and_then(|record| record.injury)
                .map(|injury| injury.recovery),
        }
    }

    pub fn pending_squad_state(&self, player: &Player) -> Option<SquadState> {
        self.squad_edits.get(&player.id).copied()
    }

    fn club_team(&self, player: &Player) -> u8 {
        if player
            .club_id
            .is_some_and(|id| self.linked_team(id).is_some())
        {
            return player.squad_flags & CLUB_SQUAD_MASK;
        }
        self.pending_squad_state(player)
            .and_then(|state| state.club_team)
            .unwrap_or(player.squad_flags & CLUB_SQUAD_MASK)
    }

    fn linked_team_assignment(&self, player: &Player) -> Option<(u8, &Club, u64)> {
        let origin = self.club(player.club_id?)?;
        let link = self.linked_team(origin.id)?;
        let partner = self.club(link.partner)?;
        let senior = if link.is_senior {
            origin.id
        } else {
            partner.id
        };
        let queue = &self.release_queue.as_ref()?.0;
        if !player.editable
            || !player.no_loan_link
            || !player
                .contracts
                .primary
                .is_some_and(|contract| contract.club == senior)
            || queue.has_agreed_deal(player.staff_id)
            || queue.contains(player.staff_id)
            || origin
                .roster
                .iter()
                .filter(|&&staff| staff == player.staff_id)
                .count()
                != 1
            || partner.roster.contains(&player.staff_id)
        {
            return None;
        }
        let tactics = self.club_tactics.as_ref()?;
        let selection = selection_offset(tactics.selections, origin.id as u64)?;
        let side = if link.is_senior {
            CLUB_FIRST_TEAM
        } else {
            LINKED_RESERVES
        };
        Some((side, partner, selection))
    }

    pub fn can_move_between_linked_teams(&self, player: &Player) -> bool {
        self.linked_team_assignment(player).is_some()
    }

    fn pending_linked_destination(&self, player: &Player) -> Option<i32> {
        let pending = self.pending_squad_state(player)?.club_team?;
        let (current, destination, _) = self.linked_team_assignment(player)?;
        (pending != current).then_some(destination.id)
    }

    pub fn prepared_player_club(&self, player: &Player) -> Option<i32> {
        self.pending_linked_destination(player).or(player.club_id)
    }

    fn alternate_club_team(&self, player: &Player, original: Option<u8>) -> Option<u8> {
        match original {
            Some(CLUB_FIRST_TEAM) if self.can_move_between_linked_teams(player) => {
                Some(LINKED_RESERVES)
            }
            Some(CLUB_FIRST_TEAM) => Some(CLUB_RESERVES),
            Some(CLUB_RESERVES | LINKED_RESERVES) => Some(CLUB_FIRST_TEAM),
            _ => None,
        }
    }

    pub fn roster_team_destination(&self, player: &Player) -> Option<u8> {
        let original = self.squad_state(player).club_team;
        let destination = if self
            .pending_squad_state(player)
            .is_some_and(|pending| pending.club_team != original)
        {
            original
        } else {
            self.alternate_club_team(player, original)
        }?;
        self.validate_club_team_change(player, original, Some(destination), false, false)
            .ok()?;
        Some(destination)
    }

    pub fn stage_roster_team_move(&mut self, id: i32, club: i32, destination: u8) -> Result<()> {
        let player = self.player(id)?;
        if self.prepared_player_club(player) != Some(club)
            || self.roster_team_destination(player) != Some(destination)
        {
            return Err(invalid(
                "Este remanejamento está indisponível no elenco atual.",
            ));
        }
        let original = self.squad_state(player);
        let mut state = self.pending_squad_state(player).unwrap_or(original);
        state.club_team = Some(destination);
        self.set_squad_edit(id, original, state);
        Ok(())
    }

    fn set_squad_edit(&mut self, id: i32, original: SquadState, state: SquadState) {
        let previous = self.squad_edits.get(&id).copied().unwrap_or(original);
        self.quick_squad.detach_changed_fields(id, previous, state);
        if state == original {
            self.squad_edits.remove(&id);
        } else {
            self.squad_edits.insert(id, state);
        }
    }

    fn validate_club_team_change(
        &self,
        player: &Player,
        original: Option<u8>,
        target: Option<u8>,
        new_loan: bool,
        new_transfer_or_release: bool,
    ) -> Result<()> {
        if target == original {
            return Ok(());
        }
        let id = player.id;
        if new_loan || self.new_loan_edits.contains_key(&id) {
            return Err(invalid(
                "Remova o remanejamento ou o empréstimo pendente antes de preparar a outra ação.",
            )
            .at("squad-club_team"));
        }
        if let Some((_, destination, _)) = self.linked_team_assignment(player) {
            if new_transfer_or_release
                || self.transfer_edits.contains_key(&id)
                || self.release_edits.contains_key(&id)
                || self.pending_exchange_for(player, None).is_some()
            {
                return Err(invalid(
                    "Desfaça a outra movimentação de clube para remanejar o jogador.",
                )
                .at("squad-club_team"));
            }
            let reserved = self.linked_roster_reservations(destination.id, id)
                + self
                    .new_loan_edits
                    .values()
                    .filter(|loan| loan.destination == destination.id)
                    .count();
            if destination
                .roster
                .iter()
                .filter(|&&member| member == -1)
                .count()
                <= reserved
            {
                return Err(
                    invalid("O elenco vinculado de destino está sem vagas.").at("squad-club_team")
                );
            }
        }
        Ok(())
    }

    fn linked_roster_reservations(&self, club: i32, excluding: i32) -> usize {
        self.squad_edits
            .keys()
            .filter(|&&id| {
                id != excluding
                    && self.pending_linked_destination(&self.players[self.player_lookup[&id]])
                        == Some(club)
            })
            .count()
    }

    fn club_team_edit_offset(&self, player: &Player) -> Option<u64> {
        let club = self.club(player.club_id?)?;
        let tactics = self.club_tactics.as_ref()?;
        let from = player.squad_flags & CLUB_SQUAD_MASK;
        if !player.editable
            || !player.no_loan_link
            || !club.indexed
            || club.has_linked_team
            || !matches!(from, CLUB_FIRST_TEAM | CLUB_RESERVES)
            || !player
                .contracts
                .primary
                .is_some_and(|contract| contract.club == club.id)
            || !self
                .countries
                .iter()
                .any(|country| country.id == club.nation && country.has_reserve_squad)
            || club
                .roster
                .iter()
                .filter(|&&member| member == player.staff_id)
                .count()
                != 1
        {
            return None;
        }
        let mut row = u64::try_from(club.id).ok()?;
        if from == CLUB_RESERVES
            && let Ok(manager) = u64::try_from(club.manager)
            && (tactics.staff_count.saturating_sub(HUMAN_MANAGER_SLOTS)..tactics.staff_count)
                .contains(&manager)
        {
            row = tactics
                .club_count
                .checked_add(tactics.staff_count - manager - 1)?;
        }
        selection_offset(tactics.selections, row)
    }

    fn club_team_patches(
        &mut self,
        edits: &mut Vec<Patch>,
        roster_slots: &mut HashSet<(i32, usize)>,
    ) -> Result<()> {
        let mut removals: BTreeMap<u64, Vec<i32>> = BTreeMap::new();
        for (&id, state) in &self.squad_edits {
            let player = self.player(id)?;
            if let Some((side, destination, selection)) = self.linked_team_assignment(player) {
                if state.club_team.is_some_and(|team| team != side) {
                    if self.new_loan_edits.contains_key(&id)
                        || self.transfer_edits.contains_key(&id)
                        || self.release_edits.contains_key(&id)
                        || self.pending_exchange_for(player, None).is_some()
                    {
                        return Err(invalid(
                            "O jogador tem outra movimentação de clube preparada.",
                        ));
                    }
                    let origin = self.club(player.club_id.unwrap()).unwrap();
                    let source_slot = origin
                        .roster
                        .iter()
                        .position(|&staff| staff == player.staff_id)
                        .unwrap();
                    let target_slot = destination
                        .roster
                        .iter()
                        .enumerate()
                        .find(|&(slot, &staff)| {
                            staff == -1 && roster_slots.insert((destination.id, slot))
                        })
                        .ok_or_else(|| invalid("O elenco vinculado de destino está sem vagas."))?
                        .0;
                    let position = |club: &Club, slot| {
                        club.offset + CLUB_ROSTER_OFFSET as u64 + 4 * slot as u64
                    };
                    let owner = player.staff_id as u32;
                    edits.extend([
                        Patch::number(
                            player.staff_offset + STAFF_CLUB_OFFSET as u64,
                            origin.id as u32,
                            destination.id as u32,
                        ),
                        Patch::number(position(origin, source_slot), owner, u32::MAX),
                        Patch::number(position(destination, target_slot), u32::MAX, owner),
                    ]);
                    removals.entry(selection).or_default().push(player.staff_id);
                }
                continue;
            }
            let Some(team) = state
                .club_team
                .filter(|&team| team != player.squad_flags & CLUB_SQUAD_MASK)
            else {
                continue;
            };
            if self.new_loan_edits.contains_key(&id) {
                return Err(invalid(
                    "Desfaça o empréstimo ou o remanejamento de equipe antes de exportar.",
                ));
            }
            let offset = self
                .club_team_edit_offset(player)
                .ok_or_else(|| invalid("Escalação indisponível para o remanejamento de equipe."))?;
            removals.entry(offset).or_default().push(player.staff_id);
            // The call-up plan writes both parts of the squad byte.
            if !self.call_up_edits.contains_key(&id) {
                edits.push(Patch::bytes(
                    player.staff_offset + STAFF_SQUAD_OFFSET as u64,
                    [player.squad_flags],
                    [(player.squad_flags & !CLUB_SQUAD_MASK) | team],
                ));
            }
        }
        for (offset, staff) in removals {
            clear_from_selection(&mut self.source, offset, &staff, edits)?;
        }
        Ok(())
    }

    pub fn can_add_injury(&self, player: &Player) -> bool {
        player.editable
            && self.current_date.is_some()
            && !self.vacant_injuries.is_empty()
            && player.fitness.is_some_and(|record| record.can_add_injury)
    }

    pub fn suspension_authorities(&self, player: &Player) -> Vec<u8> {
        self.discipline_creation
            .as_ref()
            .filter(|(layout, _)| {
                player.editable
                    && self.current_date.is_some()
                    && layout.bans.size / (BAN_SIZE as u64) < i16::MAX as u64
            })
            .map_or_else(Vec::new, |(layout, _)| layout.authorities(player.staff_id))
    }

    pub fn pending_new_suspension(&self, player: &Player) -> Option<NewSuspension> {
        self.new_suspensions.get(&player.id).copied()
    }

    pub fn suspensions<'a>(&'a self, player: &'a Player) -> impl Iterator<Item = Suspension> + 'a {
        let staged = self.suspension_edits.get(&player.id);
        player.suspensions.iter().map(move |record| {
            let value = staged
                .and_then(|edits| edits.get(&record.id))
                .copied()
                .unwrap_or(record.total);
            record.view(value)
        })
    }

    fn prepare_suspensions(player: &Player, changes: &[(u16, u16)]) -> Result<BTreeMap<u16, u16>> {
        let mut edits = BTreeMap::new();
        for &(id, value) in changes {
            let record = player
                .suspensions
                .iter()
                .find(|record| record.id == id)
                .ok_or_else(|| invalid("Suspensão indisponível para edição neste jogador."))?;
            record
                .validate(value)
                .map_err(|error| error.at(format!("suspension-{id}")))?;
            if edits.insert(id, value).is_some() {
                return Err(invalid("A mesma suspensão foi informada mais de uma vez."));
            }
        }
        edits.retain(|id, value| {
            player
                .suspensions
                .iter()
                .any(|record| record.id == *id && record.total != *value)
        });
        Ok(edits)
    }

    fn live_contract_bytes(&self, player: &Player) -> Option<[u8; TERMS_SIZE]> {
        if self.release_edits.contains_key(&player.id) {
            return None;
        }
        let record = player.contracts.primary?.terms?;
        Some(
            self.contract_edits
                .get(&player.id)
                .copied()
                .unwrap_or(record.raw),
        )
    }

    pub fn contract_terms(
        &self,
        player: &Player,
    ) -> Option<(ContractTerms, Option<ContractTerms>, bool)> {
        let record = player.contracts.primary?.terms?;
        let pending = self
            .contract_edits
            .get(&player.id)
            .copied()
            .map(ContractRecord::terms);
        let original = ContractRecord::terms(record.raw);
        let dates_editable = if original.trial {
            self.can_edit_trial(player)
        } else {
            record.dates_editable && self.current_date.is_some()
        };
        Some((original, pending, dates_editable))
    }

    pub fn contract_club(&self, player: &Player) -> Option<&str> {
        self.club_lookup
            .get(&player.contracts.primary?.club)
            .map(|&index| self.clubs[index].name.as_str())
    }

    pub fn can_change_contract_duration(&self, player: &Player) -> bool {
        player.editable
            && player.no_loan_link
            && self.current_date.is_some()
            && self.pending_exchange_for(player, None).is_none()
            && player.contracts.primary.is_some_and(|contract| {
                player.club_id == Some(contract.club) && contract.duration_available()
            })
            && self.release_queue.as_ref().is_some_and(|(queue, _)| {
                !queue.contains(player.staff_id) && !queue.has_agreed_deal(player.staff_id)
            })
    }

    fn can_edit_trial(&self, player: &Player) -> bool {
        let (Some(primary), Some(club), Some(today), Some((queue, _))) = (
            player.contracts.primary,
            player.club_id.and_then(|id| self.club(id)),
            self.current_date,
            self.release_queue.as_ref(),
        ) else {
            return false;
        };
        player.editable
            && player.no_loan_link
            && primary.club == club.id
            && club.indexed
            && club
                .roster
                .iter()
                .filter(|&&id| id == player.staff_id)
                .count()
                == 1
            && !queue.contains(player.staff_id)
            && !queue.has_agreed_deal(player.staff_id)
            && primary.terms.is_some_and(|record| {
                let terms = ContractRecord::terms(record.raw);
                terms.trial
                    && terms
                        .ends_on
                        .as_deref()
                        .is_some_and(|end| record.prepare_trial_end(end, Some(today)).is_ok())
            })
    }

    pub fn loan_contract(&self, player: &Player) -> Option<LoanContract> {
        let loan = player.contracts.loan?;
        let period = loan.loan_period?;
        let club = self.club_lookup.get(&loan.club)?;
        let pending = self.loan_edits.get(&player.id);
        let return_scheduled = loan.ending_loan();
        let editable =
            self.current_date.is_some() && player.contracts.primary.is_some() && !return_scheduled;
        Some(LoanContract {
            club: self.clubs[*club].name.clone(),
            starts_on: period.start.iso(),
            ends_on: period.end.iso(),
            pending_end: pending
                .filter(|edit| edit.end != period.end || edit.recall)
                .map(|edit| edit.end.iso()),
            editable,
            early_return_on: self.early_loan_return(player).map(Date::iso),
            return_scheduled,
            pending_return: pending.is_some_and(|edit| edit.recall),
            wage_share: (period.wage_share >= 0).then_some(period.wage_share),
            allow_cup_matches: period.cup_matches != 0,
            allow_parent_matches: period.parent_matches != 0,
            wage_share_editable: editable
                && period.wage_share >= 0
                && player
                    .contracts
                    .primary
                    .and_then(|primary| primary.terms)
                    .is_some(),
            pending_options: pending.map_or_else(LoanOptions::default, |edit| edit.options),
        })
    }

    fn prepare_loan_edit(
        &self,
        player: &Player,
        end: Option<&str>,
        recall: bool,
        options: LoanOptions,
    ) -> Result<Option<Option<LoanEdit>>> {
        if end.is_none() && !recall && options == LoanOptions::default() {
            return Ok(None);
        }
        if recall && end.is_some() {
            return Err(invalid(
                "Escolha entre antecipar o retorno e informar uma data de término.",
            ));
        }
        let period = player
            .contracts
            .loan
            .filter(|loan| !loan.ending_loan())
            .and_then(|loan| loan.loan_period);
        let (period, today) = period
            .zip(
                self.current_date
                    .filter(|_| player.contracts.primary.is_some()),
            )
            .ok_or_else(|| invalid("O empréstimo está indisponível para edição."))?;
        let original = LoanEdit::original(period);
        let mut edit = self.loan_edits.get(&player.id).copied().unwrap_or(original);
        if recall {
            edit.end = self.early_loan_return(player).ok_or_else(|| {
                invalid("O retorno antecipado está indisponível para este jogador.")
            })?;
            edit.recall = true;
        } else if let Some(end) = end {
            let end = Date::parse(end).map_err(|_| {
                invalid("Informe uma data válida para o fim do empréstimo.").at("loan-end")
            })?;
            if end != period.end
                && (end < period.start
                    || !(1..=i32::from(i16::MAX)).contains(&end.days_since(today)))
            {
                return Err(invalid(
                    "O prazo do empréstimo deve ser posterior à data da carreira e respeitar sua data de início.",
                ).at("loan-end"));
            }
            edit.end = end;
            edit.recall = false;
        }
        if let Some(wage) = options.wage_share {
            if period.wage_share < 0 {
                return Err(invalid("O empréstimo está indisponível para edição.").at("loan-wage"));
            }
            edit.options.wage_share = (wage != period.wage_share).then_some(wage);
        }
        if let Some(allowed) = options.allow_cup_matches {
            edit.options.allow_cup_matches =
                (allowed != (period.cup_matches != 0)).then_some(allowed);
        }
        if let Some(allowed) = options.allow_parent_matches {
            edit.options.allow_parent_matches =
                (allowed != (period.parent_matches != 0)).then_some(allowed);
        }
        Ok(Some((edit != original).then_some(edit)))
    }

    fn early_loan_return(&self, player: &Player) -> Option<Date> {
        let loan = player.contracts.loan?;
        let period = loan.loan_period?;
        let parent = player.contracts.primary?;
        let tomorrow = self.current_date?.next_day()?;
        (!loan.ending_loan()
            && tomorrow >= period.start
            && tomorrow <= period.end
            && parent.ends_on.is_some_and(|end| end >= tomorrow))
        .then_some(tomorrow)
    }

    pub fn release_status(&self, player: &Player) -> Option<(bool, Option<i32>)> {
        self.pending_exchange_for(player, None)
            .is_none()
            .then(|| self.release_status_in_source(player))
            .flatten()
    }

    fn release_status_in_source(&self, player: &Player) -> Option<(bool, Option<i32>)> {
        let (queue, _) = self.release_queue.as_ref()?;
        if queue.contains(player.staff_id) {
            return Some((true, None));
        }
        let primary = player.contracts.primary?;
        let today = self.current_date?;
        (player.editable
            && player.no_loan_link
            && !queue.has_agreed_deal(player.staff_id)
            && player.club_id == Some(primary.club)
            && primary.unflagged_fixed_term()
            && primary.terms.is_some_and(|record| record.dates_editable)
            && primary.ends_on.is_some_and(|end| end > today))
        .then(|| (false, self.release_edits.get(&player.id).copied()))
    }

    pub fn future_transfer(&self, player: &Player) -> Option<FutureTransfer<'_>> {
        let (queue, _) = self.release_queue.as_ref()?;
        let deal = queue.future_deal(player.staff_id)?;
        let club = self.club(deal.destination)?;
        let terms = self
            .accepted_offers
            .as_ref()
            .and_then(|offers| offers.agreed_terms(player.staff_id, club.id, deal.slot));
        Some(FutureTransfer {
            kind: Self::scheduled_transfer_kind(player, deal),
            club_id: deal.destination,
            club: &club.name,
            date: deal.date.iso(),
            fee: deal.fee,
            conditions: deal.conditions,
            exchanges: deal
                .exchange_owners
                .iter()
                .filter_map(|&staff| {
                    let participant = self.players.iter().find(|p| p.staff_id == staff)?;
                    let terms = self.accepted_offers.as_ref().and_then(|offers| {
                        offers.agreed_terms(staff, player.contracts.primary?.club, deal.slot)
                    });
                    Some(TransferParticipant {
                        player_id: participant.id,
                        name: &participant.name,
                        wage: terms.and_then(|terms| terms.wage),
                        contract_end: terms.and_then(|terms| terms.fixed_end).map(Date::iso),
                    })
                })
                .collect(),
            wage: terms.and_then(|terms| terms.wage),
            contract_end: terms
                .and_then(|terms| terms.fixed_end)
                .filter(|&end| end > deal.date)
                .map(Date::iso),
        })
    }

    pub fn pending_transfer(&self, player: &Player) -> Option<FutureTransfer<'_>> {
        self.planned_transfer_details(self.transfer_edits.get(&player.id)?)
    }

    fn planned_transfer_details(&self, deal: &PlannedTransfer) -> Option<FutureTransfer<'_>> {
        let club = self.club(deal.destination)?;
        Some(FutureTransfer {
            kind: deal.kind,
            club_id: deal.destination,
            club: &club.name,
            date: deal.date.iso(),
            fee: deal.fee,
            conditions: deal.conditions,
            exchanges: deal
                .exchange
                .and_then(|exchange| {
                    let participant = self.players.iter().find(|p| p.staff_id == exchange.owner)?;
                    Some(TransferParticipant {
                        player_id: participant.id,
                        name: &participant.name,
                        wage: Some(exchange.wage),
                        contract_end: Some(exchange.contract_end.iso()),
                    })
                })
                .into_iter()
                .collect(),
            wage: Some(deal.wage),
            contract_end: Some(deal.contract_end.iso()),
        })
    }

    fn scheduled_transfer_links(&self, player: &Player) -> Option<ScheduledTransferLinks<'_>> {
        if !player.editable {
            return None;
        }
        let (queue, _) = self.release_queue.as_ref()?;
        let deal = queue.editable_future(player.staff_id)?;
        let offers = self.accepted_offers.as_ref()?;
        let terms_for = |staff, club| {
            offers
                .unique_agreed_terms(staff, club, deal.slot)
                .filter(|terms| terms.reference == deal.contract_reference)
        };
        let terms = terms_for(player.staff_id, deal.destination)?;
        let exchange = match deal.exchange_owners.as_slice() {
            [] => None,
            [staff] => {
                let seller = player.contracts.primary?.club;
                let participant = self.players.iter().find(|p| {
                    p.staff_id == *staff
                        && p.editable
                        && p.contracts
                            .primary
                            .is_some_and(|contract| contract.club == deal.destination)
                })?;
                Some((participant, terms_for(*staff, seller)?))
            }
            _ => return None,
        };
        Some(ScheduledTransferLinks {
            deal,
            terms,
            exchange,
        })
    }

    fn scheduled_transfer_kind(player: &Player, deal: &FutureDeal) -> TransferKind {
        if deal.free && deal.fee == 0 && deal.exchange_owners.is_empty() {
            if player.without_club && player.contracts.primary.is_none() {
                return TransferKind::FreeAgent;
            }
            if let Some(contract) = player.contracts.primary
                && contract.club != deal.destination
                && contract.unflagged_fixed_term()
                && contract
                    .ends_on
                    .is_some_and(|end| deal.date == end || end.next_day() == Some(deal.date))
            {
                return TransferKind::PreContract;
            }
        }
        TransferKind::Transfer
    }

    fn validate_pre_contract_expiry(
        &self,
        player: &Player,
        terms: [u8; TERMS_SIZE],
        change: Option<&ExistingTransferChange>,
    ) -> Result<()> {
        if !change.is_some_and(|change| change.update.is_none())
            && self
                .release_queue
                .as_ref()
                .and_then(|(queue, _)| queue.future_deal(player.staff_id))
                .is_some_and(|deal| {
                    Self::scheduled_transfer_kind(player, deal) == TransferKind::PreContract
                })
            && Date::decode(terms[33..41].try_into().unwrap())
                != player
                    .contracts
                    .primary
                    .and_then(|contract| contract.ends_on)
        {
            return Err(invalid(
                "Cancele o pré-contrato antes de alterar o vencimento do vínculo atual.",
            )
            .at("contract-ends_on"));
        }
        Ok(())
    }

    pub fn can_cancel_scheduled_transfer(&self, player: &Player) -> bool {
        self.scheduled_transfer_links(player).is_some()
    }

    pub fn can_edit_scheduled_transfer(&self, player: &Player) -> bool {
        self.current_date.is_some()
            && self
                .scheduled_transfer_links(player)
                .is_some_and(|links| links.editable())
    }

    pub fn pending_scheduled_transfer(
        &self,
        player: &Player,
    ) -> Option<Option<FutureTransfer<'_>>> {
        let change = self.scheduled_transfer_edits.get(&player.id)?;
        Some(
            change
                .update
                .as_ref()
                .and_then(|deal| self.planned_transfer_details(deal)),
        )
    }

    fn prepare_scheduled_transfer(
        &self,
        player: &Player,
        request: ScheduledTransferRequest<'_>,
    ) -> Result<Option<ExistingTransferChange>> {
        if matches!(request, ScheduledTransferRequest::Keep) {
            return Ok(None);
        }
        let links = self.scheduled_transfer_links(player).ok_or_else(|| {
            invalid("Os vínculos deste acordo não permitem alterações.").at("transfer-fields")
        })?;
        let original = links.deal;
        let terms = links.terms;
        let kind = Self::scheduled_transfer_kind(player, original);
        let update = match request {
            ScheduledTransferRequest::Keep => unreachable!(),
            ScheduledTransferRequest::Cancel => None,
            ScheduledTransferRequest::Update(input) => {
                if !links.editable() || self.current_date.is_none() {
                    return Err(invalid(
                        "Os termos deste acordo estão disponíveis apenas para consulta.",
                    )
                    .at("transfer-fields"));
                }
                let today = self.current_date.unwrap();
                let date = Date::parse(input.date).map_err(|_| {
                    invalid("Informe uma data válida para a transferência.").at("transfer-date")
                })?;
                if kind != TransferKind::Transfer
                    && (date != original.date || input.fee != original.fee)
                {
                    return Err(invalid(
                        "A data e a taxa deste acordo são definidas pelo tipo de contratação.",
                    )
                    .at("transfer-date"));
                }
                let end = Date::parse(input.contract_end).map_err(|_| {
                    invalid("Informe uma data válida para o término do novo contrato.")
                        .at("transfer-end")
                })?;
                let (exchange, exchange_changed) = if let Some((participant, accepted)) =
                    links.exchange
                {
                    if input.club_id != original.destination {
                        return Err(invalid(
                            "O clube comprador está vinculado ao jogador da troca.",
                        )
                        .at("transfer-fields"));
                    }
                    if date != original.date
                        && [player, participant]
                            .into_iter()
                            .any(|p| !self.contract_covers_transfer(p, date))
                    {
                        return Err(invalid("Os dois jogadores precisam ter vínculo com os clubes atuais na nova data.").at("transfer-date"));
                    }
                    let original_wage = accepted.wage.unwrap();
                    let original_end = accepted.fixed_end.unwrap();
                    let (wage, end) = match input.exchange {
                        Some(input) if input.player_id == participant.id => (
                            input.wage,
                            Date::parse(input.contract_end).map_err(|_| {
                                invalid("Informe o término do contrato do jogador da troca.")
                                    .at("transfer-exchange-end")
                            })?,
                        ),
                        None => (original_wage, original_end),
                        _ => {
                            return Err(invalid("O jogador está vinculado à troca já acertada.")
                                .at("transfer-fields"));
                        }
                    };
                    Self::validate_exchange_terms(wage, end, date, Some(original_wage))?;
                    (
                        Some(PlannedTransferContract {
                            owner: participant.staff_id,
                            destination: player.contracts.primary.unwrap().club,
                            wage,
                            contract_end: end,
                        }),
                        (wage, end) != (original_wage, original_end),
                    )
                } else {
                    if input.exchange.is_some() {
                        return Err(invalid(
                            "Inclua o jogador da troca ao agendar a transferência.",
                        )
                        .at("transfer-fields"));
                    }
                    (None, false)
                };
                let mut conditions = input.conditions.unwrap_or(original.conditions);
                if conditions != original.conditions || input.fee != original.fee {
                    conditions = conditions.validate(input.fee, Some(original.conditions))?;
                }
                if input.club_id == original.destination
                    && input.fee == original.fee
                    && conditions == original.conditions
                    && date == original.date
                    && Some(input.wage) == terms.wage
                    && Some(end) == terms.fixed_end
                    && !exchange_changed
                {
                    return Ok(None);
                }
                if input.club_id != original.destination
                    && (player.club_id == Some(input.club_id)
                        || !self.club(input.club_id).is_some_and(|club| club.indexed))
                {
                    return Err(
                        invalid("Escolha um clube de destino diferente do clube atual.")
                            .at("transfer-club"),
                    );
                }
                if input.fee < 0 && input.fee != original.fee {
                    return Err(invalid(
                        "Informe um valor de transferência igual ou superior a zero.",
                    )
                    .at("transfer-fee"));
                }
                if !(0..=MAX_WAGE).contains(&input.wage) && Some(input.wage) != terms.wage {
                    return Err(
                        invalid("O salário informado excede o limite do jogo.").at("transfer-wage")
                    );
                }
                if date != original.date
                    && !(1..=i32::from(i16::MAX)).contains(&date.days_since(today))
                {
                    return Err(invalid(
                        "Escolha uma data de transferência posterior à data da carreira.",
                    )
                    .at("transfer-date"));
                }
                if !(1..=i32::from(i16::MAX)).contains(&end.days_since(date)) {
                    return Err(invalid("O novo contrato deve terminar depois da transferência e dentro de 32.767 dias.").at("transfer-end"));
                }
                Some(PlannedTransfer {
                    kind,
                    owner: player.staff_id,
                    destination: input.club_id,
                    booked_on: today,
                    date,
                    fee: input.fee,
                    conditions,
                    exchange,
                    wage: input.wage,
                    contract_end: end,
                })
            }
        };
        let contract_link =
            |person: &Player, destination, terms: AgreedTerms| ExistingContractLink {
                owner: person.staff_id,
                destination,
                position: terms.position,
                reference: terms.reference,
                active_link: person
                    .contracts
                    .primary
                    .filter(|contract| contract.scheduled_slot == Some(original.slot))
                    .map(|contract| contract.offset + SCHEDULED_SLOT_OFFSET),
            };
        Ok(Some(ExistingTransferChange {
            main: contract_link(player, original.destination, terms),
            exchange: links.exchange.map(|(participant, terms)| {
                contract_link(participant, player.contracts.primary.unwrap().club, terms)
            }),
            slot: original.slot,
            original_date: original.date,
            update,
        }))
    }

    fn transfer_available(&self, player: &Player) -> bool {
        matches!(self.release_status_in_source(player), Some((false, _)))
            && player
                .club_id
                .and_then(|id| self.club(id))
                .is_some_and(|club| club.indexed)
            && self.no_transfer_commitment(player)
    }

    fn no_transfer_commitment(&self, player: &Player) -> bool {
        self.release_queue.as_ref().is_some_and(|(queue, _)| {
            !queue.contains(player.staff_id)
                && !queue.has_agreed_deal(player.staff_id)
                && !queue.has_existing_offer(player.staff_id)
        }) && self
            .accepted_offers
            .as_ref()
            .is_some_and(|offers| !offers.contains(player.staff_id))
    }

    pub fn can_schedule_transfer(&self, player: &Player) -> bool {
        self.transfer_available(player) && self.pending_exchange_for(player, None).is_none()
    }

    pub fn free_signing_date(&self, player: &Player) -> Option<String> {
        self.free_agent_arrival(player).map(Date::iso)
    }

    pub fn pre_contract_date(&self, player: &Player) -> Option<String> {
        if !self.can_schedule_transfer(player) {
            return None;
        }
        self.pre_contract_arrival(player, self.contract_edits.get(&player.id).copied())
            .map(Date::iso)
    }

    fn free_agent_arrival(&self, player: &Player) -> Option<Date> {
        if !player.editable
            || !player.without_club
            || !player.no_loan_link
            || player.contracts.primary.is_some()
            || player.contracts.current.is_some()
            || !self.no_transfer_commitment(player)
        {
            return None;
        }
        self.current_date?.next_day()
    }

    fn pre_contract_arrival(
        &self,
        player: &Player,
        staged: Option<[u8; TERMS_SIZE]>,
    ) -> Option<Date> {
        let primary = player.contracts.primary?;
        let end = match staged {
            Some(bytes) if !ContractRecord::terms(bytes).rolling => {
                Date::decode(bytes[33..41].try_into().unwrap())?
            }
            Some(_) => return None,
            None => primary.ends_on?,
        };
        let today = self.current_date?;
        let date = end.next_day()?;
        (end > today && date.days_since(today) <= i32::from(i16::MAX)).then_some(date)
    }

    fn pending_exchange_for(
        &self,
        player: &Player,
        excluding: Option<i32>,
    ) -> Option<&PlannedTransfer> {
        self.transfer_edits.iter().find_map(|(&target, deal)| {
            (Some(target) != excluding
                && deal
                    .exchange
                    .is_some_and(|exchange| exchange.owner == player.staff_id))
            .then_some(deal)
        })
    }

    fn can_exchange_player(&self, player: &Player, target_id: i32, buyer_id: i32) -> bool {
        player.id != target_id
            && player.club_id == Some(buyer_id)
            && self.club(buyer_id).is_some_and(|club| {
                club.roster
                    .iter()
                    .filter(|&&staff| staff == player.staff_id)
                    .count()
                    == 1
            })
            && self.transfer_available(player)
            && self.pending_exchange_for(player, Some(target_id)).is_none()
            && self.pending_linked_destination(player).is_none()
            && !self.transfer_edits.contains_key(&player.id)
            && !self.new_loan_edits.contains_key(&player.id)
            && !self.release_edits.contains_key(&player.id)
    }

    fn contract_covers_transfer(&self, player: &Player, date: Date) -> bool {
        player
            .contracts
            .primary
            .and_then(|contract| contract.ends_on)
            .is_some_and(|end| end > date)
            && self.contract_edits.get(&player.id).is_none_or(|&bytes| {
                !ContractRecord::terms(bytes).rolling
                    && Date::decode(bytes[33..41].try_into().unwrap()).is_some_and(|end| end > date)
            })
    }

    fn validate_exchange_terms(
        wage: i32,
        end: Date,
        date: Date,
        before: Option<i32>,
    ) -> Result<()> {
        if !(0..=MAX_WAGE).contains(&wage) && before != Some(wage) {
            return Err(
                invalid("Informe um salário semanal válido para o jogador da troca.")
                    .at("transfer-exchange-wage"),
            );
        }
        if !(1..=i32::from(i16::MAX)).contains(&end.days_since(date)) {
            return Err(invalid("O novo contrato do jogador da troca deve terminar depois da transferência e dentro de 32.767 dias.").at("transfer-exchange-end"));
        }
        Ok(())
    }

    fn prepare_exchange(
        &self,
        target: &Player,
        buyer_id: i32,
        date: Date,
        input: TransferExchangeRequest<'_>,
    ) -> Result<PlannedTransferContract> {
        let candidate = self
            .player(input.player_id)
            .ok()
            .filter(|player| self.can_exchange_player(player, target.id, buyer_id))
            .ok_or_else(|| {
                invalid("Escolha um jogador disponível do clube comprador.")
                    .at("transfer-exchange-player")
            })?;
        if !self.contract_covers_transfer(candidate, date) {
            return Err(invalid(
                "O jogador da troca precisa ter contrato com o comprador na data da transferência.",
            )
            .at("transfer-exchange-player"));
        }
        let end = Date::parse(input.contract_end).map_err(|_| {
            invalid("Informe o término do novo contrato do jogador da troca.")
                .at("transfer-exchange-end")
        })?;
        Self::validate_exchange_terms(input.wage, end, date, None)?;
        Ok(PlannedTransferContract {
            owner: candidate.staff_id,
            destination: target.club_id.unwrap(),
            wage: input.wage,
            contract_end: end,
        })
    }

    pub fn can_create_loan(&self, player: &Player) -> bool {
        self.can_schedule_transfer(player)
            && self.general_links.is_some()
            && player
                .club_id
                .and_then(|id| self.club(id))
                .is_some_and(|club| {
                    club.nation >= 0
                        && club
                            .roster
                            .iter()
                            .filter(|&&id| id == player.staff_id)
                            .count()
                            == 1
                })
            && self
                .loan_history(player, self.history_edits.get(&player.id))
                .is_ok()
    }

    fn loan_history(
        &self,
        player: &Player,
        edits: Option<&BTreeMap<u32, CareerStats>>,
    ) -> Result<LoanHistory> {
        let unavailable =
            || invalid("O histórico do clube de origem está indisponível para o empréstimo.");
        let origin = player
            .club_id
            .and_then(|id| self.club(id))
            .ok_or_else(unavailable)?;
        let active = self.active_stats.as_ref().ok_or_else(unavailable)?;
        let needs_archive = active.has_linked_records(player.id)
            || edits.is_some_and(|rows| rows.range(ACTIVE_FIRST..).next().is_some());
        let year = self
            .countries
            .iter()
            .find(|country| country.id == origin.nation)
            .and_then(|country| country.archive_year)
            .filter(|year| (1800..=9999).contains(year));
        if needs_archive
            && (year.is_none()
                || !self
                    .history
                    .as_ref()
                    .is_some_and(|history| history.can_append(player.id)))
        {
            return Err(unavailable());
        }
        Ok(LoanHistory {
            player: player.id,
            origin: origin.id,
            year,
        })
    }

    pub fn pending_new_loan(&self, player: &Player) -> Option<PendingLoan<'_>> {
        let loan = self.new_loan_edits.get(&player.id)?;
        let club = self.club(loan.destination)?;
        Some(PendingLoan {
            club: &club.name,
            club_id: club.id,
            end: loan.end.iso(),
            wage_share: loan.wage_share,
            allow_cup_matches: loan.allow_cup_matches,
            allow_parent_matches: loan.allow_parent_matches,
        })
    }

    fn validate_loan_nationality(
        &self,
        player: &Player,
        destination: &Club,
        nationalities: [i32; 2],
    ) -> Result<()> {
        let country = self
            .countries
            .iter()
            .find(|country| country.id == destination.nation);
        if nationalities.contains(&destination.nation)
            || country.is_some_and(|country| country.admits_foreign_loans)
        {
            return Ok(());
        }
        if country.is_some_and(|country| country.english_work_permits) {
            let exempt = self.countries.iter().any(|country| {
                (country.eu_nationality && nationalities.contains(&country.id))
                    || (country.swiss_nationality && nationalities[0] == country.id)
            });
            let has_work_permit = player
                .club_id
                .and_then(|id| self.club(id))
                .is_some_and(|origin| origin.nation == destination.nation)
                && self.release_queue.as_ref().is_some_and(|(queue, _)| {
                    queue.has_work_permit(player.staff_id, destination.nation)
                });
            if exempt || has_work_permit {
                return Ok(());
            }
            return Err(invalid(
                "O empréstimo direto para a Inglaterra exige isenção ou licença inglesa válida e contrato em outro clube inglês.",
            )
            .at("new-loan-club"));
        }
        Err(invalid("As regras de admissão para este empréstimo estão indisponíveis. Escolha um clube de um país de nacionalidade do jogador ou da Argentina com a liga ativa.")
            .at("new-loan-club"))
    }

    fn english_loan_club(&self, club: &Club) -> bool {
        self.countries
            .iter()
            .any(|country| country.id == club.nation && country.english_loan_rules)
    }

    fn validate_english_loan_admission(&self, origin: &Club, destination: &Club) -> Result<()> {
        let Some(rules) = self
            .english_loan_rules
            .filter(|_| self.english_loan_club(destination))
        else {
            return Ok(());
        };
        let destination_division = self.effective_club_division(destination);
        if rules.restricted_division == Some(destination_division)
            && self.effective_club_division(origin) == destination_division
        {
            return Err(invalid(
                "Esta versão do jogo veta empréstimos entre clubes da primeira divisão inglesa.",
            )
            .at("new-loan-club"));
        }
        if self
            .current_date
            .is_some_and(|date| !date.english_loan_window_open())
        {
            return Err(invalid(
                "A janela de empréstimos na Inglaterra está fechada na data da carreira.",
            )
            .at("new-loan-club"));
        }
        Ok(())
    }

    fn english_loan_count_change(&self, club: &Club, added: usize) -> Result<(u64, u8, u8)> {
        let (queue, _) = self.release_queue.as_ref().unwrap();
        let change = queue.loan_count_change(club.id, added)?;
        if let Some(rules) = self.english_loan_rules {
            if change.2 > rules.seasonal {
                return Err(invalid(
                    "O clube de destino atingiu a cota de empréstimos da temporada.",
                )
                .at("new-loan-club"));
            }
            if club.inbound_loans + added > rules.simultaneous {
                return Err(invalid(
                    "O clube de destino atingiu a cota de empréstimos simultâneos.",
                )
                .at("new-loan-club"));
            }
        }
        Ok(change)
    }

    fn prepare_new_loan(
        &self,
        player: &Player,
        input: NewLoanRequest<'_>,
        staged_contract: Option<[u8; TERMS_SIZE]>,
        nationalities: [i32; 2],
    ) -> Result<PlannedLoan> {
        if !self.can_create_loan(player) {
            return Err(invalid("O empréstimo está indisponível para este jogador."));
        }
        let origin = self.club(player.club_id.unwrap()).unwrap();
        let destination = self
            .club(input.club_id)
            .filter(|club| club.indexed && club.id != origin.id && club.nation >= 0)
            .ok_or_else(|| {
                invalid("Escolha outro clube de destino com país reconhecido.").at("new-loan-club")
            })?;
        self.validate_loan_nationality(player, destination, nationalities)?;
        self.validate_english_loan_admission(origin, destination)?;
        let reserved = self
            .new_loan_edits
            .iter()
            .filter(|&(id, loan)| *id != player.id && loan.destination == destination.id)
            .count();
        if self.english_loan_club(destination) {
            self.english_loan_count_change(destination, reserved + 1)?;
        }
        if destination.roster.contains(&player.staff_id)
            || destination.roster.iter().filter(|&&id| id == -1).count()
                <= reserved + self.linked_roster_reservations(destination.id, player.id)
        {
            return Err(
                invalid("O elenco de destino está sem vagas para o empréstimo.")
                    .at("new-loan-club"),
            );
        }
        let primary = player.contracts.primary.unwrap();
        let terms = staged_contract
            .or(primary.terms.map(|record| record.raw))
            .unwrap();
        if !(0..=i32_at(&terms, 0)).contains(&input.wage_share) {
            return Err(invalid(
                "A contribuição semanal deve ficar entre zero e o salário do contrato principal.",
            )
            .at("new-loan-wage"));
        }
        let end = Date::parse(input.end).map_err(|_| {
            invalid("Informe uma data válida para o término do empréstimo.").at("new-loan-end")
        })?;
        let today = self.current_date.unwrap();
        if !(1..=i32::from(i16::MAX)).contains(&end.days_since(today))
            || Date::decode(terms[33..41].try_into().unwrap()).is_none_or(|expiry| end > expiry)
        {
            return Err(invalid(
                "O empréstimo deve terminar depois da data da carreira e até o fim do contrato principal.",
            ).at("new-loan-end"));
        }
        Ok(PlannedLoan {
            destination: destination.id,
            end,
            wage_share: input.wage_share,
            allow_cup_matches: input.allow_cup_matches,
            allow_parent_matches: input.allow_parent_matches,
        })
    }

    fn prepare_transfer(
        &self,
        player: &Player,
        input: TransferRequest<'_>,
        staged_contract: Option<[u8; TERMS_SIZE]>,
    ) -> Result<PlannedTransfer> {
        let kind = input.kind;
        if kind != TransferKind::FreeAgent && !self.can_schedule_transfer(player) {
            return Err(invalid(
                "A transferência está indisponível para este jogador.",
            ));
        }
        let arrival = match kind {
            TransferKind::Transfer => None,
            TransferKind::FreeAgent => Some(self.free_agent_arrival(player).ok_or_else(|| {
                invalid("A contratação de jogador livre está indisponível nesta ficha.")
            })?),
            TransferKind::PreContract => Some(
                self.pre_contract_arrival(player, staged_contract)
                    .ok_or_else(|| {
                        invalid("O pré-contrato exige um contrato atual com vencimento definido.")
                            .at("transfer-kind")
                    })?,
            ),
        };
        if arrival.is_some()
            && (input.fee != 0
                || input.exchange.is_some()
                || input
                    .conditions
                    .is_some_and(|terms| terms != TransferConditions::default()))
        {
            return Err(invalid(
                "Informe apenas o clube, o salário e o vencimento para este tipo de contratação.",
            ));
        }
        let offers = self.accepted_offers.as_ref().unwrap();
        let others = self
            .transfer_edits
            .iter()
            .filter(|&(&id, _)| id != player.id)
            .map(|(_, deal)| deal.contract_count())
            .sum::<usize>()
            + usize::from(input.exchange.is_some());
        if !offers.has_room(others) {
            return Err(invalid(
                "O catálogo de ofertas contratuais atingiu o limite do jogo.",
            ));
        }
        if player.club_id == Some(input.club_id)
            || !self.club(input.club_id).is_some_and(|club| club.indexed)
        {
            return Err(
                invalid("Escolha um clube de destino diferente do clube atual.")
                    .at("transfer-club"),
            );
        }
        if input.fee < 0 {
            return Err(
                invalid("Informe um valor de transferência igual ou superior a zero.")
                    .at("transfer-fee"),
            );
        }
        if !(0..=MAX_WAGE).contains(&input.wage) {
            return Err(invalid(format!(
                "Informe um salário semanal entre £0 e £{MAX_WAGE}."
            ))
            .at("transfer-wage"));
        }
        let today = self.current_date.unwrap();
        let date = match arrival {
            Some(date) => date,
            None => Date::parse(input.date).map_err(|_| {
                invalid("Informe uma data válida para a transferência.").at("transfer-date")
            })?,
        };
        let contract_end = Date::parse(input.contract_end).map_err(|_| {
            invalid("Informe uma data válida para o término do novo contrato.").at("transfer-end")
        })?;
        let current_end = staged_contract
            .and_then(|bytes| Date::decode(bytes[33..41].try_into().unwrap()))
            .or_else(|| {
                player
                    .contracts
                    .primary
                    .and_then(|contract| contract.ends_on)
            });
        if kind == TransferKind::Transfer
            && (!(1..=i32::from(i16::MAX)).contains(&date.days_since(today))
                || current_end.is_none_or(|end| date >= end))
        {
            return Err(invalid(
                "A transferência deve ocorrer depois da data da carreira e antes do fim do contrato atual.",
            ).at("transfer-date"));
        }
        // The game processes an agreed transfer on its saved date even when the
        // destination's window is closed. New loans follow the admission rules.
        if !(1..=i32::from(i16::MAX)).contains(&contract_end.days_since(date)) {
            return Err(invalid(
                "O novo contrato deve terminar depois da transferência e dentro de 32.767 dias.",
            )
            .at("transfer-end"));
        }
        let exchange = input
            .exchange
            .map(|exchange| self.prepare_exchange(player, input.club_id, date, exchange))
            .transpose()?;
        Ok(PlannedTransfer {
            kind,
            owner: player.staff_id,
            destination: input.club_id,
            booked_on: today,
            date,
            fee: input.fee,
            conditions: input
                .conditions
                .unwrap_or_default()
                .validate(input.fee, None)?,
            exchange,
            wage: input.wage,
            contract_end,
        })
    }

    pub fn stage_player_profile(&mut self, id: i32, input: ProfileEdit<'_>) -> Result<()> {
        self.stage_profile_with_schedule(id, input, None)
    }

    pub fn stage_player_profile_with_transfer(
        &mut self,
        id: i32,
        input: ProfileEdit<'_>,
        scheduled: ScheduledTransferRequest<'_>,
    ) -> Result<()> {
        self.stage_profile_with_schedule(id, input, Some(scheduled))
    }

    fn stage_profile_with_schedule(
        &mut self,
        id: i32,
        mut input: ProfileEdit<'_>,
        scheduled: Option<ScheduledTransferRequest<'_>>,
    ) -> Result<()> {
        let player = self.player(id)?;
        let scheduled = scheduled
            .map(|request| self.prepare_scheduled_transfer(player, request))
            .transpose()?;
        let original_international = player.international;
        let current_international = self
            .international_edits
            .get(&id)
            .copied()
            .unwrap_or(original_international);
        let international = input.international.map(|mut record| {
            record.primary_only = record.primary_only.or(current_international.primary_only);
            record
        });
        if let Some(record) = international {
            self.validate_caps_payment(player, record.caps)?;
        }
        if let Some(record) = international
            && (record.caps, record.goals)
                != (original_international.caps, original_international.goals)
            && record.caps == 0
            && record.goals != 0
        {
            return Err(invalid(
                "Informe pelo menos uma partida pela seleção para registrar gols.",
            )
            .at("international-goals"));
        }
        if international.is_some_and(|record| record.primary_only.is_some())
            && original_international.primary_only.is_none()
        {
            return Err(invalid(
                "A restrição à nacionalidade primária está indisponível neste save.",
            )
            .at("international-primary-only"));
        }
        if let (Some(&target), Some(teams)) = (self.call_up_edits.get(&id), &self.national_teams)
            && target != -1
        {
            let identity = self.prepare_identity(
                IdentityEdit {
                    birth: player.birth,
                    nations: player.nations,
                },
                input.birth_date,
                input.nationalities,
            )?;
            let record = international.unwrap_or(current_international);
            let age = i16::from_le_bytes([identity.birth[8], identity.birth[9]]);
            if !teams
                .candidates(identity.nations, record.caps, record.primary_only, age)
                .any(|(team, _)| team == target)
            {
                let field = if record.primary_only != current_international.primary_only {
                    "international-primary-only"
                } else if record.caps != current_international.caps {
                    "international-caps"
                } else if identity.birth
                    != self
                        .identity_edits
                        .get(&id)
                        .map_or(player.birth, |edit| edit.birth)
                {
                    "birth-date"
                } else {
                    "profile-national"
                };
                return Err(invalid("Desfaça a convocação pendente antes de alterar a elegibilidade para essa seleção.").at(field));
            }
        }
        if [
            input.release_compensation.is_some(),
            input.transfer.is_some(),
            input.new_loan.is_some(),
        ]
        .into_iter()
        .filter(|&chosen| chosen)
        .count()
            > 1
        {
            return Err(invalid("Escolha uma movimentação por jogador.").at("profile-contract"));
        }
        if let Some(compensation) = input.release_compensation {
            if self.pending_exchange_for(player, None).is_some() {
                return Err(invalid("Este jogador faz parte de uma troca preparada.")
                    .at("release-compensation"));
            }
            if compensation < 0 {
                return Err(
                    invalid("Informe uma indenização em libras igual ou superior a zero.")
                        .at("release-compensation"),
                );
            }
            if !matches!(self.release_status(player), Some((false, _))) {
                return Err(invalid("A dispensa está indisponível para este jogador."));
            }
            let (queue, _) = self.release_queue.as_ref().unwrap();
            let others =
                self.release_edits.len() - usize::from(self.release_edits.contains_key(&id));
            if !queue.has_room(others) {
                return Err(invalid("A fila de dispensas atingiu o limite do jogo."));
            }
        }
        let original_squad = self.squad_state(player);
        if let Some(state) = &mut input.squad_state {
            state.club_team = state.club_team.or_else(|| {
                self.pending_squad_state(player)
                    .and_then(|pending| pending.club_team)
                    .or(original_squad.club_team)
            });
        }
        if input.trial_end.is_some() && (input.contract.is_some() || !self.can_edit_trial(player)) {
            return Err(
                invalid("O período de teste está indisponível para edição.").at("trial-end")
            );
        }
        let mut contract = input
            .contract
            .map(|terms| {
                let record = player
                    .contracts
                    .primary
                    .and_then(|contract| contract.terms)
                    .ok_or_else(|| {
                        invalid("Os termos do contrato estão indisponíveis para edição.")
                    })?;
                if terms.rolling != ContractRecord::terms(record.raw).rolling
                    && (!self.can_change_contract_duration(player)
                        || input.release_compensation.is_some()
                        || input.transfer.is_some()
                        || input.new_loan.is_some())
                {
                    return Err(invalid("Altere a vigência em um contrato sem empréstimo ou movimentação acertada ou pendente.")
                        .at("contract-duration"));
                }
                let bytes = record
                    .prepare(terms, self.current_date)
                    .map_err(|error| error.at("profile-contract"))?;
                Ok::<_, Error>((bytes != record.raw).then_some(bytes))
            })
            .transpose()?;
        if let Some(end) = input.trial_end {
            let record = player
                .contracts
                .primary
                .and_then(|contract| contract.terms)
                .ok_or_else(|| invalid("O contrato de teste está indisponível.").at("trial-end"))?;
            let bytes = record.prepare_trial_end(end, self.current_date)?;
            contract = Some((bytes != record.raw).then_some(bytes));
        }
        if let Some(Some(terms)) = contract {
            let change = scheduled
                .as_ref()
                .map(Option::as_ref)
                .unwrap_or_else(|| self.scheduled_transfer_edits.get(&id));
            self.validate_pre_contract_expiry(player, terms, change)?;
        }
        if let (Some(deal), Some(Some(bytes))) = (self.pending_exchange_for(player, None), contract)
            && Date::decode(bytes[33..41].try_into().unwrap()).is_none_or(|end| end <= deal.date)
        {
            return Err(invalid(
                "O contrato atual deve continuar válido até a transferência preparada.",
            )
            .at("contract-ends_on"));
        }
        let new_loan = input
            .new_loan
            .map(|request| {
                let pending_contract =
                    contract.unwrap_or_else(|| self.contract_edits.get(&id).copied());
                let identity = self.prepare_identity(
                    IdentityEdit {
                        birth: player.birth,
                        nations: player.nations,
                    },
                    input.birth_date,
                    input.nationalities,
                )?;
                self.prepare_new_loan(player, request, pending_contract, identity.nations)
                    .map_err(|error| error.at("new-loan-fields"))
            })
            .transpose()?;
        let transfer = input
            .transfer
            .map(|request| {
                let pending_contract =
                    contract.unwrap_or_else(|| self.contract_edits.get(&id).copied());
                self.prepare_transfer(player, request, pending_contract)
                    .map_err(|error| error.at("transfer-fields"))
            })
            .transpose()?;
        self.validate_deal_payments(
            player,
            international.unwrap_or(current_international).caps,
            transfer.as_ref(),
            scheduled
                .as_ref()
                .map_or_else(|| self.scheduled_transfer_edits.get(&id), Option::as_ref),
        )?;
        let loan = self.prepare_loan_edit(
            player,
            input.loan_end,
            input.loan_recall,
            input.loan_options,
        )?;
        let loan_wage = loan
            .unwrap_or_else(|| self.loan_edits.get(&id).copied())
            .and_then(|edit| edit.options.wage_share);
        if let Some(wage) = loan_wage {
            let primary = contract
                .unwrap_or_else(|| self.contract_edits.get(&id).copied())
                .or_else(|| player.contracts.primary?.terms.map(|terms| terms.raw));
            if primary.is_none_or(|terms| !(0..=i32_at(&terms, 0)).contains(&wage)) {
                return Err(invalid(
                    "A contribuição semanal deve ficar entre zero e o salário do contrato principal.",
                ).at("loan-wage"));
            }
        }
        if let Some(period) = player.contracts.loan.and_then(|loan| loan.loan_period) {
            let original = player.contracts.primary.and_then(|primary| primary.ends_on);
            let primary = contract
                .unwrap_or_else(|| self.contract_edits.get(&id).copied())
                .and_then(|bytes| Date::decode(bytes[33..41].try_into().unwrap()))
                .or(original);
            let end = loan
                .unwrap_or_else(|| self.loan_edits.get(&id).copied())
                .map(|edit| edit.end)
                .unwrap_or(period.end);
            if (end != period.end || primary != original)
                && primary.is_some_and(|primary| end > primary)
            {
                return Err(invalid(
                    "O empréstimo deve terminar até a data de término do contrato principal.",
                )
                .at("loan-end"));
            }
        }
        let suspensions = input
            .suspensions
            .map(|changes| Self::prepare_suspensions(player, changes))
            .transpose()?;
        if let Some(new) = input.new_suspension {
            if !self.suspension_authorities(player).contains(&new.authority) {
                return Err(
                    invalid("Este órgão disciplinar está indisponível para inclusão.")
                        .at("new-suspension-authority"),
                );
            }
            new.row(self.current_date.unwrap())?;
            let existing = self.discipline_creation.as_ref().unwrap().0.bans.size / BAN_SIZE as u64;
            let pending =
                self.new_suspensions.len() - usize::from(self.new_suspensions.contains_key(&id));
            if existing + pending as u64 >= i16::MAX as u64 {
                return Err(invalid("A tabela de suspensões está sem vagas.")
                    .at("new-suspension-authority"));
            }
        }
        if let Some(state) = input.squad_state {
            let alternate = self.alternate_club_team(player, original_squad.club_team);
            state
                .validate(original_squad, alternate)
                .map_err(|error| error.at("profile-squad"))?;
            if state.injury != original_squad.injury {
                let record = player.fitness.and_then(|record| record.injury);
                match (record, state.injury) {
                    (Some(record), Some(recovery)) => {
                        record
                            .days_bytes(recovery)
                            .map_err(|error| error.at("injury-full_days"))?;
                    }
                    (Some(_), None) => {}
                    (None, Some(recovery)) if self.can_add_injury(player) => {
                        recovery.new_record(self.current_date.unwrap())?;
                        let pending = self
                            .squad_edits
                            .iter()
                            .filter(|&(&owner, state)| {
                                owner != id
                                    && state.injury.is_some()
                                    && self.players[self.player_lookup[&owner]]
                                        .fitness
                                        .is_some_and(|record| record.injury.is_none())
                            })
                            .count();
                        if pending >= self.vacant_injuries.len() {
                            return Err(invalid("A tabela de lesões está sem vagas.")
                                .at("injury-full_days"));
                        }
                    }
                    _ => {
                        return Err(
                            invalid("A inclusão de lesão está indisponível nesta ficha.")
                                .at("profile-squad"),
                        );
                    }
                }
            }
        }
        if let Some(state) = input
            .squad_state
            .or_else(|| self.pending_squad_state(player))
        {
            self.validate_club_team_change(
                player,
                original_squad.club_team,
                state.club_team,
                new_loan.is_some(),
                transfer.is_some() || input.release_compensation.is_some(),
            )?;
        }
        let preferences = match input.preferences {
            Some(lists) => Some(
                self.prepare_preferences(self.player(id)?, lists)
                    .map_err(|error| error.at("profile-preferences"))?,
            ),
            None => None,
        };
        self.stage_with_attributes(
            id,
            input.abilities,
            input.names,
            input.birth_date,
            input.nationalities,
            input.attributes,
        )?;
        if let Some(record) = international {
            if record == original_international {
                self.international_edits.remove(&id);
            } else {
                self.international_edits.insert(id, record);
            }
        }
        if let Some(lists) = preferences {
            let original = self
                .preference_base(self.player(id)?)
                .ok_or_else(|| {
                    invalid("Este jogador não tem um registro de preferências disponível.")
                })?
                .0;
            self.set_preference_edit(id, original, lists.unwrap_or(original));
        }
        if let Some(state) = input.squad_state {
            self.set_squad_edit(id, original_squad, state);
        }
        if let Some(edits) = suspensions {
            let previous = self.suspension_edits.get(&id);
            self.quick_squad.detach(id, |field| match field {
                QuickSquadField::Suspension(record) => {
                    previous.and_then(|fields| fields.get(&record)) != edits.get(&record)
                }
                _ => false,
            });
            if edits.is_empty() {
                self.suspension_edits.remove(&id);
            } else {
                self.suspension_edits.insert(id, edits);
            }
        }
        if input.suspensions.is_some() || input.new_suspension.is_some() {
            if let Some(new) = input.new_suspension {
                self.new_suspensions.insert(id, new);
            } else {
                self.new_suspensions.remove(&id);
            }
        }
        if let Some(next) = contract
            && let Some(previous) = self.contract_edits.get(&id)
            && next
                .as_ref()
                .is_none_or(|terms| terms[33..41] != previous[33..41])
        {
            self.quick_squad
                .detach(id, |field| field == QuickSquadField::ContractEnd);
        }
        match contract {
            Some(Some(bytes)) => {
                self.contract_edits.insert(id, bytes);
            }
            Some(None) => {
                self.contract_edits.remove(&id);
            }
            None => {}
        }
        match loan {
            Some(Some(bytes)) => {
                self.loan_edits.insert(id, bytes);
            }
            Some(None) => {
                self.loan_edits.remove(&id);
            }
            None => {}
        }
        if let Some(compensation) = input.release_compensation {
            self.release_edits.insert(id, compensation);
        } else {
            self.release_edits.remove(&id);
        }
        if let Some(deal) = transfer {
            self.transfer_edits.insert(id, deal);
        } else {
            self.transfer_edits.remove(&id);
        }
        if let Some(scheduled) = scheduled {
            if let Some(change) = scheduled {
                self.scheduled_transfer_edits.insert(id, change);
            } else {
                self.scheduled_transfer_edits.remove(&id);
            }
        }
        if let Some(loan) = new_loan {
            self.new_loan_edits.insert(id, loan);
        } else {
            self.new_loan_edits.remove(&id);
        }
        Ok(())
    }

    pub fn changed_players(&self) -> impl Iterator<Item = &Player> {
        self.edits
            .keys()
            .chain(self.name_edits.keys())
            .chain(self.identity_edits.keys())
            .chain(self.concern_edits.keys())
            .chain(self.retirement_edits.keys())
            .chain(self.international_edits.keys())
            .chain(self.call_up_edits.keys())
            .chain(self.attribute_edits.keys())
            .chain(self.preference_edits.keys())
            .chain(self.squad_edits.keys())
            .chain(self.suspension_edits.keys())
            .chain(self.new_suspensions.keys())
            .chain(self.contract_edits.keys())
            .chain(self.loan_edits.keys())
            .chain(self.release_edits.keys())
            .chain(self.transfer_edits.keys())
            .chain(self.scheduled_transfer_edits.keys())
            .chain(self.new_loan_edits.keys())
            .chain(self.history_edits.keys())
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|id| &self.players[self.player_lookup[&id]])
    }

    pub fn stage(&mut self, id: i32, after: Abilities) -> Result<()> {
        let player = self.player(id)?;
        if !player.editable {
            return Err(invalid(
                "Este registro tem mais de um vínculo de jogador no save. A edição está indisponível.",
            ));
        }
        let before = player.abilities;
        for (field, original, new) in [("ca", before.ca, after.ca), ("pa", before.pa, after.pa)] {
            if original != new && !(1..=200).contains(&new) {
                return Err(invalid("Digite um valor de 1 a 200.").at(field));
            }
        }
        let previous = self.pending(player).unwrap_or(before);
        self.quick_squad.detach(id, |field| match field {
            QuickSquadField::Ca => previous.ca != after.ca,
            QuickSquadField::Pa => previous.pa != after.pa,
            _ => false,
        });
        if before == after {
            self.edits.remove(&id);
        } else {
            self.edits.insert(id, after);
        }
        Ok(())
    }

    pub fn changes(&self) -> Vec<Change> {
        self.edits
            .iter()
            .map(|(&id, &after)| Change {
                player_id: id,
                before: self.players[self.player_lookup[&id]].abilities,
                after,
            })
            .collect()
    }

    pub fn discard(&mut self) {
        self.club_profiles.discard();
        self.edits.clear();
        self.name_edits.clear();
        self.identity_edits.clear();
        self.concern_edits.clear();
        self.retirement_edits.clear();
        self.international_edits.clear();
        self.call_up_edits.clear();
        self.attribute_edits.clear();
        self.preference_edits.clear();
        self.preference_batch.clear();
        self.squad_edits.clear();
        self.quick_squad.clear();
        self.suspension_edits.clear();
        self.new_suspensions.clear();
        self.contract_edits.clear();
        self.loan_edits.clear();
        self.release_edits.clear();
        self.transfer_edits.clear();
        self.scheduled_transfer_edits.clear();
        self.new_loan_edits.clear();
        self.history_edits.clear();
    }

    fn write_new_suspensions(
        &mut self,
        output: &mut File,
        length: u64,
        edits: &mut Vec<Patch>,
    ) -> Result<u64> {
        let (layout, entry) = self.discipline_creation.as_ref().unwrap();
        let today = self.current_date.unwrap();
        let bans = layout.bans;
        let mut count = u16::try_from(bans.size / BAN_SIZE as u64)
            .map_err(|_| invalid("A tabela de suspensões excede o limite do save."))?;
        let original_count = count;
        let mut insertions = BTreeMap::<u64, Vec<u8>>::new();
        let mut group_counts = BTreeMap::<u64, (u32, u32)>::new();
        for (&id, &new) in &self.new_suspensions {
            if count == i16::MAX as u16 {
                return Err(invalid("A tabela de suspensões está sem vagas."));
            }
            let owner = self.player(id)?.staff_id;
            let link = layout
                .link(owner, new.authority)
                .ok_or_else(|| invalid("Vínculo disciplinar indisponível para exportação."))?;
            match link {
                SuspensionLink::Existing(offset) => {
                    edits.push(Patch::bytes(offset, [u8::MAX; 2], count.to_le_bytes()));
                }
                SuspensionLink::New { entries, slot } => {
                    let (_, next) = group_counts.entry(entries.offset - 4).or_insert_with(|| {
                        let original = (entries.size / DISCIPLINE_ENTRY_SIZE as u64) as u32;
                        (original, original)
                    });
                    let rows = insertions.entry(entries.offset + entries.size).or_default();
                    if layout.ordinal_is_used(owner, *next) {
                        let mut unused = [0; DISCIPLINE_ENTRY_SIZE];
                        unused[..4].fill(u8::MAX);
                        unused[6..8].fill(u8::MAX);
                        while layout.ordinal_is_used(owner, *next) {
                            rows.extend_from_slice(&unused);
                            *next += 1;
                        }
                    }
                    let mut member = [0; DISCIPLINE_ENTRY_SIZE];
                    member[..4].copy_from_slice(&owner.to_le_bytes());
                    member[6..8].copy_from_slice(&count.to_le_bytes());
                    rows.extend_from_slice(&member);
                    let mut link = [new.authority; 5];
                    link[1..].copy_from_slice(&next.to_le_bytes());
                    edits.push(Patch::bytes(slot, [u8::MAX; 5], link));
                    *next += 1;
                }
            }
            insertions
                .entry(bans.offset + bans.size)
                .or_default()
                .extend_from_slice(&new.row(today)?);
            count += 1;
        }
        for (offset, (before, after)) in group_counts {
            edits.push(Patch::number(offset, before, after));
        }
        edits.push(Patch::bytes(
            bans.offset - 2,
            original_count.to_le_bytes(),
            count.to_le_bytes(),
        ));

        let block = layout.block;
        let size = insertions
            .values()
            .try_fold(block.size, |size, bytes| {
                size.checked_add(bytes.len() as u64)
            })
            .and_then(|size| u32::try_from(size).ok())
            .ok_or_else(|| invalid("O bloco disciplinar excede o limite do save."))?;
        let start = u32::try_from(length)
            .map_err(|_| invalid("O bloco disciplinar ficaria fora do limite do índice."))?;
        self.source.seek(SeekFrom::Start(block.offset))?;
        output.seek(SeekFrom::Start(length))?;
        let mut position = block.offset;
        for (&offset, bytes) in &insertions {
            if io::copy(&mut (&mut self.source).take(offset - position), output)?
                != offset - position
            {
                return Err(invalid("O bloco disciplinar de origem mudou."));
            }
            output.write_all(bytes)?;
            position = offset;
        }
        let remainder = block.offset + block.size - position;
        if io::copy(&mut (&mut self.source).take(remainder), output)? != remainder {
            return Err(invalid("O bloco disciplinar de origem mudou."));
        }
        for edit in edits
            .iter_mut()
            .filter(|edit| (block.offset..block.offset + block.size).contains(&edit.offset))
        {
            let shift: u64 = insertions
                .range(..=edit.offset)
                .map(|(_, bytes)| bytes.len() as u64)
                .sum();
            edit.offset = length + (edit.offset - block.offset) + shift;
        }
        edits.extend([
            Patch::number(*entry, block.offset as u32, start),
            Patch::number(*entry + 4, block.size as u32, size),
        ]);
        Ok(length + u64::from(size))
    }

    fn build_new_loans(
        &self,
        edits: &mut Vec<Patch>,
        roster_slots: &mut HashSet<(i32, usize)>,
    ) -> Result<Vec<[u8; crate::contracts::CONTRACT_SIZE]>> {
        if self.new_loan_edits.is_empty() {
            return Ok(Vec::new());
        }
        let offers = self.accepted_offers.as_ref().unwrap();
        let links = self.general_links.unwrap();
        let today = self.current_date.unwrap();
        let mut rows = Vec::new();
        for (&id, &loan) in &self.new_loan_edits {
            let player = self.player(id)?;
            let destination = self.club(loan.destination).unwrap();
            let nationalities = self
                .identity_edits
                .get(&id)
                .map_or(player.nations, |identity| identity.nations);
            self.validate_loan_nationality(player, destination, nationalities)?;
            self.validate_english_loan_admission(
                self.club(player.club_id.unwrap()).unwrap(),
                destination,
            )?;
            let slot = destination
                .roster
                .iter()
                .enumerate()
                .find(|&(slot, &owner)| owner == -1 && roster_slots.insert((destination.id, slot)))
                .map(|(slot, _)| slot)
                .ok_or_else(|| invalid("O elenco de destino está sem vagas para o empréstimo."))?;
            let index = offers.next_active_index(rows.len())?;
            rows.push(loan_record(player.staff_id, today, loan));
            edits.extend([
                Patch::number(
                    player.staff_offset + STAFF_CLUB_OFFSET as u64,
                    player.club_id.unwrap() as u32,
                    destination.id as u32,
                ),
                Patch::number(
                    links + player.staff_id as u64 * LINK_SIZE as u64 + 4,
                    u32::MAX,
                    index,
                ),
                Patch::number(
                    destination.offset + CLUB_ROSTER_OFFSET as u64 + slot as u64 * 4,
                    u32::MAX,
                    player.staff_id as u32,
                ),
            ]);
            let squad = (player.squad_flags & !CLUB_SQUAD_MASK) | CLUB_FIRST_TEAM;
            // A staged call-up already writes both squad fields in the same byte.
            if squad != player.squad_flags && !self.call_up_edits.contains_key(&id) {
                edits.push(Patch::bytes(
                    player.staff_offset + STAFF_SQUAD_OFFSET as u64,
                    [player.squad_flags],
                    [squad],
                ));
            }
            // The transfer manager marks this registration state as loaned out.
            if player.euro_registration == 2 {
                edits.push(Patch::bytes(
                    player.staff_offset + STAFF_EURO_REGISTRATION_OFFSET as u64,
                    [player.euro_registration],
                    [0x10],
                ));
            }
        }
        Ok(rows)
    }

    pub fn has_pending_changes(&self) -> bool {
        !self.preference_batch.is_empty()
            || self.club_profiles.has_changes()
            || self.changed_players().next().is_some()
    }

    pub fn export(&mut self, destination: &Path) -> Result<()> {
        if !self.has_pending_changes() {
            return Err(invalid("Prepare ao menos uma alteração antes de exportar."));
        }
        self.validate_movement_export()?;
        self.validate_completed_clause_edits()?;
        for (&id, record) in &self.international_edits {
            self.validate_caps_payment(self.player(id)?, record.caps)?;
        }
        for &id in self
            .transfer_edits
            .keys()
            .chain(self.scheduled_transfer_edits.keys())
            .chain(self.international_edits.keys())
        {
            let player = self.player(id)?;
            self.validate_deal_payments(
                player,
                self.international_edits
                    .get(&id)
                    .unwrap_or(&player.international)
                    .caps,
                self.transfer_edits.get(&id),
                self.scheduled_transfer_edits.get(&id),
            )?;
        }
        let filename = destination
            .file_name()
            .ok_or_else(|| invalid("Escolha um nome para a cópia."))?;
        if !destination
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("sav"))
            || filename.to_string_lossy().contains(':')
        {
            return Err(invalid("Escolha um nome de arquivo com a extensão .sav."));
        }
        let directory = destination
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let directory = fs::canonicalize(directory)?;
        let destination = directory.join(filename);
        if destination.symlink_metadata().is_ok() {
            return Err(Error::DestinationExists);
        }
        for (&id, change) in &self.scheduled_transfer_edits {
            if let Some(deal) = change.update
                && let Some(exchange) = deal.exchange
                && deal.date != change.original_date
                && (!self.contract_covers_transfer(self.player(id)?, deal.date)
                    || !self
                        .players
                        .iter()
                        .find(|player| player.staff_id == exchange.owner)
                        .is_some_and(|player| self.contract_covers_transfer(player, deal.date)))
            {
                return Err(invalid(
                    "Os contratos atuais dos dois jogadores da troca devem cobrir a nova data da transferência.",
                ));
            }
        }
        for (&id, deal) in &self.transfer_edits {
            if deal.kind == TransferKind::PreContract
                && self
                    .pre_contract_arrival(self.player(id)?, self.contract_edits.get(&id).copied())
                    != Some(deal.date)
            {
                return Err(invalid(
                    "O vencimento do contrato atual mudou. Prepare novamente o pré-contrato para atualizar a data de chegada.",
                ));
            }
        }
        for (&id, &terms) in &self.contract_edits {
            self.validate_pre_contract_expiry(
                self.player(id)?,
                terms,
                self.scheduled_transfer_edits.get(&id),
            )?;
        }
        let mut league_totals = BTreeMap::new();
        for (&id, history) in &self.history_edits {
            if let Some(total) = self.league_total_after(self.player(id)?, history)? {
                league_totals.insert(id, total);
            }
        }
        let (temporary, mut output) = Temporary::create(&directory)?;
        self.source.seek(SeekFrom::Start(0))?;
        if io::copy(&mut self.source, &mut output)? != self.length {
            return Err(invalid(
                "O save de origem mudou durante a sessão. Abra o arquivo novamente.",
            ));
        }
        let mut edits: Vec<_> = self
            .changes()
            .into_iter()
            .map(|change| {
                Patch::bytes(
                    self.players[self.player_lookup[&change.player_id]].offset,
                    change.before.encode(),
                    change.after.encode(),
                )
            })
            .collect();
        let call_ups = self.call_up_plan(&self.call_up_edits.clone())?;
        self.export_concerns(&mut edits)?;
        edits.extend(self.club_profiles.patches());
        edits.extend(call_ups.patches);
        let mut roster_slots = HashSet::new();
        self.club_team_patches(&mut edits, &mut roster_slots)?;
        if let Some(history) = &self.history {
            for rows in self.history_edits.values() {
                for (&id, &stats) in rows.range(..ACTIVE_FIRST) {
                    edits.extend(
                        history
                            .patches(id, stats)?
                            .map(|(offset, before, after)| Patch::bytes(offset, [before], [after])),
                    );
                }
            }
        }
        for (&id, changes) in &self.suspension_edits {
            for record in &self.player(id)?.suspensions {
                let Some(&after) = changes.get(&record.id) else {
                    continue;
                };
                if after == 0 {
                    edits.extend(record.removable_links.iter().map(|&offset| {
                        Patch::bytes(offset, record.id.to_le_bytes(), [u8::MAX; 2])
                    }));
                } else if record.by_matches {
                    edits.push(Patch::bytes(
                        record.offset,
                        [record.total as u8],
                        [after as u8],
                    ));
                } else {
                    edits.push(Patch::bytes(
                        record.offset + 2,
                        record.total.to_le_bytes(),
                        after.to_le_bytes(),
                    ));
                }
            }
        }
        for (&id, &after) in &self.contract_edits {
            let contract = self
                .player(id)?
                .contracts
                .primary
                .ok_or_else(|| invalid("Contrato indisponível para exportação."))?;
            let terms = contract
                .terms
                .ok_or_else(|| invalid("Termos do contrato indisponíveis para exportação."))?;
            edits.push(Patch::bytes(
                contract.offset + TERMS_OFFSET,
                terms.raw,
                after,
            ));
        }
        for (&id, &after) in &self.loan_edits {
            let loan = self
                .player(id)?
                .contracts
                .loan
                .ok_or_else(|| invalid("Empréstimo indisponível para exportação."))?;
            let period = loan
                .loan_period
                .ok_or_else(|| invalid("Prazo do empréstimo indisponível para exportação."))?;
            if after.end != period.end {
                edits.push(Patch::bytes(
                    loan.offset + LOAN_END_OFFSET,
                    period.original_end,
                    after.end.encode(),
                ));
            }
            if let Some(wage) = after.options.wage_share {
                for (offset, before) in [
                    (TERMS_OFFSET, period.wage_share),
                    (LOAN_WAGE_SHARE_OFFSET, period.additional_wage_share),
                ] {
                    edits.push(Patch::bytes(
                        loan.offset + offset,
                        before.to_le_bytes(),
                        wage.to_le_bytes(),
                    ));
                }
            }
            for (offset, before, allowed) in [
                (
                    LOAN_CUP_OFFSET,
                    period.cup_matches,
                    after.options.allow_cup_matches,
                ),
                (
                    LOAN_PARENT_OFFSET,
                    period.parent_matches,
                    after.options.allow_parent_matches,
                ),
            ] {
                if let Some(allowed) = allowed {
                    edits.push(Patch::bytes(
                        loan.offset + offset,
                        [before],
                        [u8::from(allowed)],
                    ));
                }
            }
            if after.recall {
                edits.push(Patch::bytes(
                    loan.offset + CONTRACT_FLAGS_OFFSET,
                    [loan.flags],
                    [loan.early_return_flags()],
                ));
            }
        }
        let mut vacant_injuries = self.vacant_injuries.iter();
        for (&id, &after) in &self.squad_edits {
            let player = self.player(id)?;
            let before = self.squad_state(player);
            if before.morale != after.morale {
                let offset = player.offset + MORALE_OFFSET - PLAYER_ABILITIES_OFFSET as u64;
                edits.push(Patch::bytes(offset, [before.morale], [after.morale]));
            }
            if let (Some(before), Some(after)) = (before.asking_price, after.asking_price)
                && before != after
            {
                edits.push(Patch::bytes(
                    player.staff_offset + ASKING_PRICE_OFFSET as u64,
                    before.to_le_bytes(),
                    after.to_le_bytes(),
                ));
            }
            if let Some(record) = player.fitness {
                match (record.injury, after.injury) {
                    (Some(injury), None) => {
                        edits.push(Patch::number(
                            record.offset + INJURY_LINK_OFFSET,
                            record.injury_index as u32,
                            u32::MAX,
                        ));
                        edits.push(Patch::bytes(
                            injury.offset,
                            [injury.recovery.kind],
                            [u8::MAX],
                        ));
                    }
                    (None, Some(recovery)) => {
                        let slot = vacant_injuries
                            .next()
                            .ok_or_else(|| invalid("A tabela de lesões está sem vagas."))?;
                        let today = self
                            .current_date
                            .ok_or_else(|| invalid("Data da carreira indisponível."))?;
                        edits.push(Patch::number(
                            record.offset + INJURY_LINK_OFFSET,
                            u32::MAX,
                            slot.index as u32,
                        ));
                        edits.push(Patch::bytes(
                            slot.offset,
                            slot.bytes,
                            recovery.new_record(today)?,
                        ));
                    }
                    _ => {}
                }
                if let (Some(injury), Some(recovery)) = (record.injury, after.injury)
                    && recovery != injury.recovery
                {
                    edits.push(Patch::bytes(
                        injury.offset + INJURY_DAYS_OFFSET,
                        injury.days_bytes(injury.recovery)?,
                        injury.days_bytes(recovery)?,
                    ));
                }
                for ((offset, before), after) in FITNESS_OFFSETS
                    .into_iter()
                    .zip(record.values)
                    .zip([after.fitness, after.match_fitness])
                {
                    if let Some(after) = after.filter(|&after| after != before) {
                        edits.push(Patch::bytes(
                            record.offset + offset,
                            before.to_le_bytes(),
                            after.to_le_bytes(),
                        ));
                    }
                }
            }
            if let Some(contract) = player.contracts.current
                && let Some(number) = after
                    .shirt_number
                    .filter(|&number| Some(number) != before.shirt_number)
            {
                edits.push(Patch::bytes(
                    contract.offset + SHIRT_OFFSET,
                    [contract.shirt as u8],
                    [contract.number_byte(number)],
                ));
            }
            if let Some(contract) = player.contracts.primary {
                if let Some(status) = after
                    .transfer_status
                    .filter(|&status| Some(status) != before.transfer_status)
                {
                    edits.push(Patch::bytes(
                        contract.offset + TRANSFER_OFFSET,
                        [contract.transfer],
                        [(contract.transfer & !3) | status],
                    ));
                }
                if let Some(role) = after
                    .squad_status
                    .filter(|&role| Some(role) != before.squad_status)
                {
                    edits.push(Patch::bytes(
                        contract.offset + ROLE_OFFSET,
                        [contract.role],
                        [(contract.role & !0x70) | (role << 4)],
                    ));
                }
            }
        }
        for (&id, changes) in &self.attribute_edits {
            let player = self.player(id)?;
            let player_start = player
                .offset
                .checked_sub(PLAYER_ABILITIES_OFFSET as u64)
                .ok_or_else(|| invalid("Posição de jogador fora dos limites do save."))?;
            for (&index, &after) in changes {
                let field = FIELDS[index];
                let offset = field.offset(player_start, player.staff_offset)?;
                let before = field.raw(&player.attributes);
                let patch = if field.is_reputation() {
                    Patch::bytes(
                        offset,
                        (before as u16).to_le_bytes(),
                        (after as u16).to_le_bytes(),
                    )
                } else {
                    Patch::bytes(offset, [before as u8], [after as u8])
                };
                edits.push(patch);
            }
        }
        for (&id, edit) in &self.identity_edits {
            let player = self.player(id)?;
            let position = |offset: usize| {
                player
                    .staff_offset
                    .checked_add(offset as u64)
                    .ok_or_else(|| invalid("Posição de identidade fora dos limites do save."))
            };
            if edit.birth != player.birth {
                edits.push(Patch::bytes(
                    position(BIRTH_OFFSET)?,
                    player.birth,
                    edit.birth,
                ));
            }
            for (field, &offset) in NATION_OFFSETS.iter().enumerate() {
                if edit.nations[field] != player.nations[field] {
                    edits.push(Patch::number(
                        position(offset)?,
                        player.nations[field] as u32,
                        edit.nations[field] as u32,
                    ));
                }
            }
        }
        for (&id, record) in &self.international_edits {
            let player = self.player(id)?;
            if let Some(value) = record.primary_only
                && Some(value) != player.international.primary_only
            {
                let patch = self
                    .national_teams
                    .as_ref()
                    .and_then(|teams| teams.eligibility_patch(player.staff_id, value))
                    .ok_or_else(|| {
                        invalid("O registro de elegibilidade está indisponível para exportação.")
                    })?;
                edits.push(patch);
            }
            let before = [player.international.caps, player.international.goals];
            let after = [record.caps, record.goals];
            let position = player
                .staff_offset
                .checked_add(INTERNATIONAL_OFFSET as u64)
                .ok_or_else(|| {
                    invalid("Posição do registro internacional fora dos limites do save.")
                })?;
            for (index, (&before, &after)) in before.iter().zip(&after).enumerate() {
                if before != after {
                    edits.push(Patch::bytes(position + index as u64, [before], [after]));
                }
            }
        }
        let mut new_preferences = Vec::new();
        // A later individual choice replaces the empty row, never the batch membership.
        let empty = [[EMPTY; 3]; 4];
        let repairs = self
            .preference_batch
            .iter()
            .filter(|id| !self.preference_edits.contains_key(id))
            .map(|id| (id, &empty));
        for (&id, lists) in self.preference_edits.iter().chain(repairs) {
            let player = self.player(id)?;
            if self.preference_batch.contains(&id) && !self.can_create_preferences(player) {
                return Err(integrity::verification_error());
            }
            let preference_id = player.preference_id;
            if self.can_create_preferences(player) {
                let next = self
                    .preferences
                    .len()
                    .checked_add(new_preferences.len())
                    .and_then(|n| i32::try_from(n).ok())
                    .ok_or_else(integrity::verification_error)?;
                edits.push(Patch::number(
                    player.staff_offset + STAFF_REFERENCE as u64,
                    u32::MAX,
                    next as u32,
                ));
                new_preferences.push(integrity::new_row(next, lists));
                continue;
            }
            let record = &self.preferences[&preference_id];
            for (list, slots) in lists.iter().enumerate() {
                for (slot, &after) in slots.iter().enumerate() {
                    let before = record.lists[list][slot];
                    if before != after {
                        let offset = record
                            .offset
                            .checked_add(field_offset(list, slot) as u64)
                            .ok_or_else(|| {
                                invalid("Posição de preferência fora dos limites do save.")
                            })?;
                        edits.push(Patch::number(offset, before as u32, after as u32));
                    }
                }
            }
        }
        if !new_preferences.is_empty() {
            let offset = self
                .preference_audit
                .count_offset
                .ok_or_else(integrity::verification_error)?;
            let count = self.preferences.len() as u32;
            edits.push(Patch::number(
                offset,
                count,
                count
                    .checked_add(new_preferences.len() as u32)
                    .ok_or_else(integrity::verification_error)?,
            ));
        }
        let mut new_names: [Vec<[u8; NAME_SIZE]>; 3] = std::array::from_fn(|_| Vec::new());
        for (&id, changes) in &self.name_edits {
            let player = self.player(id)?;
            for (field, &offset) in STAFF_NAME_OFFSETS.iter().enumerate() {
                let Some(edit) = &changes[field] else {
                    continue;
                };
                let before = player.name_ids[field];
                let after = match edit {
                    NameEdit::Reference(id) => *id,
                    NameEdit::New(name) => {
                        let table = &self.names[field];
                        let id = table
                            .texts
                            .len()
                            .checked_add(new_names[field].len())
                            .and_then(|count| i32::try_from(count).ok())
                            .ok_or_else(|| {
                                invalid("A tabela de nomes excede o limite de registros.")
                            })?;
                        let country = table.countries.get(before as usize).copied().unwrap_or(-2);
                        new_names[field].push(new_name_row(name, id, country));
                        id
                    }
                };
                let position = player
                    .staff_offset
                    .checked_add(offset as u64)
                    .ok_or_else(|| invalid("Posição de nome fora dos limites do save."))?;
                edits.push(Patch::number(position, before as u32, after as u32));
            }
        }
        let mut length = self.length;
        let stadium_venues = self.write_stadium_venues(&mut output, length, &mut edits)?;
        if let Some((block, _)) = &stadium_venues {
            length = length.max(block.offset + block.size);
        }
        length = self
            .club_profiles
            .write_club_honours(&mut output, length, &mut edits)?;
        if !self.new_suspensions.is_empty() {
            length = self.write_new_suspensions(&mut output, length, &mut edits)?;
        }
        if let Some(teams) = &self.national_teams {
            length = teams.write_club_counts(
                &mut self.source,
                &mut output,
                length,
                call_ups.club_counts,
                &mut edits,
            )?;
        }
        if let Some(active) = &self.active_stats {
            length = active.export(
                &mut self.source,
                &mut output,
                length,
                &self.history_edits,
                &league_totals,
                &mut edits,
            )?;
        }
        for (growth, rows) in self.name_growth.into_iter().zip(new_names) {
            if rows.is_empty() {
                continue;
            }
            let growth = growth
                .ok_or_else(|| invalid("Este save não permite ampliar a tabela de nomes."))?;
            length = extend_name_table(
                &mut self.source,
                &mut output,
                length,
                growth,
                &rows,
                &mut edits,
            )?;
        }
        let mut active_records = self.build_new_loans(&mut edits, &mut roster_slots)?;
        for hire in self.club_profiles.staff_hires.values() {
            let offers = self.accepted_offers.as_ref().unwrap();
            let index = offers.next_active_index(active_records.len())?;
            edits.push(Patch::number(hire.link, u32::MAX, index));
            active_records.push(hire.contract);
        }
        let mut deals: Vec<_> = self.transfer_edits.values().copied().collect();
        deals.sort_unstable_by_key(|deal| deal.owner);
        let existing: Vec<_> = self.scheduled_transfer_edits.values().copied().collect();
        for change in existing.iter().filter(|change| change.update.is_none()) {
            for (link, _) in change.contracts() {
                if let Some(position) = link.active_link {
                    edits.push(Patch::number(position, change.slot, u32::MAX));
                }
            }
        }
        let mut club_info_position = None;
        if !self.release_edits.is_empty() || !deals.is_empty() || !existing.is_empty() {
            let releases = self
                .release_edits
                .iter()
                .map(|(&id, &amount)| (self.players[self.player_lookup[&id]].staff_id, amount))
                .collect();
            let (queue, layout) = self.release_queue.as_ref().unwrap();
            let (block, position) = queue.rewrite(
                &mut self.source,
                &mut output,
                *layout,
                length,
                TransferBatch {
                    deals: &deals,
                    releases: &releases,
                    existing: &existing,
                },
            )?;
            club_info_position = Some(position);
            edits.extend([
                Patch::number(
                    queue.entry_offset,
                    queue.block.offset as u32,
                    block.offset as u32,
                ),
                Patch::number(
                    queue.entry_offset + 4,
                    queue.block.size as u32,
                    block.size as u32,
                ),
            ]);
            length = block.offset + block.size;
        }
        if let Some((queue, _)) = &self.release_queue {
            self.club_profiles.transfer_finance_patches(
                queue.club_info_position,
                club_info_position.unwrap_or(queue.club_info_position),
                &mut edits,
            )?;
        }
        if !deals.is_empty() || !active_records.is_empty() || !existing.is_empty() {
            let first_slot = self
                .release_queue
                .as_ref()
                .map_or(0, |(queue, _)| queue.first_new_slot());
            let mut counts = BTreeMap::new();
            for loan in self.new_loan_edits.values() {
                let club = self.club(loan.destination).unwrap();
                if self.english_loan_club(club) {
                    *counts.entry(club.id).or_insert(0) += 1;
                }
            }
            for (club, count) in counts {
                let (relative, before, after) =
                    self.english_loan_count_change(self.club(club).unwrap(), count)?;
                let position = club_info_position
                    .unwrap_or(self.release_queue.as_ref().unwrap().0.club_info_position);
                edits.push(Patch::bytes(position + relative, [before], [after]));
            }
            let offers = self.accepted_offers.as_ref().unwrap();
            let expanded = offers.extend(
                &mut self.source,
                &mut output,
                length,
                ContractExpansion {
                    first_slot,
                    deals: &deals,
                    active_records: &active_records,
                    existing: &existing,
                },
            )?;
            // The relocated active table keeps every original row at its relative offset.
            for edit in &mut edits {
                if (offers.block.offset..offers.block.offset + offers.block.size)
                    .contains(&edit.offset)
                {
                    edit.offset = expanded.offset + (edit.offset - offers.block.offset);
                }
            }
            edits.extend([
                Patch::number(
                    offers.entry_offset,
                    offers.block.offset as u32,
                    expanded.offset as u32,
                ),
                Patch::number(
                    offers.entry_offset + 4,
                    offers.block.size as u32,
                    expanded.size as u32,
                ),
            ]);
            length = expanded.offset + expanded.size;
        }
        length = self.export_national_manager_change(&mut output, length, &mut edits)?;
        self.export_retirements(&mut output, &mut edits)?;
        edits.sort_unstable_by_key(|edit| edit.offset);
        let mut buffer = vec![
            0;
            edits
                .iter()
                .map(|edit| edit.before.len())
                .max()
                .unwrap_or(0)
        ];
        for edit in &edits {
            output.seek(SeekFrom::Start(edit.offset))?;
            let original = &mut buffer[..edit.before.len()];
            output.read_exact(original)?;
            if original != edit.before.as_ref() {
                return Err(invalid(
                    "Os dados de origem mudaram. Abra o save novamente.",
                ));
            }
            output.seek(SeekFrom::Start(edit.offset))?;
            output.write_all(&edit.after)?;
        }
        output.seek(SeekFrom::Start(0))?;
        let index = Index::read(BufReader::new(&mut output), length)?;
        if let Some((expected, tail)) = stadium_venues {
            let block = index.block("Stadium.tmp")?;
            if block.offset != expected.offset || block.size != expected.size {
                return Err(invalid(
                    "A verificação da cópia falhou. Tente exportar novamente.",
                ));
            }
            output.seek(SeekFrom::Start(
                block.offset + block.size - tail.len() as u64,
            ))?;
            let mut actual = vec![0; tail.len()];
            output.read_exact(&mut actual)?;
            if actual != tail {
                return Err(invalid(
                    "A verificação da cópia falhou. Tente exportar novamente.",
                ));
            }
        }
        self.club_profiles
            .verify_club_honours(&mut output, &index)?;
        if !self.new_suspensions.is_empty()
            || self
                .suspension_edits
                .values()
                .any(|changes| changes.values().any(|&value| value == 0))
        {
            let mut verification = BufReader::new(output.try_clone()?);
            let discipline = read_suspensions(
                &mut verification,
                index.block("discipline.dat")?,
                index.block("staff.dat")?.size / STAFF_SIZE as u64,
            )?;
            if discipline.creation.is_none() {
                return Err(invalid(
                    "O bloco disciplinar exportado ficou irreconhecível.",
                ));
            }
            for (&id, &pending) in &self.new_suspensions {
                let records = discipline.records.get(&(self.player(id)?.staff_id as u32));
                if !records.into_iter().flatten().any(|record| {
                    let suspension = record.view(record.total);
                    suspension.authorities == [pending.authority]
                        && suspension.by_matches == pending.by_matches
                        && suspension.original == pending.total
                }) {
                    return Err(invalid(
                        "A nova suspensão não foi localizada na cópia exportada.",
                    ));
                }
            }
            for (&id, changes) in &self.suspension_edits {
                if discipline
                    .records
                    .get(&(self.player(id)?.staff_id as u32))
                    .into_iter()
                    .flatten()
                    .any(|record| changes.get(&record.id) == Some(&0))
                {
                    return Err(invalid(
                        "A suspensão removida ainda consta na cópia exportada.",
                    ));
                }
            }
        }
        if let Some(active) = &self.active_stats {
            active.verify(&mut output, &index, &self.history_edits, &league_totals)?;
        }
        for edit in edits {
            output.seek(SeekFrom::Start(edit.offset))?;
            let bytes = &mut buffer[..edit.after.len()];
            output.read_exact(bytes)?;
            if bytes != edit.after.as_ref() {
                return Err(invalid(
                    "A verificação da cópia falhou. Tente exportar novamente.",
                ));
            }
        }
        if !self.new_loan_edits.is_empty() {
            let moves = self
                .new_loan_edits
                .keys()
                .map(|&id| self.loan_history(self.player(id)?, self.history_edits.get(&id)))
                .collect::<Result<Vec<_>>>()?;
            let original = self.active_stats.as_ref().unwrap();
            let active = ActiveStats::read(
                &mut output,
                index.block("player stats.dat")?,
                index.entry_offset("player stats.dat"),
                original.player_count(),
            )?
            .ok_or_else(|| invalid("A verificação das estatísticas do empréstimo falhou."))?;
            export_loan_history(&mut output, &index, &active, self.history.as_ref(), &moves)?;
        }
        self.verify_retirements(&output, &index)?;
        if !new_preferences.is_empty() {
            integrity::insert_rows(&mut output, &new_preferences)?;
        }
        output.sync_all()?;
        drop(output);
        // Publish the complete file with a filesystem operation that does not replace a destination.
        publish(&temporary.0, &destination).map_err(|error| {
            if error.kind() == io::ErrorKind::AlreadyExists {
                Error::DestinationExists
            } else {
                error.into()
            }
        })?;
        self.discard();
        Ok(())
    }
}

#[cfg(windows)]
fn publish(source: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
    }

    let wide = |path: &Path| -> io::Result<Vec<u16>> {
        let mut text: Vec<_> = path.as_os_str().encode_wide().collect();
        if text.contains(&0) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Caminho inválido",
            ));
        }
        text.push(0);
        Ok(text)
    };
    let source = wide(source)?;
    let destination = wide(destination)?;
    // Both paths are NUL-terminated and live for the call. Zero flags prevent replacement and copying.
    if unsafe { MoveFileExW(source.as_ptr(), destination.as_ptr(), 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
fn publish(source: &Path, destination: &Path) -> io::Result<()> {
    fs::hard_link(source, destination)
}

struct Temporary(PathBuf);

impl Temporary {
    fn create(directory: &Path) -> Result<(Self, File)> {
        loop {
            let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let path = directory.join(format!(".cm-save-{}-{sequence}.tmp", std::process::id()));
            match File::options()
                .read(true)
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => return Ok((Self(path), file)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            }
        }
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub(crate) fn visit_rows<const SIZE: usize>(
    input: &mut BufReader<File>,
    block: Block,
    mut visit: impl FnMut(u64, &[u8; SIZE]) -> Result<()>,
) -> Result<()> {
    if !block.size.is_multiple_of(SIZE as u64) {
        return Err(invalid(
            "Um bloco tem registros de tamanho incompatível com o CM 01/02.",
        ));
    }
    input.seek(SeekFrom::Start(block.offset))?;
    let mut row = [0; SIZE];
    for relative in (0..block.size).step_by(SIZE) {
        input.read_exact(&mut row)?;
        visit(block.offset + relative, &row)?;
    }
    Ok(())
}

fn read_preferences(
    input: &mut BufReader<File>,
    audit: &mut integrity::Audit,
    index: &Index,
) -> Result<HashMap<i32, PreferenceRecord>> {
    let Ok(block) = index.block("Preferences.dat") else {
        return Ok(HashMap::new());
    };
    if block.size == 0 || !block.size.is_multiple_of(RECORD_SIZE as u64) {
        return Ok(HashMap::new());
    }
    let mut records = HashMap::new();
    let mut duplicate_ids = HashSet::new();
    visit_rows::<RECORD_SIZE>(input, block, |offset, row| {
        let id = i32_at(row, 0);
        if id >= 0
            && records
                .insert(id, PreferenceRecord::from_row(offset, row))
                .is_some()
        {
            duplicate_ids.insert(id);
        }
        Ok(())
    })?;
    audit.available = true;
    let count = block.size / RECORD_SIZE as u64;
    if records.len() as u64 == count
        && records
            .iter()
            .all(|(&id, row)| row.offset == block.offset + id as u64 * RECORD_SIZE as u64)
    {
        audit.count_offset = integrity::validated_count(input, index, count)?;
    }
    audit.duplicates = duplicate_ids;
    for id in &audit.duplicates {
        records.remove(id);
    }
    Ok(records)
}

fn read_english_loan_rules(
    input: &mut BufReader<File>,
    index: &Index,
) -> Result<Option<EnglishLoanRules>> {
    let Ok(block) = index.block("general.dat") else {
        return Ok(None);
    };
    let mut version = [0; 20];
    if SAVED_VERSION_OFFSET + version.len() as u64 > block.size {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(block.offset + SAVED_VERSION_OFFSET))?;
    input.read_exact(&mut version)?;
    let Some(end) = version.iter().position(|&byte| byte == 0) else {
        return Ok(None);
    };
    let rules = match &version[..end] {
        b"3.9.68" => EnglishLoanRules {
            seasonal: 5,
            simultaneous: 2,
            restricted_division: english_premier_division(input, index)?,
        },
        b"26/27 V1.1" => EnglishLoanRules {
            seasonal: 9,
            simultaneous: 9,
            restricted_division: None,
        },
        _ => return Ok(None),
    };
    Ok(Some(rules))
}

fn read_current_date(input: &mut BufReader<File>, index: &Index) -> Result<Option<Date>> {
    let Ok(block) = index.block("general.dat") else {
        return Ok(None);
    };
    let mut date = [0; 8];
    if GAME_DATE_OFFSET + date.len() as u64 > block.size {
        return Ok(None);
    }
    let offset = block
        .offset
        .checked_add(GAME_DATE_OFFSET)
        .ok_or_else(|| invalid("Posição da data da carreira fora dos limites do save."))?;
    input.seek(SeekFrom::Start(offset))?;
    input.read_exact(&mut date)?;
    Ok(Date::decode(date))
}

fn read_countries(
    input: &mut BufReader<File>,
    index: &Index,
    current_date: Option<Date>,
) -> Result<Vec<Country>> {
    let Ok(block) = index.block("nation.dat") else {
        return Ok(Vec::new());
    };
    if !block.size.is_multiple_of(NATION_SIZE as u64) {
        return Ok(Vec::new());
    }
    let mut countries = Vec::new();
    let mut ids = HashSet::new();
    let mut counts = HashMap::new();
    let mut duplicate_id = false;
    let mut argentine_country = None;
    visit_rows::<NATION_SIZE>(input, block, |_, row| {
        let id = i32_at(row, 0);
        let label = latin1(&row[4..54]).trim().to_owned();
        if id >= 0 && !label.is_empty() {
            duplicate_id |= !ids.insert(id);
            *counts.entry(label.clone()).or_insert(0) += 1;
            let search = fold_search(&format!("{label} {}", latin1(&row[56..87])));
            let active_argentina = &row[83..86] == b"ARG" && matches!(row[284], 1 | 2);
            let english_loan_rules = matches!(&row[83..86], b"ENG" | b"ING");
            if active_argentina {
                argentine_country = Some(countries.len());
            }
            countries.push(Country {
                id,
                code: row[83..86].try_into().unwrap(),
                interest_region: row[118],
                interest_language: row[119],
                interest_economic_band: row[126] as i8,
                interest_transfer_class: row[133] as i8,
                continent: i32_at(row, 113),
                national_stadium: i32_at(row, 128),
                active_league: row[284] != 0,
                national_management_rating: i32_at(row, 136),
                label,
                search,
                archive_year: archive_cutoff(row)
                    .zip(current_date)
                    .map(|(cutoff, date)| date.season_year(cutoff)),
                // Argentina's loan rule admits foreigners in the active league.
                admits_foreign_loans: active_argentina,
                english_loan_rules,
                english_work_permits: english_loan_rules && row[118] == 14,
                eu_nationality: row[127] == 2,
                swiss_nationality: &row[83..86] == b"SUI",
                has_reserve_squad: row[83..86].iter().all(u8::is_ascii_uppercase)
                    && !matches!(&row[83..86], b"GER" | b"ESP" | b"POR"),
            });
        }
        Ok(())
    })?;
    if duplicate_id {
        return Ok(Vec::new());
    }
    if let Some((country, date)) = argentine_country.zip(current_date) {
        let country = &mut countries[country];
        country.archive_year =
            argentine_archive_year(input, index, country.id, date.season_year(0))?;
    }
    for country in &mut countries {
        if counts[&country.label] > 1 {
            country.label.push_str(&format!(" [#{}]", country.id));
        }
    }
    countries.sort_unstable_by(|a, b| a.search.cmp(&b.search).then(a.id.cmp(&b.id)));
    Ok(countries)
}

fn read_names(input: &mut BufReader<File>, index: &Index, name: &str) -> Result<NameTable> {
    let mut names = NameTable {
        texts: Vec::new(),
        countries: Vec::new(),
        indexed_rows: true,
    };
    visit_rows::<NAME_SIZE>(input, index.block(name)?, |_, row| {
        names.indexed_rows &= row[50] == 0 && u32_at(row, 51) as usize == names.texts.len();
        names.texts.push(latin1(&row[..50]));
        names.countries.push(i32_at(row, 55));
        Ok(())
    })?;
    Ok(names)
}

fn name_growth_for(
    input: &mut BufReader<File>,
    index: &Index,
    field: usize,
) -> Result<Option<NameGrowth>> {
    let Ok(database) = index.block("index.dat") else {
        return Ok(None);
    };
    let name = NAME_BLOCKS[field];
    let block = index.block(name)?;
    let mut descriptor = [0; 67];
    let start = NAME_DESCRIPTORS[field];
    if start + descriptor.len() as u64 > database.size {
        return Ok(None);
    }
    let offset = database.offset + start;
    input.seek(SeekFrom::Start(offset))?;
    input.read_exact(&mut descriptor)?;
    if latin1(&descriptor[..51]) != name
        || u64::from(u32_at(&descriptor, NAME_COUNT_OFFSET)) != block.size / NAME_SIZE as u64
    {
        return Ok(None);
    }
    Ok(Some(NameGrowth {
        block,
        entry_offset: index.entry_offset(name),
        count_offset: offset + NAME_COUNT_OFFSET as u64,
    }))
}

fn new_name_row(name: &str, id: i32, country: i32) -> [u8; NAME_SIZE] {
    let mut row = [0; NAME_SIZE];
    for (byte, ch) in row.iter_mut().zip(name.chars()) {
        *byte = ch as u8;
    }
    row[51..55].copy_from_slice(&id.to_le_bytes());
    row[55..59].copy_from_slice(&country.to_le_bytes());
    row[59] = 1;
    row
}

fn extend_name_table(
    source: &mut BufReader<File>,
    output: &mut File,
    original_length: u64,
    growth: NameGrowth,
    rows: &[[u8; NAME_SIZE]],
    edits: &mut Vec<Patch>,
) -> Result<u64> {
    let block = growth.block;
    let size = (rows.len() as u64)
        .checked_mul(NAME_SIZE as u64)
        .and_then(|extra| block.size.checked_add(extra))
        .and_then(|size| u32::try_from(size).ok())
        .ok_or_else(|| invalid("A tabela de nomes excede o tamanho suportado."))?;
    let offset = u32::try_from(original_length)
        .map_err(|_| invalid("A tabela de nomes ficaria fora do limite do índice."))?;
    source.seek(SeekFrom::Start(block.offset))?;
    output.seek(SeekFrom::Start(original_length))?;
    if io::copy(&mut source.take(block.size), output)? != block.size {
        return Err(invalid(
            "A tabela de nomes de origem mudou. Abra o save novamente.",
        ));
    }
    for row in rows {
        output.write_all(row)?;
    }
    output.seek(SeekFrom::Start(original_length + block.size))?;
    for row in rows {
        let mut actual = [0; NAME_SIZE];
        output.read_exact(&mut actual)?;
        if &actual != row {
            return Err(invalid(
                "A verificação dos novos nomes falhou. Tente exportar novamente.",
            ));
        }
    }
    let original_size = block.size as u32;
    edits.extend([
        Patch::number(growth.entry_offset, block.offset as u32, offset),
        Patch::number(growth.entry_offset + 4, original_size, size),
        Patch::number(
            growth.count_offset,
            original_size / NAME_SIZE as u32,
            size / NAME_SIZE as u32,
        ),
    ]);
    Ok(u64::from(offset) + u64::from(size))
}

fn name_at(names: &[String], index: i32) -> &str {
    names
        .get(index as usize)
        .map(|name| name.trim())
        .unwrap_or_default()
}

fn matches_player_range<T: Ord>(
    (min, max): (Option<T>, Option<T>),
    value: impl FnOnce() -> Option<T>,
) -> bool {
    (min.is_none() && max.is_none())
        || value().is_some_and(|value| {
            min.is_none_or(|min| value >= min) && max.is_none_or(|max| value <= max)
        })
}

fn valid_ability(value: i16) -> Option<i16> {
    (1..=200).contains(&value).then_some(value)
}

fn fold_search(value: &str) -> String {
    value
        .chars()
        .flat_map(char::to_lowercase)
        .map(|ch| match ch {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            _ => ch,
        })
        .collect()
}

fn matches_query(text: &str, query: &str) -> bool {
    query.split_whitespace().all(|word| text.contains(word))
}

fn page<T>(matches: impl Iterator<Item = T>, start: usize, limit: usize) -> Page<T> {
    let mut total = 0;
    let mut items = Vec::new();
    for (index, item) in matches.enumerate() {
        if index >= start && items.len() < limit {
            items.push(item);
        }
        total += 1;
    }
    Page { total, items }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publication_preserves_a_destination_created_during_export() {
        let directory = fs::canonicalize(std::env::temp_dir()).unwrap();
        let (temporary, mut output) = Temporary::create(&directory).unwrap();
        output.write_all(b"validated copy").unwrap();
        output.sync_all().unwrap();
        drop(output);

        let (destination, mut other) = Temporary::create(&directory).unwrap();
        other.write_all(b"another export").unwrap();
        drop(other);

        let failure = publish(&temporary.0, &destination.0).unwrap_err();
        assert_eq!(failure.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&destination.0).unwrap(), b"another export");
        assert_eq!(fs::read(&temporary.0).unwrap(), b"validated copy");

        let abandoned = temporary.0.clone();
        drop(temporary);
        assert_eq!(
            fs::symlink_metadata(abandoned).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert_eq!(fs::read(&destination.0).unwrap(), b"another export");
    }
}
