mod active_stats;
mod attributes;
mod call_up_calendar;
mod club_calendar;
mod club_honours;
mod club_records;
mod contracts;
mod date;
mod game_currency;
mod history;
mod index;
mod national;
mod preferences;
mod session;
mod squad;
mod suspensions;
mod tactics;
mod transfers;

pub use attributes::AttributeValue;
pub use contracts::{ContractTerms, LoanContract, LoanOptions, NewLoanRequest};
pub use game_currency::{GameCurrency, game_currency};
pub use history::{CareerRow, CareerStats};
pub use index::{Block, Index};
pub use national::{CallUp, NationalSquad};
pub use preferences::{PreferenceIds, PreferenceTarget, Preferences};
pub use session::{
    Abilities, AttributeCopyDraft, AttributeCopyRow, AvailabilityIssue, Change, Club, ClubChange,
    ClubDirectoryEntry, ClubField, ClubFinancialNews, ClubHonour, ClubOption, ClubOverview,
    ClubPodium, ClubProfile, ClubStaffRow, ClubTransferClause, CompetitionCalendar,
    CompetitionGame, CompetitionStanding, CupEntryOptions, DepthPlayer, FutureTransfer, Identity,
    InternalCandidate, InternationalRecord, LeagueImpact, LegendOptions, MovementRule, Page,
    PendingLoan, PlanPlayer, PlanSection, Player, PlayerAffiliation, PlayerContractFilters,
    PlayerFilters, PlayerOrder, PlayerPosition, PlayerSearchField, PlayerStatRange,
    PlayerTransformation, PreferenceFinding, PreferenceIssue, ProfileEdit, QualificationAllocation,
    QualificationPair, QuickAttributePreset, QuickPresetFit, QuickSquadAction, QuickSquadField,
    QuickSquadPreview, QuickSquadRow, QuickSuggestionSide, RecruitmentCandidate, RecruitmentDepth,
    RecruitmentSelection, Session, SquadNeed, SquadPlan, SquadReport, StaffActions, StaffAttribute,
    StaffAttributeChange, StaffDirectoryEntry, StaffImprovementPreset, StaffImprovementPreview,
    StaffOrder, StaffProfile, StaffRenewalPreview, StaffSearch, TransformationSummary,
    player_search_fields,
};
pub use squad::{InjuryRecovery, SquadState};
pub use suspensions::{NewSuspension, Suspension};
pub use transfers::{
    CompletedTransferTerms, ScheduledTransferRequest, TransferConditions, TransferExchangeRequest,
    TransferKind, TransferRequest,
};

use std::{fmt, fs::File, io, path::Path};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Compressed,
    Invalid(String),
    InvalidField { field: String, message: String },
    DestinationExists,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Compressed => write!(
                f,
                "Este save está compactado. Desative a compactação nas opções do CM e salve a carreira novamente."
            ),
            Self::Invalid(message) => f.write_str(message),
            Self::InvalidField { message, .. } => f.write_str(message),
            Self::DestinationExists => {
                write!(f, "O destino já existe. Escolha outro nome para a cópia.")
            }
            Self::Io(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                write!(f, "O arquivo está incompleto. Escolha outro save.")
            }
            Self::Io(error) => write!(
                f,
                "Falha ao acessar o arquivo ({error}). Confira o caminho e as permissões."
            ),
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    pub(crate) fn at(self, field: impl Into<String>) -> Self {
        match self {
            Self::Invalid(message) => Self::InvalidField {
                field: field.into(),
                message,
            },
            error => error,
        }
    }

    pub fn field(&self) -> Option<&str> {
        match self {
            Self::InvalidField { field, .. } => Some(field),
            _ => None,
        }
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

fn open_source(path: &Path) -> io::Result<File> {
    let mut options = File::options();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Keep the snapshot stable while the session is open.
        options.share_mode(1);
    }
    options.open(path)
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

fn latin1(bytes: &[u8]) -> String {
    bytes
        .iter()
        .take_while(|&&byte| byte != 0)
        .map(|&byte| char::from(byte))
        .collect()
}

fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn i32_at(bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}
