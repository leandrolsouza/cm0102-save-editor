#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod updates;

use cm_save::StaffImprovementPreset;
use cm_save::{
    Abilities, AttributeCopyDraft, AttributeValue, ContractTerms, Error as SaveError, Identity,
    InjuryRecovery, InternationalRecord, LoanContract, LoanOptions, NewLoanRequest, NewSuspension,
    Player, PlayerAffiliation, PlayerContractFilters, PlayerFilters, PlayerOrder, PlayerPosition,
    PlayerStatRange, PreferenceIds, PreferenceTarget, Preferences, ProfileEdit,
    QuickAttributePreset, QuickSquadAction, QuickSuggestionSide, RecruitmentCandidate,
    RecruitmentSelection, ScheduledTransferRequest, Session, SquadState, StaffOrder, StaffSearch,
    Suspension, TransferConditions, TransferExchangeRequest, TransferKind, TransferRequest,
    player_search_fields,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::ErrorKind,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::State;

#[derive(Default)]
struct Editor(Arc<Mutex<Option<Session>>>);

#[derive(Default)]
struct ExportedCopy(Arc<Mutex<Option<PathBuf>>>);

impl Editor {
    fn use_session<T, E: From<String>>(
        &self,
        action: impl FnOnce(&mut Session) -> Result<T, E>,
    ) -> Result<T, E> {
        let mut guard = self
            .0
            .lock()
            .map_err(|_| String::from("Reinicie o editor e abra o save novamente."))?;
        action(
            guard
                .as_mut()
                .ok_or_else(|| String::from("Abra um save primeiro."))?,
        )
    }
}

#[derive(Serialize)]
struct SaveInfo {
    path: String,
    name: String,
    current_date: Option<String>,
    managed_clubs: Vec<ClubItem>,
}

#[derive(Serialize)]
struct GameCurrencyItem {
    index: u8,
    multiplier: f64,
    euro_rate: Option<f64>,
}

#[tauri::command]
async fn read_game_currency(
    save_path: Option<PathBuf>,
    installation: Option<PathBuf>,
) -> Result<Option<GameCurrencyItem>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        cm_save::game_currency(save_path.as_deref(), installation.as_deref()).map(|settings| {
            GameCurrencyItem {
                index: settings.index,
                multiplier: settings.multiplier,
                euro_rate: settings.euro_rate,
            }
        })
    })
    .await
    .map_err(|error| error.to_string())
}

#[derive(Serialize)]
struct ClubItem {
    id: i32,
    name: String,
}

#[derive(Serialize)]
struct ClubDirectoryItem {
    id: i32,
    name: String,
    city: Option<String>,
    country: Option<String>,
    division: Option<String>,
    show_id: bool,
}

#[derive(Serialize)]
#[serde(remote = "cm_save::ClubField")]
struct ClubFieldData {
    key: std::borrow::Cow<'static, str>,
    label: &'static str,
    section: &'static str,
    control: &'static str,
    value: String,
    display: String,
    editable: bool,
    min: Option<i32>,
    max: Option<i32>,
    max_length: Option<usize>,
    optional: bool,
    ledger: Option<(&'static str, &'static str, &'static str)>,
    detail: Option<String>,
    rival_reciprocal: Option<bool>,
}

#[derive(Serialize)]
struct ClubFieldItem(#[serde(with = "ClubFieldData")] cm_save::ClubField);

#[derive(Serialize)]
#[serde(remote = "cm_save::ClubOption")]
struct ClubOptionData {
    id: i32,
    label: String,
    detail: Option<String>,
}

#[derive(Serialize)]
struct ClubOptionItem(#[serde(with = "ClubOptionData")] cm_save::ClubOption);

#[derive(Serialize)]
#[serde(remote = "cm_save::ClubStaffRow")]
struct ClubStaffRowData {
    id: i32,
    name: String,
    role: &'static str,
    wage: Option<i32>,
    ends_on: Option<String>,
    rolling: bool,
    max_wage: Option<i32>,
    can_edit_end: bool,
}

#[derive(Serialize)]
struct ClubStaffRowItem(#[serde(with = "ClubStaffRowData")] cm_save::ClubStaffRow);

#[derive(Serialize)]
struct StaffDirectoryItem {
    id: i32,
    name: String,
    role: &'static str,
    club: Option<ClubOptionItem>,
    unattached: bool,
}

impl From<cm_save::StaffDirectoryEntry> for StaffDirectoryItem {
    fn from(entry: cm_save::StaffDirectoryEntry) -> Self {
        Self {
            id: entry.id,
            name: entry.name,
            role: entry.role,
            club: entry.club.map(ClubOptionItem),
            unattached: entry.unattached,
        }
    }
}

#[derive(Serialize)]
struct StaffProfileData {
    person: StaffDirectoryItem,
    contract: ClubStaffRowItem,
    attributes: Vec<StaffAttributeItem>,
    actions: StaffActionsData,
    pending_placement: Option<StaffDirectoryItem>,
}

#[derive(Serialize)]
struct StaffActionsData {
    hire: bool,
    move_club: bool,
    manager_swap: bool,
    manager_appointment: bool,
    release: bool,
    roles: Vec<ClubOptionItem>,
    colleagues: Vec<ClubOptionItem>,
}

#[derive(Serialize)]
#[serde(remote = "cm_save::StaffAttribute")]
struct StaffAttributeData {
    key: &'static str,
    original: u16,
    value: u16,
    minimum: u16,
    maximum: u16,
    editable: bool,
    #[serde(serialize_with = "serialize_staff_attribute_options")]
    options: Vec<cm_save::ClubOption>,
}

fn serialize_staff_attribute_options<S: serde::Serializer>(
    options: &[cm_save::ClubOption],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    options
        .iter()
        .cloned()
        .map(ClubOptionItem)
        .collect::<Vec<_>>()
        .serialize(serializer)
}

#[derive(Serialize)]
struct StaffAttributeItem(#[serde(with = "StaffAttributeData")] cm_save::StaffAttribute);

#[derive(Serialize)]
#[serde(remote = "cm_save::StaffAttributeChange")]
struct StaffAttributeChangeData {
    id: i32,
    name: String,
    key: &'static str,
    before: u16,
    after: u16,
}

#[derive(Serialize)]
struct StaffAttributeChangeItem(
    #[serde(with = "StaffAttributeChangeData")] cm_save::StaffAttributeChange,
);

#[derive(Serialize)]
struct StaffProfileChanges {
    clubs: Vec<ClubChangeItem>,
    staff: Vec<StaffAttributeChangeItem>,
}

#[derive(Serialize)]
#[serde(
    remote = "cm_save::CompletedTransferTerms",
    tag = "kind",
    content = "value",
    rename_all = "snake_case"
)]
enum CompletedTransferTermsData {
    ResalePercent(u8),
    LeagueAppearances { amount: i32, games: u8 },
    InternationalAppearances { amount: i32, games: u8 },
}

#[derive(Serialize)]
struct ClubTransferClauseItem {
    id: u64,
    player: String,
    counterpart: Option<String>,
    receivable: bool,
    editable: bool,
    pending: bool,
    #[serde(with = "CompletedTransferTermsData")]
    terms: cm_save::CompletedTransferTerms,
    appearances: Option<i16>,
    games_options: Vec<u8>,
}

#[derive(Serialize)]
struct ClubProfileItem {
    id: i32,
    name: String,
    fields: Vec<ClubFieldItem>,
    financial_news: Vec<ClubFinancialNewsItem>,
    installment_start: usize,
    installment_total: usize,
    installment_page_size: usize,
    colours: Vec<ClubOptionItem>,
    ground: Option<ClubOptionItem>,
    ground_clubs: Vec<String>,
    alternate_ground: Option<ClubOptionItem>,
    alternate_ground_clubs: Vec<String>,
    division_swap_options: Vec<ClubOptionItem>,
    state_swap_options: Vec<ClubOptionItem>,
    last_division_options: Vec<ClubOptionItem>,
    honour_add_year_max: Option<i16>,
    staff: Vec<ClubStaffRowItem>,
    staff_role_options: Vec<ClubOptionItem>,
    staff_role_members: Vec<ClubOptionItem>,
    can_hire_staff: bool,
    staff_role_vacancies: Vec<ClubOptionItem>,
    chairman_swap_options: Vec<ClubOptionItem>,
    can_swap_manager: bool,
    board_goal_options: Vec<ClubOptionItem>,
    linked_team: Option<ClubOptionItem>,
    linked_team_unresolved: bool,
    needs_club_name_catalog: bool,
}

#[derive(Serialize)]
#[serde(remote = "cm_save::ClubFinancialNews")]
struct ClubFinancialNewsData {
    label: &'static str,
    date: String,
    amount: i32,
    transfer_budget: Option<i32>,
}

#[derive(Serialize)]
struct ClubFinancialNewsItem(#[serde(with = "ClubFinancialNewsData")] cm_save::ClubFinancialNews);

#[derive(Serialize)]
#[serde(remote = "cm_save::ClubChange")]
struct ClubChangeData {
    id: i32,
    name: String,
    field: std::borrow::Cow<'static, str>,
    label: std::borrow::Cow<'static, str>,
    section: &'static str,
    before: String,
    after: String,
    ground_id: Option<i32>,
    ground_name: Option<String>,
    ground_clubs: Vec<String>,
    honour_id: Option<usize>,
    honour_competition: Option<String>,
    honour_clubs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    staff_renewal_batch: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rival_batch: Option<u32>,
}

#[derive(Serialize)]
struct ClubChangeItem(#[serde(with = "ClubChangeData")] cm_save::ClubChange);

#[derive(Serialize)]
#[serde(remote = "cm_save::ClubHonour")]
struct ClubHonourData {
    id: usize,
    year: i16,
    competition: String,
    place: Option<u8>,
    pending: bool,
    editable: bool,
    removal_pending: bool,
}

#[derive(Serialize)]
struct ClubHonourItem(#[serde(with = "ClubHonourData")] cm_save::ClubHonour);

#[derive(Serialize)]
struct ClubPodiumItem {
    year: i16,
    year_max: i16,
    competition: String,
    clubs: [ClubOptionItem; 3],
    year_editable: bool,
    can_remove: bool,
}

#[derive(Serialize)]
struct PlayerItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<PlayerListDetails>,
    id: i32,
    name: String,
    club: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    age: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scout_rating: Option<f64>,
    ca: i16,
    pa: i16,
    editable: bool,
    pending: Option<AbilityItem>,
    roster_destination: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    position: Option<PlayerPositionItem>,
}

#[derive(Serialize)]
struct PlayerListDetails {
    nationality: String,
    wage: Option<i32>,
    expires: Option<String>,
    price: Option<i32>,
    fitness: Option<i16>,
    morale: u8,
}

#[derive(Serialize)]
struct AbilityItem {
    ca: i16,
    pa: i16,
}

#[derive(Serialize)]
struct PlayerPositionItem {
    roles: Vec<&'static str>,
    sides: Vec<&'static str>,
}

impl From<PlayerPosition> for PlayerPositionItem {
    fn from(position: PlayerPosition) -> Self {
        Self {
            roles: position.roles,
            sides: position.sides,
        }
    }
}

#[derive(Serialize)]
struct PlayerProfile {
    concerns: Vec<(u8, Option<String>, bool)>,
    teammates: Vec<(i32, String)>,
    club_id: Option<i32>,
    #[serde(flatten)]
    item: PlayerItem,
    playing_position: Option<PlayerPositionItem>,
    names: [String; 3],
    pending_names: Option<[String; 3]>,
    can_create_names: [bool; 3],
    identity: IdentityItem,
    pending_identity: Option<IdentityItem>,
    retirement: (&'static str, Option<String>),
    original_retirement: (&'static str, Option<String>),
    can_edit_retirement: bool,
    academy_arrival: Option<String>,
    international: InternationalItem,
    pending_international: Option<InternationalItem>,
    call_up: Option<CallUpItem>,
    call_up_editor: Option<CallUpEditor>,
    pending_call_up: Option<ClubItem>,
    current_date: Option<String>,
    has_country_catalog: bool,
    attributes: Vec<AttributeItem>,
    preferences: Option<PreferenceItem>,
    squad_state: Option<SquadItem>,
    pending_squad_state: Option<SquadItem>,
    quick_squad_batches: Vec<QuickSquadBatchItem>,
    linked_club_team: bool,
    can_add_injury: bool,
    suspensions: Vec<SuspensionItem>,
    suspension_authorities: Vec<u8>,
    pending_new_suspension: Option<NewSuspensionItem>,
    contract: Option<ContractItem>,
    contract_club: Option<String>,
    loan: Option<LoanItem>,
    release: Option<ReleaseItem>,
    future_transfer: Option<FutureTransferItem>,
    scheduled_transfer: Option<ScheduledTransferItem>,
    pending_transfer: Option<FutureTransferItem>,
    can_schedule_transfer: bool,
    free_signing_date: Option<String>,
    pre_contract_date: Option<String>,
    can_create_loan: bool,
    pending_new_loan: Option<PendingLoanItem>,
    has_career_history: bool,
    career_history_changes: Vec<CareerRowItem>,
}

#[derive(Deserialize, Serialize)]
#[serde(remote = "cm_save::CareerStats")]
struct CareerStatsItem {
    starts: u8,
    substitute_apps: u8,
    goals: u8,
    assists: u8,
    yellow_cards: u8,
    red_cards: u8,
}

#[derive(Deserialize, Serialize)]
struct CareerCounts(#[serde(with = "CareerStatsItem")] cm_save::CareerStats);

#[derive(Serialize)]
struct CareerRowItem {
    id: u32,
    current: bool,
    year: u16,
    club: Option<String>,
    club_id: i32,
    category: u8,
    original: CareerCounts,
    pending: Option<CareerCounts>,
    editable: bool,
}

impl From<cm_save::CareerRow<'_>> for CareerRowItem {
    fn from(row: cm_save::CareerRow<'_>) -> Self {
        Self {
            id: row.id,
            current: row.current,
            year: row.year,
            club: row.club.map(str::to_owned),
            club_id: row.club_id,
            category: row.category,
            original: CareerCounts(row.original),
            pending: row.pending.map(CareerCounts),
            editable: row.editable,
        }
    }
}

#[derive(Serialize)]
struct PendingLoanItem {
    club_id: i32,
    club: String,
    end: String,
    wage_share: i32,
    allow_cup_matches: bool,
    allow_parent_matches: bool,
}

#[derive(Serialize)]
struct FutureTransferItem {
    kind: TransferKindItem,
    club_id: i32,
    club: String,
    date: String,
    fee: i32,
    conditions: TransferConditionsItem,
    exchanges: Vec<TransferParticipantItem>,
    wage: Option<i32>,
    contract_end: Option<String>,
}

#[derive(Serialize)]
struct TransferParticipantItem {
    player_id: i32,
    name: String,
    wage: Option<i32>,
    contract_end: Option<String>,
}

#[derive(Serialize)]
struct ScheduledTransferItem {
    can_edit: bool,
    can_cancel: bool,
    cancelled: bool,
    pending: Option<FutureTransferItem>,
}

impl From<cm_save::FutureTransfer<'_>> for FutureTransferItem {
    fn from(deal: cm_save::FutureTransfer<'_>) -> Self {
        Self {
            kind: match deal.kind {
                TransferKind::Transfer => TransferKindItem::Transfer,
                TransferKind::FreeAgent => TransferKindItem::FreeAgent,
                TransferKind::PreContract => TransferKindItem::PreContract,
            },
            club_id: deal.club_id,
            club: deal.club.to_owned(),
            date: deal.date,
            fee: deal.fee,
            conditions: TransferConditionsItem {
                installments: deal.conditions.installments,
                sell_on_percent: deal.conditions.sell_on_percent,
                league_bonus: deal.conditions.league_bonus,
                league_games: deal.conditions.league_games,
                international_bonus: deal.conditions.international_bonus,
                international_games: deal.conditions.international_games,
            },
            exchanges: deal
                .exchanges
                .into_iter()
                .map(|player| TransferParticipantItem {
                    player_id: player.player_id,
                    name: player.name.to_owned(),
                    wage: player.wage,
                    contract_end: player.contract_end,
                })
                .collect(),
            wage: deal.wage,
            contract_end: deal.contract_end,
        }
    }
}

#[derive(Serialize)]
struct ReleaseItem {
    queued: bool,
    pending_compensation: Option<i32>,
}

#[derive(Serialize)]
struct LoanItem {
    club: String,
    starts_on: String,
    ends_on: String,
    pending_end: Option<String>,
    editable: bool,
    early_return_on: Option<String>,
    return_scheduled: bool,
    pending_return: bool,
    wage_share: Option<i32>,
    allow_cup_matches: bool,
    allow_parent_matches: bool,
    wage_share_editable: bool,
    pending_wage_share: Option<i32>,
    pending_allow_cup_matches: Option<bool>,
    pending_allow_parent_matches: Option<bool>,
}

impl From<LoanContract> for LoanItem {
    fn from(loan: LoanContract) -> Self {
        Self {
            club: loan.club,
            starts_on: loan.starts_on,
            ends_on: loan.ends_on,
            pending_end: loan.pending_end,
            editable: loan.editable,
            early_return_on: loan.early_return_on,
            return_scheduled: loan.return_scheduled,
            pending_return: loan.pending_return,
            wage_share: loan.wage_share,
            allow_cup_matches: loan.allow_cup_matches,
            allow_parent_matches: loan.allow_parent_matches,
            wage_share_editable: loan.wage_share_editable,
            pending_wage_share: loan.pending_options.wage_share,
            pending_allow_cup_matches: loan.pending_options.allow_cup_matches,
            pending_allow_parent_matches: loan.pending_options.allow_parent_matches,
        }
    }
}

#[derive(Serialize)]
struct ContractItem {
    original: ContractTermsItem,
    pending: Option<ContractTermsItem>,
    dates_editable: bool,
    duration_editable: bool,
}

#[derive(Serialize, Deserialize)]
struct ContractTermsItem {
    wage: i32,
    bonuses: [i32; 3],
    clauses: [bool; 4],
    release_fee: i32,
    starts_on: Option<String>,
    ends_on: Option<String>,
    part_time: bool,
    rolling: bool,
    trial: bool,
}

impl From<ContractTerms> for ContractTermsItem {
    fn from(terms: ContractTerms) -> Self {
        Self {
            wage: terms.wage,
            bonuses: terms.bonuses,
            clauses: terms.clauses,
            release_fee: terms.release_fee,
            starts_on: terms.starts_on,
            ends_on: terms.ends_on,
            part_time: terms.part_time,
            rolling: terms.rolling,
            trial: terms.trial,
        }
    }
}

impl From<ContractTermsItem> for ContractTerms {
    fn from(terms: ContractTermsItem) -> Self {
        Self {
            wage: terms.wage,
            bonuses: terms.bonuses,
            clauses: terms.clauses,
            release_fee: terms.release_fee,
            starts_on: terms.starts_on,
            ends_on: terms.ends_on,
            part_time: terms.part_time,
            rolling: terms.rolling,
            trial: terms.trial,
        }
    }
}

#[derive(Serialize)]
struct SuspensionItem {
    id: u16,
    authorities: Vec<u8>,
    starts_on: String,
    by_matches: bool,
    served: u8,
    original: u16,
    value: u16,
    can_remove: bool,
}

impl From<Suspension> for SuspensionItem {
    fn from(suspension: Suspension) -> Self {
        Self {
            id: suspension.id,
            authorities: suspension.authorities,
            starts_on: suspension.starts_on,
            by_matches: suspension.by_matches,
            served: suspension.served,
            original: suspension.original,
            value: suspension.value,
            can_remove: suspension.can_remove,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(remote = "NewSuspension")]
struct NewSuspensionFields {
    authority: u8,
    by_matches: bool,
    total: u16,
}

#[derive(Deserialize, Serialize)]
struct NewSuspensionItem(#[serde(with = "NewSuspensionFields")] NewSuspension);

#[derive(Deserialize, Serialize)]
struct SquadItem {
    club_team: Option<u8>,
    morale: u8,
    fitness: Option<i16>,
    match_fitness: Option<i16>,
    shirt_number: Option<u8>,
    squad_status: Option<u8>,
    transfer_status: Option<u8>,
    asking_price: Option<i32>,
    injury: Option<InjuryItem>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
struct InjuryItem {
    kind: u8,
    full_days: i16,
    light_days: i16,
}

impl From<SquadState> for SquadItem {
    fn from(state: SquadState) -> Self {
        Self {
            club_team: state.club_team,
            morale: state.morale,
            fitness: state.fitness,
            match_fitness: state.match_fitness,
            shirt_number: state.shirt_number,
            squad_status: state.squad_status,
            transfer_status: state.transfer_status,
            asking_price: state.asking_price,
            injury: state.injury.map(|injury| InjuryItem {
                kind: injury.kind,
                full_days: injury.full_days,
                light_days: injury.light_days,
            }),
        }
    }
}

impl From<SquadItem> for SquadState {
    fn from(item: SquadItem) -> Self {
        Self {
            club_team: item.club_team,
            morale: item.morale,
            fitness: item.fitness,
            match_fitness: item.match_fitness,
            shirt_number: item.shirt_number,
            squad_status: item.squad_status,
            transfer_status: item.transfer_status,
            asking_price: item.asking_price,
            injury: item.injury.map(|injury| InjuryRecovery {
                kind: injury.kind,
                full_days: injury.full_days,
                light_days: injury.light_days,
            }),
        }
    }
}

#[derive(Serialize)]
struct TargetItem {
    id: i32,
    name: Option<String>,
    club: Option<String>,
}

impl From<PreferenceTarget> for TargetItem {
    fn from(target: PreferenceTarget) -> Self {
        Self {
            id: target.id,
            name: target.name,
            club: target.club,
        }
    }
}

#[derive(Serialize)]
struct PreferenceItem {
    creating: bool,
    in_batch: bool,
    original: [[Option<TargetItem>; 3]; 4],
    pending: Option<[[Option<TargetItem>; 3]; 4]>,
    editable: bool,
    current_club: Option<TargetItem>,
    manager: Option<TargetItem>,
}

impl From<Preferences> for PreferenceItem {
    fn from(preferences: Preferences) -> Self {
        let map = |lists: [[Option<PreferenceTarget>; 3]; 4]| {
            lists.map(|slots| slots.map(|target| target.map(Into::into)))
        };
        Self {
            creating: preferences.creating,
            in_batch: preferences.in_batch,
            original: map(preferences.original),
            pending: preferences.pending.map(map),
            editable: preferences.editable,
            current_club: preferences.current_club.map(Into::into),
            manager: preferences.manager.map(Into::into),
        }
    }
}

const ATTRIBUTE_GROUPS: [(&str, &str); 9] = [
    ("positions", "Posições e pés"),
    ("technical", "Técnicos"),
    ("mental", "Mentais"),
    ("physical", "Físicos"),
    ("goalkeeper", "Goleiro"),
    ("personality", "Personalidade"),
    ("hidden", "Ocultos"),
    ("reputation", "Reputação"),
    ("ability", "CA e PA"),
];

fn attribute_group_key(label: &'static str) -> &'static str {
    ATTRIBUTE_GROUPS
        .iter()
        .find_map(|&(key, name)| (name == label).then_some(key))
        .unwrap_or(label)
}

#[derive(Serialize)]
struct AttributeItem {
    key: &'static str,
    group: &'static str,
    original: i32,
    value: i32,
    raw: Option<i32>,
    original_raw: Option<i32>,
    minimum: i32,
    maximum: i32,
    edited: bool,
}

impl From<AttributeValue> for AttributeItem {
    fn from(value: AttributeValue) -> Self {
        Self {
            key: value.key,
            group: attribute_group_key(value.group),
            original: value.original,
            value: value.value,
            raw: value.raw,
            original_raw: value.original_raw,
            minimum: value.minimum,
            maximum: value.maximum,
            edited: value.edited,
        }
    }
}

#[derive(Deserialize)]
struct AttributeInput {
    key: String,
    value: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AttributeCopyInput {
    fields: BTreeMap<String, Option<i32>>,
    groups: Vec<String>,
    copy_ca: bool,
    copy_pa: bool,
    excluded: Vec<String>,
}

#[derive(Serialize)]
struct AttributeCopyItem {
    key: &'static str,
    group: &'static str,
    before: Option<i32>,
    source: i32,
    after: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileInput {
    concerns: Option<Vec<u8>>,
    retirement: Option<String>,
    ca: i16,
    pa: i16,
    names: [String; 3],
    birth_date: String,
    nationalities: [String; 2],
    international: Option<InternationalItem>,
    attributes: Vec<AttributeInput>,
    preferences: Option<PreferenceIds>,
    squad_state: Option<SquadItem>,
    suspensions: Option<Vec<(u16, u16)>>,
    new_suspension: Option<NewSuspensionItem>,
    contract: Option<ContractTermsItem>,
    trial_end: Option<String>,
    loan_end: Option<String>,
    #[serde(default)]
    loan_recall: bool,
    loan_wage_share: Option<i32>,
    loan_allow_cup_matches: Option<bool>,
    loan_allow_parent_matches: Option<bool>,
    new_loan: Option<NewLoanInput>,
    release_compensation: Option<i32>,
    transfer: Option<TransferInput>,
    scheduled_transfer: Option<ScheduledTransferInput>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewLoanInput {
    club_id: i32,
    end: String,
    wage_share: i32,
    #[serde(default)]
    allow_cup_matches: bool,
    #[serde(default)]
    allow_parent_matches: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TransferInput {
    #[serde(default)]
    kind: TransferKindItem,
    club_id: i32,
    date: String,
    fee: i32,
    conditions: Option<TransferConditionsItem>,
    exchange: Option<TransferExchangeInput>,
    wage: i32,
    contract_end: String,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
enum TransferKindItem {
    #[default]
    Transfer,
    FreeAgent,
    PreContract,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TransferExchangeInput {
    player_id: i32,
    wage: i32,
    contract_end: String,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct TransferConditionsItem {
    installments: i32,
    sell_on_percent: i32,
    league_bonus: i32,
    league_games: i32,
    international_bonus: i32,
    international_games: i32,
}

impl TransferInput {
    fn request(&self) -> TransferRequest<'_> {
        TransferRequest {
            kind: match self.kind {
                TransferKindItem::Transfer => TransferKind::Transfer,
                TransferKindItem::FreeAgent => TransferKind::FreeAgent,
                TransferKindItem::PreContract => TransferKind::PreContract,
            },
            club_id: self.club_id,
            date: &self.date,
            fee: self.fee,
            conditions: self.conditions.map(|terms| TransferConditions {
                installments: terms.installments,
                sell_on_percent: terms.sell_on_percent,
                league_bonus: terms.league_bonus,
                league_games: terms.league_games,
                international_bonus: terms.international_bonus,
                international_games: terms.international_games,
            }),
            exchange: self
                .exchange
                .as_ref()
                .map(|player| TransferExchangeRequest {
                    player_id: player.player_id,
                    wage: player.wage,
                    contract_end: &player.contract_end,
                }),
            wage: self.wage,
            contract_end: &self.contract_end,
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "action", content = "transfer", rename_all = "camelCase")]
enum ScheduledTransferInput {
    Keep,
    Update(TransferInput),
    Cancel,
}

#[derive(Serialize)]
struct IdentityItem {
    birth_date: Option<String>,
    nationalities: [String; 2],
}

#[derive(Deserialize, Serialize)]
#[serde(remote = "InternationalRecord")]
struct InternationalFields {
    caps: u8,
    goals: u8,
    #[serde(default)]
    primary_only: Option<bool>,
}

#[derive(Deserialize, Serialize)]
struct InternationalItem(#[serde(with = "InternationalFields")] InternationalRecord);

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
enum CallUpItem {
    Free,
    Selected { team: String, squad: &'static str },
}

#[derive(Serialize)]
struct CallUpEditor {
    current: i32,
    options: Vec<ClubItem>,
}

impl From<cm_save::CallUp<'_>> for CallUpItem {
    fn from(call_up: cm_save::CallUp<'_>) -> Self {
        use cm_save::{CallUp, NationalSquad};
        match call_up {
            CallUp::Free => Self::Free,
            CallUp::Selected { team, squad } => Self::Selected {
                team: team.to_owned(),
                squad: match squad {
                    NationalSquad::Senior => "senior",
                    NationalSquad::B => "b",
                    NationalSquad::Under21 => "under21",
                },
            },
        }
    }
}

impl From<Identity> for IdentityItem {
    fn from(identity: Identity) -> Self {
        Self {
            birth_date: identity.birth_date,
            nationalities: identity.nationalities,
        }
    }
}

impl PlayerProfile {
    fn from_player(save: &Session, player: &Player, include_all_attributes: bool) -> Self {
        let pending_squad = save.pending_squad_state(player);
        let (international, pending_international) = save.international(player);
        let ca_changed = save
            .pending(player)
            .is_some_and(|abilities| abilities.ca != player.abilities.ca);
        let mut item = PlayerItem::from_player(save, player);
        if include_all_attributes {
            item.age = save.player_age(player);
        }
        Self {
            item,
            club_id: save.prepared_player_club(player),
            playing_position: include_all_attributes.then(|| save.player_position(player).into()),
            names: save.names(player).map(str::to_owned),
            pending_names: save
                .pending_names(player)
                .map(|names| names.map(str::to_owned)),
            can_create_names: save
                .supports_new_names()
                .map(|can_create| player.editable && can_create),
            identity: save.identity(player).into(),
            pending_identity: save.pending_identity(player).map(Into::into),
            concerns: save.concerns(player),
            teammates: if include_all_attributes {
                save.teammates(player)
            } else {
                Vec::new()
            },
            retirement: save.retirement(player),
            original_retirement: save.original_retirement(player),
            can_edit_retirement: save.can_edit_retirement(player),
            academy_arrival: save.academy_arrival(player),
            international: InternationalItem(international),
            pending_international: pending_international.map(InternationalItem),
            call_up: if include_all_attributes {
                save.call_up(player).map(Into::into)
            } else {
                save.pending_call_up(player)
                    .and_then(|_| save.call_up(player))
                    .map(Into::into)
            },
            call_up_editor: if include_all_attributes {
                save.call_up_options(player)
                    .map(|teams| CallUpEditor {
                        current: save.current_call_up_id(player),
                        options: teams
                            .into_iter()
                            .map(|(id, name)| ClubItem {
                                id,
                                name: name.to_owned(),
                            })
                            .collect(),
                    })
                    .or_else(|| {
                        save.pending_call_up(player).map(|_| CallUpEditor {
                            current: save.current_call_up_id(player),
                            options: Vec::new(),
                        })
                    })
            } else {
                None
            },
            pending_call_up: save.pending_call_up(player).map(|(id, name)| ClubItem {
                id,
                name: name.unwrap_or_default().to_owned(),
            }),
            current_date: save.current_date(),
            has_country_catalog: save.has_country_catalog(),
            attributes: save
                .attributes(player)
                .filter(|field| {
                    include_all_attributes
                        || field.edited
                        || (ca_changed && field.original != field.value)
                })
                .map(Into::into)
                .collect(),
            preferences: save
                .preferences(player)
                .filter(|preferences| include_all_attributes || preferences.pending.is_some())
                .map(Into::into),
            squad_state: (include_all_attributes || pending_squad.is_some())
                .then(|| save.squad_state(player).into()),
            pending_squad_state: pending_squad.map(Into::into),
            quick_squad_batches: save
                .quick_squad_batches(player.id)
                .map(|(id, action, field, club)| QuickSquadBatchItem {
                    id,
                    action: action.key(),
                    field: field.review_key(),
                    club: club.map(|club| club.name.clone()).unwrap_or_default(),
                })
                .collect(),
            linked_club_team: save.can_move_between_linked_teams(player),
            can_add_injury: include_all_attributes && save.can_add_injury(player),
            suspensions: save
                .suspensions(player)
                .filter(|suspension| {
                    include_all_attributes || suspension.value != suspension.original
                })
                .map(Into::into)
                .collect(),
            suspension_authorities: if include_all_attributes {
                save.suspension_authorities(player)
            } else {
                Vec::new()
            },
            pending_new_suspension: save.pending_new_suspension(player).map(NewSuspensionItem),
            contract: save
                .contract_terms(player)
                .filter(|(_, pending, _)| include_all_attributes || pending.is_some())
                .map(|(original, pending, dates_editable)| ContractItem {
                    original: original.into(),
                    pending: pending.map(Into::into),
                    dates_editable,
                    duration_editable: save.can_change_contract_duration(player),
                }),
            contract_club: include_all_attributes
                .then(|| save.contract_club(player))
                .flatten()
                .map(str::to_owned),
            loan: save
                .loan_contract(player)
                .filter(|loan| {
                    include_all_attributes
                        || loan.pending_end.is_some()
                        || loan.pending_options != LoanOptions::default()
                })
                .map(Into::into),
            release: save
                .release_status(player)
                .filter(|(_, compensation)| include_all_attributes || compensation.is_some())
                .map(|(queued, pending_compensation)| ReleaseItem {
                    queued,
                    pending_compensation,
                }),
            future_transfer: (include_all_attributes
                || save.pending_scheduled_transfer(player).is_some())
            .then(|| save.future_transfer(player))
            .flatten()
            .map(Into::into),
            scheduled_transfer: {
                let pending = save.pending_scheduled_transfer(player);
                (pending.is_some()
                    || (include_all_attributes && save.can_cancel_scheduled_transfer(player)))
                .then(|| ScheduledTransferItem {
                    can_edit: include_all_attributes && save.can_edit_scheduled_transfer(player),
                    can_cancel: include_all_attributes
                        && save.can_cancel_scheduled_transfer(player),
                    cancelled: matches!(pending, Some(None)),
                    pending: pending.flatten().map(Into::into),
                })
            },
            pending_transfer: save.pending_transfer(player).map(Into::into),
            can_schedule_transfer: include_all_attributes && save.can_schedule_transfer(player),
            free_signing_date: include_all_attributes
                .then(|| save.free_signing_date(player))
                .flatten(),
            pre_contract_date: include_all_attributes
                .then(|| save.pre_contract_date(player))
                .flatten(),
            can_create_loan: include_all_attributes && save.can_create_loan(player),
            pending_new_loan: save.pending_new_loan(player).map(|loan| PendingLoanItem {
                club_id: loan.club_id,
                club: loan.club.to_owned(),
                end: loan.end,
                wage_share: loan.wage_share,
                allow_cup_matches: loan.allow_cup_matches,
                allow_parent_matches: loan.allow_parent_matches,
            }),
            has_career_history: include_all_attributes && save.has_career_history(player),
            career_history_changes: save
                .pending_career_history(player)
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct Page<T> {
    total: usize,
    items: Vec<T>,
}

impl PlayerItem {
    fn from_player(save: &Session, p: &Player) -> Self {
        Self {
            details: None,
            id: p.id,
            name: p.name.clone(),
            age: None,
            scout_rating: None,
            club: save
                .prepared_player_club(p)
                .and_then(|id| save.club(id))
                .map(|club| club.name.clone()),
            ca: p.abilities.ca,
            pa: p.abilities.pa,
            editable: p.editable,
            pending: save.pending(p).map(|value| AbilityItem {
                ca: value.ca,
                pa: value.pa,
            }),
            roster_destination: None,
            position: None,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum SaveErrorCode {
    Compressed,
    DestinationExists,
    Incomplete,
    AccessError,
    Invalid,
    Other,
}

#[derive(Serialize)]
struct SaveOperationError {
    code: SaveErrorCode,
    detail: String,
}

impl From<SaveError> for SaveOperationError {
    fn from(error: SaveError) -> Self {
        let code = match &error {
            SaveError::Compressed => SaveErrorCode::Compressed,
            SaveError::DestinationExists => SaveErrorCode::DestinationExists,
            SaveError::Io(error) if error.kind() == ErrorKind::UnexpectedEof => {
                SaveErrorCode::Incomplete
            }
            SaveError::Io(_) => SaveErrorCode::AccessError,
            SaveError::Invalid(_) | SaveError::InvalidField { .. } => SaveErrorCode::Invalid,
        };
        Self {
            code,
            detail: error.to_string(),
        }
    }
}

impl From<String> for SaveOperationError {
    fn from(detail: String) -> Self {
        Self {
            code: SaveErrorCode::Other,
            detail,
        }
    }
}

#[tauri::command]
async fn open_save(
    path: PathBuf,
    installation: Option<PathBuf>,
    editor: State<'_, Editor>,
) -> Result<SaveInfo, SaveOperationError> {
    let state = editor.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let save = Session::open_with_installation(&path, installation.as_deref())?;
        let result = SaveInfo {
            path: path.display().to_string(),
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            current_date: save.current_date(),
            managed_clubs: save
                .managed_clubs()
                .map(|club| ClubItem {
                    id: club.id,
                    name: club.name.clone(),
                })
                .collect(),
        };
        *state
            .lock()
            .map_err(|_| String::from("Reinicie o editor e abra o save novamente."))? = Some(save);
        Ok(result)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
fn find_clubs(
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubItem>, String> {
    editor.use_session(|save| {
        let page = save.clubs(&query, start, 50);
        Ok(Page {
            total: page.total,
            items: page
                .items
                .into_iter()
                .map(|club| ClubItem {
                    id: club.id,
                    name: club.name.clone(),
                })
                .collect(),
        })
    })
}

#[derive(Serialize)]
struct SaveSearchItem {
    id: i32,
    name: String,
    kind: &'static str,
    club: Option<String>,
}

#[tauri::command]
fn search_save(
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<SaveSearchItem>, String> {
    editor.use_session(|save| {
        let club_count = save.clubs(&query, 0, 0).total;
        let player_count = save.players(&query, None, 0, 0).total;
        let paired = club_count.min(player_count) * 2;
        let total = club_count + player_count;
        let club_offset = |index: usize| {
            index.min(paired).div_ceil(2)
                + if club_count > player_count {
                    index.saturating_sub(paired)
                } else {
                    0
                }
        };
        let start = start.min(total);
        let end = (start + 16).min(total);
        let club_start = club_offset(start);
        let clubs = save.clubs(&query, club_start, club_offset(end) - club_start);
        let player_start = start - club_start;
        let players = save.players(
            &query,
            None,
            player_start,
            end - club_offset(end) - player_start,
        );
        let mut clubs = clubs.items.into_iter();
        let mut players = players.items.into_iter();
        let items = (start..end)
            .filter_map(|index| {
                if club_offset(index + 1) > club_offset(index) {
                    clubs.next().map(|club| SaveSearchItem {
                        id: club.id,
                        name: club.name.clone(),
                        kind: "club",
                        club: None,
                    })
                } else {
                    players.next().map(|player| SaveSearchItem {
                        id: player.id,
                        name: player.name.clone(),
                        kind: "player",
                        club: save
                            .prepared_player_club(player)
                            .and_then(|id| save.club(id))
                            .map(|club| club.name.clone()),
                    })
                }
            })
            .collect();
        Ok(Page { items, total })
    })
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum QuickSquadActionInput {
    Fitness {
        minimum: i16,
    },
    Morale {
        minimum: i16,
    },
    Recover {
        match_fitness: bool,
    },
    Heal,
    Suspensions,
    Cash {
        credit: i32,
    },
    Abilities {
        ca: Option<i16>,
        pa: Option<i16>,
    },
    Attributes {
        technical: bool,
        mental: bool,
        physical: bool,
        goalkeeping: bool,
    },
    FullBack,
    Striker,
    CentreBack,
    DefensiveMidfielder,
    AttackingMidfielder,
    CentralMidfielder,
    Winger,
    WingBack,
    SecondStriker,
    Sweeper,
    WideMidfielder,
    Goalkeeper,
    RenewContracts {
        years: u8,
    },
}

#[derive(Serialize)]
struct QuickSquadPlanItem {
    id: u32,
    has_changes: bool,
    players: Vec<QuickSquadPlayerItem>,
    skipped: usize,
    already_staged: usize,
}

#[derive(Serialize)]
struct QuickSquadPlayerItem {
    id: i32,
    change_count: usize,
    name: String,
    suggestion: Option<QuickPresetFitItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    staff_role: Option<&'static str>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    staff_suggested: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    renewal: Option<QuickContractRenewalItem>,
    attributes: Vec<QuickSquadAttributeItem>,
}

#[derive(Serialize)]
struct QuickContractRenewalItem {
    before: String,
    after: String,
    wage: i32,
    suggested: bool,
}

#[derive(Serialize)]
struct QuickPresetFitItem {
    position: (&'static str, i32),
    sides: Vec<(&'static str, i32)>,
}

#[derive(Serialize)]
struct QuickSquadAttributeItem {
    key: &'static str,
    before: i32,
    after: i32,
}

#[derive(Serialize)]
struct QuickSquadBatchItem {
    id: u32,
    action: &'static str,
    field: String,
    club: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum QuickSuggestionSideInput {
    Both,
    Right,
    Left,
}

#[tauri::command]
fn plan_quick_squad(
    club: i32,
    squad: Option<u8>,
    action: QuickSquadActionInput,
    include_players: bool,
    suggestion_side: Option<QuickSuggestionSideInput>,
    editor: State<Editor>,
) -> Result<QuickSquadPlanItem, String> {
    editor.use_session(|save| {
        use QuickSquadActionInput as Input;
        let suggestion_side = match suggestion_side {
            Some(QuickSuggestionSideInput::Right) => QuickSuggestionSide::Right,
            Some(QuickSuggestionSideInput::Left) => QuickSuggestionSide::Left,
            Some(QuickSuggestionSideInput::Both) | None => QuickSuggestionSide::Both,
        };
        let action = match action {
            Input::Fitness { minimum } => QuickSquadAction::Fitness(minimum),
            Input::Morale { minimum } => QuickSquadAction::Morale(minimum),
            Input::Recover { match_fitness } => QuickSquadAction::Recover { match_fitness },
            Input::Heal => QuickSquadAction::Heal,
            Input::Suspensions => QuickSquadAction::ClearSuspensions,
            Input::Cash { credit } => QuickSquadAction::Cash(credit),
            Input::Abilities { ca, pa } => QuickSquadAction::Abilities { ca, pa },
            Input::Attributes {
                technical,
                mental,
                physical,
                goalkeeping,
            } => QuickSquadAction::Attributes {
                technical,
                mental,
                physical,
                goalkeeping,
            },
            Input::FullBack => QuickSquadAction::AttributePreset(QuickAttributePreset::FullBack),
            Input::Striker => QuickSquadAction::AttributePreset(QuickAttributePreset::Striker),
            Input::CentreBack => {
                QuickSquadAction::AttributePreset(QuickAttributePreset::CentreBack)
            }
            Input::DefensiveMidfielder => {
                QuickSquadAction::AttributePreset(QuickAttributePreset::DefensiveMidfielder)
            }
            Input::AttackingMidfielder => {
                QuickSquadAction::AttributePreset(QuickAttributePreset::AttackingMidfielder)
            }
            Input::CentralMidfielder => {
                QuickSquadAction::AttributePreset(QuickAttributePreset::CentralMidfielder)
            }
            Input::Winger => QuickSquadAction::AttributePreset(QuickAttributePreset::Winger),
            Input::WingBack => QuickSquadAction::AttributePreset(QuickAttributePreset::WingBack),
            Input::SecondStriker => {
                QuickSquadAction::AttributePreset(QuickAttributePreset::SecondStriker)
            }
            Input::Sweeper => QuickSquadAction::AttributePreset(QuickAttributePreset::Sweeper),
            Input::WideMidfielder => {
                QuickSquadAction::AttributePreset(QuickAttributePreset::WideMidfielder)
            }
            Input::Goalkeeper => {
                QuickSquadAction::AttributePreset(QuickAttributePreset::Goalkeeper)
            }
            Input::RenewContracts { years } => QuickSquadAction::RenewContracts { years },
        };
        let preview = save
            .preview_quick_action(club, squad, action)
            .map_err(|error| error.to_string())?;
        let mut players: Vec<QuickSquadPlayerItem> = Vec::new();
        if include_players {
            let show_attributes = matches!(action, QuickSquadAction::AttributePreset(_));
            for row in &preview.rows {
                // The core emits all rows for a player together, in roster order.
                if players
                    .last()
                    .is_none_or(|player| player.id != row.player_id)
                {
                    let player = save
                        .player(row.player_id)
                        .map_err(|error| error.to_string())?;
                    players.push(QuickSquadPlayerItem {
                        id: row.player_id,
                        change_count: 0,
                        name: player.name.clone(),
                        suggestion: match action {
                            QuickSquadAction::AttributePreset(preset) => save
                                .quick_attribute_preset_fit(player, preset, suggestion_side)
                                .map(|fit| QuickPresetFitItem {
                                    position: fit.position,
                                    sides: fit.sides,
                                }),
                            _ => None,
                        },
                        staff_role: None,
                        staff_suggested: false,
                        renewal: row
                            .renewal
                            .as_ref()
                            .map(|renewal| QuickContractRenewalItem {
                                before: renewal.before.clone(),
                                after: renewal.after.clone(),
                                wage: renewal.wage,
                                suggested: renewal.suggested,
                            }),
                        attributes: Vec::new(),
                    });
                }
                players.last_mut().unwrap().change_count += 1;
                if show_attributes && let Some(key) = row.field.attribute_key() {
                    players
                        .last_mut()
                        .unwrap()
                        .attributes
                        .push(QuickSquadAttributeItem {
                            key,
                            before: row.before,
                            after: row.after,
                        });
                }
            }
        }
        Ok(QuickSquadPlanItem {
            id: preview.id,
            has_changes: !preview.rows.is_empty() || preview.balance.is_some(),
            players,
            skipped: preview.skipped,
            already_staged: preview.already_staged,
        })
    })
}

#[derive(Serialize)]
struct QuickSquadChanges {
    players: Vec<PlayerProfile>,
    clubs: Vec<ClubChangeItem>,
}

impl QuickSquadChanges {
    fn from_session(save: &Session) -> Self {
        Self {
            players: save
                .changed_players()
                .map(|player| PlayerProfile::from_player(save, player, false))
                .collect(),
            clubs: save
                .club_changes()
                .into_iter()
                .map(ClubChangeItem)
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct RivalEffectItem {
    player: i32,
    name: String,
    field: &'static str,
    before: i32,
    after: i32,
    suggested: bool,
    dislikes: Option<[Option<(i32, Option<String>)>; 3]>,
}

#[derive(Serialize)]
struct RivalPreviewItem {
    id: u32,
    effects: Vec<RivalEffectItem>,
    balance: Option<(i32, i32)>,
    injury_slots: usize,
    skipped: usize,
    already_staged: usize,
}

#[tauri::command]
fn plan_destroy_rival(
    club: i32,
    balance: i32,
    editor: State<Editor>,
) -> Result<RivalPreviewItem, String> {
    use cm_save::QuickSquadField::{Fitness, Injury, Morale};
    editor.use_session(|save| {
        let plan = save
            .preview_quick_action(club, None, QuickSquadAction::DestroyRival { balance })
            .map_err(|error| error.to_string())?;
        let effects = plan
            .rows
            .iter()
            .map(|row| {
                let player = save
                    .player(row.player_id)
                    .map_err(|error| error.to_string())?;
                Ok(RivalEffectItem {
                    player: row.player_id,
                    name: player.name.clone(),
                    field: match row.field {
                        Fitness => "fitness",
                        Morale => "morale",
                        Injury => "injury",
                        _ => unreachable!(),
                    },
                    before: row.before,
                    after: row.after,
                    suggested: row.suggested,
                    dislikes: row.rival_dislikes.map(|slots| {
                        slots.map(|id| {
                            (id != -1).then(|| (id, save.club(id).map(|club| club.name.clone())))
                        })
                    }),
                })
            })
            .collect::<Result<_, String>>()?;
        Ok(RivalPreviewItem {
            id: plan.id,
            effects,
            balance: plan.balance,
            injury_slots: plan.injury_slots,
            skipped: plan.skipped,
            already_staged: plan.already_staged,
        })
    })
}

#[tauri::command]
fn stage_destroy_rival(
    id: u32,
    selected: Vec<usize>,
    cash: bool,
    slots: std::collections::BTreeMap<usize, usize>,
    editor: State<Editor>,
) -> Result<QuickSquadChanges, String> {
    editor.use_session(|save| {
        save.stage_destroy_rival(id, &selected, cash, &slots)
            .map_err(|error| error.to_string())?;
        Ok(QuickSquadChanges::from_session(save))
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum StaffImprovementInput {
    Outfield,
    Goalkeepers,
    Scouting,
    Physiotherapy,
}

#[tauri::command]
fn plan_quick_staff(
    club: i32,
    preset: StaffImprovementInput,
    minimum: u16,
    editor: State<Editor>,
) -> Result<QuickSquadPlanItem, String> {
    editor.use_session(|save| {
        let preset = match preset {
            StaffImprovementInput::Outfield => StaffImprovementPreset::Outfield,
            StaffImprovementInput::Goalkeepers => StaffImprovementPreset::Goalkeepers,
            StaffImprovementInput::Scouting => StaffImprovementPreset::Scouting,
            StaffImprovementInput::Physiotherapy => StaffImprovementPreset::Physiotherapy,
        };
        let preview = save
            .preview_staff_improvement(club, preset, minimum)
            .map_err(|error| error.to_string())?;
        Ok(QuickSquadPlanItem {
            id: preview.id,
            has_changes: !preview.members.is_empty(),
            skipped: 0,
            already_staged: 0,
            players: preview
                .members
                .into_iter()
                .map(|member| QuickSquadPlayerItem {
                    id: member.id,
                    name: member.name,
                    suggestion: None,
                    staff_role: Some(member.role),
                    staff_suggested: member.suggested,
                    change_count: member.attributes.len(),
                    renewal: None,
                    attributes: member
                        .attributes
                        .into_iter()
                        .map(|field| QuickSquadAttributeItem {
                            key: field.key,
                            before: i32::from(field.before),
                            after: i32::from(field.after),
                        })
                        .collect(),
                })
                .collect(),
        })
    })
}

#[tauri::command]
fn stage_quick_staff(
    id: u32,
    staff: Vec<i32>,
    editor: State<Editor>,
) -> Result<Vec<StaffAttributeChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_staff_improvement(id, &staff)
            .map_err(|error| error.to_string())?;
        Ok(save
            .staff_attribute_changes()
            .into_iter()
            .map(StaffAttributeChangeItem)
            .collect())
    })
}

#[tauri::command]
fn plan_quick_staff_renewal(
    club: i32,
    years: u8,
    editor: State<Editor>,
) -> Result<QuickSquadPlanItem, String> {
    editor.use_session(|save| {
        let preview = save
            .preview_staff_renewal(club, years)
            .map_err(|error| error.to_string())?;
        Ok(QuickSquadPlanItem {
            id: preview.id,
            has_changes: !preview.members.is_empty(),
            skipped: 0,
            already_staged: 0,
            players: preview
                .members
                .into_iter()
                .map(|member| QuickSquadPlayerItem {
                    id: member.id,
                    name: member.name,
                    suggestion: None,
                    staff_role: Some(member.role),
                    staff_suggested: false,
                    change_count: 1,
                    renewal: Some(QuickContractRenewalItem {
                        before: member.terms.before,
                        after: member.terms.after,
                        wage: member.terms.wage,
                        suggested: member.terms.suggested,
                    }),
                    attributes: Vec::new(),
                })
                .collect(),
        })
    })
}

#[tauri::command]
fn stage_quick_staff_renewal(
    id: u32,
    staff: Vec<i32>,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_staff_renewal(id, &staff)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn preview_player_transformation(
    player_id: i32,
    preset: TransformationPresetInput,
    reputation: bool,
    editor: State<Editor>,
) -> Result<PlayerTransformationPreviewItem, String> {
    let preset = match preset {
        TransformationPresetInput::WorldClass => cm_save::PlayerTransformation::WorldClass,
        TransformationPresetInput::Wonderkid => cm_save::PlayerTransformation::Wonderkid,
        TransformationPresetInput::MadeiraOriginal(options) => {
            cm_save::PlayerTransformation::MadeiraOriginal(options.into())
        }
        TransformationPresetInput::MadeiraPeak(options) => {
            cm_save::PlayerTransformation::MadeiraPeak(options.into())
        }
        TransformationPresetInput::SambaOriginal(options) => {
            cm_save::PlayerTransformation::SambaOriginal(options.into())
        }
        TransformationPresetInput::SambaPeak(options) => {
            cm_save::PlayerTransformation::SambaPeak(options.into())
        }
        TransformationPresetInput::SaviolaOriginal(options) => {
            cm_save::PlayerTransformation::SaviolaOriginal(options.into())
        }
        TransformationPresetInput::SaviolaPeak(options) => {
            cm_save::PlayerTransformation::SaviolaPeak(options.into())
        }
        TransformationPresetInput::AimarOriginal(options) => {
            cm_save::PlayerTransformation::AimarOriginal(options.into())
        }
        TransformationPresetInput::AimarPeak(options) => {
            cm_save::PlayerTransformation::AimarPeak(options.into())
        }
        TransformationPresetInput::KerrOriginal(options) => {
            cm_save::PlayerTransformation::KerrOriginal(options.into())
        }
        TransformationPresetInput::KerrPeak(options) => {
            cm_save::PlayerTransformation::KerrPeak(options.into())
        }
        TransformationPresetInput::BakirciogluOriginal(options) => {
            cm_save::PlayerTransformation::BakirciogluOriginal(options.into())
        }
        TransformationPresetInput::BakirciogluPeak(options) => {
            cm_save::PlayerTransformation::BakirciogluPeak(options.into())
        }
        TransformationPresetInput::KallstromOriginal(options) => {
            cm_save::PlayerTransformation::KallstromOriginal(options.into())
        }
        TransformationPresetInput::KallstromPeak(options) => {
            cm_save::PlayerTransformation::KallstromPeak(options.into())
        }
        TransformationPresetInput::WestOriginal(options) => {
            cm_save::PlayerTransformation::WestOriginal(options.into())
        }
        TransformationPresetInput::WestPeak(options) => {
            cm_save::PlayerTransformation::WestPeak(options.into())
        }
        TransformationPresetInput::SaidOriginal(options) => {
            cm_save::PlayerTransformation::SaidOriginal(options.into())
        }
        TransformationPresetInput::SaidPeak(options) => {
            cm_save::PlayerTransformation::SaidPeak(options.into())
        }
        TransformationPresetInput::FreyOriginal(options) => {
            cm_save::PlayerTransformation::FreyOriginal(options.into())
        }
        TransformationPresetInput::FreyPeak(options) => {
            cm_save::PlayerTransformation::FreyPeak(options.into())
        }
        TransformationPresetInput::ChiotisOriginal(options) => {
            cm_save::PlayerTransformation::ChiotisOriginal(options.into())
        }
        TransformationPresetInput::ChiotisPeak(options) => {
            cm_save::PlayerTransformation::ChiotisPeak(options.into())
        }
        TransformationPresetInput::TsigalkoOriginal(options) => {
            cm_save::PlayerTransformation::TsigalkoOriginal(options.into())
        }
        TransformationPresetInput::TsigalkoPeak(options) => {
            cm_save::PlayerTransformation::TsigalkoPeak(options.into())
        }
    };
    editor.use_session(|save| {
        let preview = save
            .preview_player_transformation(player_id, preset, reputation)
            .map_err(|error| error.to_string())?;
        let summary = preview.transformation.expect("transformation summary");
        Ok(PlayerTransformationPreviewItem {
            id: preview.id,
            has_changes: !preview.rows.is_empty(),
            legend_abilities: summary.legend_abilities,
            role: summary.role,
            ca: summary.ca,
            pa: summary.pa,
            scout: summary.scout,
            attributes: summary.attributes,
        })
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum TransformationPresetInput {
    WorldClass,
    Wonderkid,
    TsigalkoOriginal(LegendInput),
    TsigalkoPeak(LegendInput),
    MadeiraOriginal(LegendInput),
    MadeiraPeak(LegendInput),
    SambaOriginal(LegendInput),
    SambaPeak(LegendInput),
    SaviolaOriginal(LegendInput),
    SaviolaPeak(LegendInput),
    AimarOriginal(LegendInput),
    AimarPeak(LegendInput),
    KerrOriginal(LegendInput),
    KerrPeak(LegendInput),
    BakirciogluOriginal(LegendInput),
    BakirciogluPeak(LegendInput),
    KallstromOriginal(LegendInput),
    KallstromPeak(LegendInput),
    WestOriginal(LegendInput),
    WestPeak(LegendInput),
    SaidOriginal(LegendInput),
    SaidPeak(LegendInput),
    ChiotisOriginal(LegendInput),
    ChiotisPeak(LegendInput),
    FreyOriginal(LegendInput),
    FreyPeak(LegendInput),
}

#[derive(Deserialize)]
struct LegendInput {
    #[serde(default)]
    goalkeeping: bool,
    ca: bool,
    pa: bool,
    technical: bool,
    mental: bool,
    physical: bool,
    hidden: bool,
    positions: bool,
    feet: bool,
}

impl From<LegendInput> for cm_save::LegendOptions {
    fn from(input: LegendInput) -> Self {
        Self {
            ca: input.ca,
            pa: input.pa,
            technical: input.technical,
            goalkeeping: input.goalkeeping,
            mental: input.mental,
            physical: input.physical,
            hidden: input.hidden,
            positions: input.positions,
            feet: input.feet,
        }
    }
}

#[derive(Serialize)]
struct PlayerTransformationPreviewItem {
    legend_abilities: Option<(i16, i16)>,
    id: u32,
    has_changes: bool,
    role: &'static str,
    ca: (i16, i16),
    pa: (i16, i16),
    scout: (i32, i32),
    attributes: Vec<(&'static str, i32, i32)>,
}

#[tauri::command]
fn stage_quick_squad(
    id: u32,
    players: Option<Vec<i32>>,
    editor: State<Editor>,
) -> Result<QuickSquadChanges, String> {
    editor.use_session(|save| {
        save.stage_quick_selection(id, players.as_deref())
            .map_err(|error| error.to_string())?;
        Ok(QuickSquadChanges::from_session(save))
    })
}

#[tauri::command]
fn undo_quick_squad(id: u32, editor: State<Editor>) -> Result<QuickSquadChanges, String> {
    editor.use_session(|save| {
        save.undo_quick_squad(id)
            .map_err(|error| error.to_string())?;
        Ok(QuickSquadChanges::from_session(save))
    })
}

#[tauri::command]
fn find_competitions(
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, String> {
    editor.use_session(|save| {
        let page = save.find_competitions(&query, start);
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[derive(Serialize)]
#[serde(remote = "cm_save::CompetitionGame")]
struct CompetitionGameData {
    key: String,
    season: u16,
    phase: String,
    date: String,
    #[serde(with = "ClubOptionData")]
    home: cm_save::ClubOption,
    #[serde(with = "ClubOptionData")]
    away: cm_save::ClubOption,
    score: Option<[u8; 2]>,
    editable: bool,
    pending: bool,
}

#[derive(Serialize)]
struct CompetitionGameItem(#[serde(with = "CompetitionGameData")] cm_save::CompetitionGame);

#[derive(Serialize)]
struct StandingItem {
    id: i32,
    name: String,
    position: u16,
    played: u8,
    won: u8,
    drawn: u8,
    lost: u8,
    goals_for: u16,
    goals_against: u16,
    points: i16,
    deduction: i16,
    pending: bool,
}

#[derive(Serialize)]
struct MovementItem {
    upper: i32,
    upper_name: String,
    lower_name: String,
    upper_size: usize,
    direct: u8,
    playoff: u8,
    restore_only: Option<u8>,
    pending: bool,
}

#[derive(Serialize)]
struct CupEntriesItem {
    selected: [i32; 2],
    options: [Vec<ClubOptionItem>; 2],
    pending: bool,
}

#[derive(Serialize)]
struct AllocationItem {
    nation: i32,
    original: Option<u8>,
    country: String,
    seeded: Option<u8>,
    direct: u8,
    qualifying: u8,
    unconfirmed: u8,
}

#[derive(Serialize)]
struct QualificationItem {
    country: String,
    direct: ClubOptionItem,
    preliminary: ClubOptionItem,
    pending: bool,
}

#[derive(Serialize)]
struct CompetitionCalendar {
    standings_conflict: Option<String>,
    start: usize,
    state_entries: Option<[Vec<ClubOptionItem>; 3]>,
    state_pending: bool,
    allocations: Vec<AllocationItem>,
    uefa_repair: Option<(ClubOptionItem, bool)>,
    qualification_season: Option<i16>,
    qualification: Vec<QualificationItem>,
    ranking: Vec<u8>,
    ranking_pending: bool,
    final_standings: bool,
    entries: Option<CupEntriesItem>,
    movement: Option<MovementItem>,
    extra_promotion: Option<[ClubOptionItem; 3]>,
    extra_promotion_pending: bool,
    standings: Vec<StandingItem>,
    group_labels: Option<[&'static str; 2]>,
    groups: Option<[Vec<ClubOptionItem>; 2]>,
    phases: Vec<String>,
    clubs: usize,
    total: usize,
    games: Vec<CompetitionGameItem>,
}

#[derive(Serialize)]
struct ImpactStanding {
    id: i32,
    name: String,
    won: u8,
    goals_for: u16,
    goals_against: u16,
    points: i16,
    saved_points: i16,
}

#[derive(Serialize)]
struct LeagueImpactItem {
    name: String,
    standings: Vec<ImpactStanding>,
    ranking: [Vec<u8>; 2],
    promotion: Option<[u8; 2]>,
    playoffs: Option<u8>,
    relegation: Option<[u8; 2]>,
}

#[tauri::command]
async fn league_impacts(editor: State<'_, Editor>) -> Result<Vec<LeagueImpactItem>, String> {
    let editor = Editor(Arc::clone(&editor.0));
    tauri::async_runtime::spawn_blocking(move || {
        editor.use_session(|save| {
            let leagues = save.league_impacts().map_err(|error| error.to_string())?;
            Ok(leagues
                .into_iter()
                .map(|league| LeagueImpactItem {
                    name: league.name,
                    ranking: league.ranking,
                    promotion: league.promotion,
                    playoffs: league.playoffs,
                    relegation: league.relegation,
                    standings: league
                        .standings
                        .into_iter()
                        .map(|row| ImpactStanding {
                            id: row.id,
                            name: row.name,
                            won: row.won,
                            goals_for: row.goals_for,
                            goals_against: row.goals_against,
                            points: row.points,
                            saved_points: row.saved_points,
                        })
                        .collect(),
                })
                .collect())
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
fn competition_edit_target(
    club: i32,
    field: String,
    editor: State<Editor>,
) -> Result<ClubOptionItem, String> {
    editor.use_session(|save| {
        save.competition_edit_target(club, &field)
            .map(ClubOptionItem)
            .map_err(|error| error.to_string())
    })
}

#[tauri::command]
async fn competition_calendar(
    id: i32,
    phase: Option<String>,
    club_query: Option<String>,
    fixture_key: Option<String>,
    future: bool,
    start: usize,
    editor: State<'_, Editor>,
) -> Result<CompetitionCalendar, String> {
    let editor = Editor(Arc::clone(&editor.0));
    tauri::async_runtime::spawn_blocking(move || {
        editor.use_session(|save| {
            let calendar = save
                .filtered_competition_calendar(
                    id,
                    phase.as_deref(),
                    future,
                    start,
                    club_query.as_deref().unwrap_or_default(),
                    fixture_key.as_deref(),
                )
                .map_err(|error| error.to_string())?;
            Ok(CompetitionCalendar {
                start: calendar.start,
                state_entries: calendar.state_entries.map(|groups| {
                    groups.map(|clubs| clubs.into_iter().map(ClubOptionItem).collect())
                }),
                state_pending: calendar.state_pending,
                allocations: calendar
                    .allocations
                    .into_iter()
                    .map(|row| AllocationItem {
                        nation: row.nation,
                        original: row.original,
                        country: row.country,
                        seeded: row.seeded,
                        direct: row.direct,
                        qualifying: row.qualifying,
                        unconfirmed: row.unconfirmed,
                    })
                    .collect(),
                uefa_repair: calendar
                    .uefa_repair
                    .map(|(club, pending)| (ClubOptionItem(club), pending)),
                qualification_season: calendar.qualification_season,
                qualification: calendar
                    .qualification
                    .into_iter()
                    .map(|pair| QualificationItem {
                        country: pair.country,
                        direct: ClubOptionItem(pair.direct),
                        preliminary: ClubOptionItem(pair.preliminary),
                        pending: pair.pending,
                    })
                    .collect(),
                ranking: calendar.ranking,
                ranking_pending: calendar.ranking_pending,
                final_standings: calendar.final_standings,
                entries: calendar.entries.map(|r| CupEntriesItem {
                    selected: r.selected,
                    options: r
                        .options
                        .map(|pool| pool.into_iter().map(ClubOptionItem).collect()),
                    pending: r.pending,
                }),
                extra_promotion: calendar
                    .extra_promotion
                    .map(|clubs| clubs.map(ClubOptionItem)),
                extra_promotion_pending: calendar.extra_promotion_pending,
                movement: calendar.movement.map(|r| MovementItem {
                    upper: r.upper,
                    upper_name: r.upper_name,
                    lower_name: r.lower_name,
                    upper_size: r.upper_size,
                    direct: r.direct,
                    playoff: r.playoff,
                    restore_only: r.restore_only,
                    pending: r.pending,
                }),
                standings_conflict: calendar.standings_conflict,
                standings: calendar
                    .standings
                    .into_iter()
                    .map(|row| StandingItem {
                        id: row.id,
                        name: row.name,
                        position: row.position,
                        played: row.played,
                        won: row.won,
                        drawn: row.drawn,
                        lost: row.lost,
                        goals_for: row.goals_for,
                        goals_against: row.goals_against,
                        points: row.points,
                        deduction: row.deduction,
                        pending: row.pending,
                    })
                    .collect(),
                group_labels: calendar.group_labels,
                groups: calendar
                    .groups
                    .map(|pair| pair.map(|group| group.into_iter().map(ClubOptionItem).collect())),
                phases: calendar.phases,
                clubs: calendar.clubs,
                total: calendar.total,
                games: calendar
                    .games
                    .into_iter()
                    .map(CompetitionGameItem)
                    .collect(),
            })
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
fn stage_uefa_quota(
    competition: i32,
    donor: i32,
    recipient: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_uefa_quota(competition, donor, recipient)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_uefa_repair(
    competition: i32,
    entrant: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_uefa_repair(competition, entrant)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_qualification_swap(
    competition: i32,
    direct: i32,
    preliminary: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_qualification_swap(competition, direct, preliminary)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_state_entries(
    competition: i32,
    registrations: [Vec<i32>; 2],
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_state_entries(competition, registrations)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_cup_entries(
    competition: i32,
    selected: [i32; 2],
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_cup_entries(competition, selected)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_league_ranking(
    competition: i32,
    order: Vec<u8>,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_league_ranking(competition, order)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_extra_promotion(
    promoted: i32,
    relegated: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_extra_promotion(promoted, relegated)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_league_movement(
    upper: i32,
    direct: u8,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_league_movement(upper, direct)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_points_deduction(
    competition: i32,
    club: i32,
    deduction: i16,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_points_deduction(competition, club, deduction)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_fixture_date(
    competition: i32,
    key: String,
    home: i32,
    away: i32,
    target: String,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        save.stage_fixture_date(competition, &key, home, away, &target)
            .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn find_club_directory(
    query: String,
    country_id: Option<i32>,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubDirectoryItem>, String> {
    editor.use_session(|save| {
        let page = save.club_directory_in_country(&query, country_id, start, 50);
        Ok(Page {
            total: page.total,
            items: page
                .items
                .into_iter()
                .map(|entry| ClubDirectoryItem {
                    id: entry.club.id,
                    name: entry.club.name.clone(),
                    city: entry.city.map(str::to_owned),
                    country: entry.country.map(str::to_owned),
                    division: entry.division.map(str::to_owned),
                    show_id: entry.show_id,
                })
                .collect(),
        })
    })
}

#[tauri::command]
fn club_directory_countries(editor: State<Editor>) -> Result<Vec<ClubOptionItem>, String> {
    editor.use_session(|save| {
        Ok(save
            .club_directory_countries()
            .into_iter()
            .map(ClubOptionItem)
            .collect())
    })
}

#[tauri::command]
fn player_nationalities(editor: State<Editor>) -> Result<Vec<ClubOptionItem>, String> {
    editor.use_session(|save| {
        Ok(save
            .player_nationalities()
            .into_iter()
            .map(ClubOptionItem)
            .collect())
    })
}

#[tauri::command]
fn club_transfer_clauses(
    id: i32,
    start: usize,
    editor: State<Editor>,
) -> Result<Option<Page<ClubTransferClauseItem>>, String> {
    editor.use_session(|save| {
        Ok(save.club_transfer_clauses(id, start, 20).map(|page| Page {
            total: page.total,
            items: page
                .items
                .into_iter()
                .map(|clause| {
                    let receivable = clause.recipient.id == id;
                    let counterpart = if receivable {
                        clause.payer
                    } else {
                        Some(clause.recipient)
                    };
                    ClubTransferClauseItem {
                        id: clause.id,
                        player: clause.player,
                        counterpart: counterpart.map(|club| club.label),
                        receivable,
                        editable: clause.editable,
                        pending: clause.pending,
                        terms: clause.terms,
                        appearances: clause.appearances,
                        games_options: clause.games_options,
                    }
                })
                .collect(),
        }))
    })
}

#[tauri::command]
fn preview_club_transfer_budget_goal(
    id: i32,
    balance: String,
    editor: State<Editor>,
) -> Result<Option<(i32, String)>, String> {
    let Ok(balance) = balance.parse::<i64>() else {
        return Ok(None);
    };
    editor.use_session(|save| {
        save.club_transfer_budget_goal(id, balance)
            .map(|goal| goal.map(|(adjustment, budget)| (adjustment, budget.to_string())))
            .map_err(|error| error.to_string())
    })
}

#[derive(Serialize)]
struct ClubOverviewItem {
    players: usize,
    average_ca: Option<f64>,
    balance: Option<String>,
    weekly_wages: Option<i32>,
    estimated_budget: Option<i64>,
}

#[tauri::command]
fn club_overview(id: i32, editor: State<Editor>) -> Result<ClubOverviewItem, String> {
    editor.use_session(|save| {
        let summary = save.club_overview(id).map_err(|error| error.to_string())?;
        Ok(ClubOverviewItem {
            players: summary.players,
            average_ca: summary.average_ca,
            balance: summary.balance.map(|amount| amount.to_string()),
            weekly_wages: summary.weekly_wages,
            estimated_budget: summary.estimated_budget,
        })
    })
}

#[tauri::command]
fn club_profile(
    id: i32,
    installment_start: Option<usize>,
    installment: Option<u64>,
    editor: State<Editor>,
) -> Result<ClubProfileItem, String> {
    editor.use_session(|save| {
        let profile = save
            .club_profile_at(id, installment_start.unwrap_or_default(), installment)
            .map_err(|error| error.to_string())?;
        Ok(ClubProfileItem {
            id: profile.id,
            name: profile.name,
            fields: profile.fields.into_iter().map(ClubFieldItem).collect(),
            financial_news: profile
                .financial_news
                .into_iter()
                .map(ClubFinancialNewsItem)
                .collect(),
            installment_start: profile.installment_start,
            installment_total: profile.installment_total,
            installment_page_size: profile.installment_page_size,
            colours: profile.colours.into_iter().map(ClubOptionItem).collect(),
            ground: profile.ground.map(ClubOptionItem),
            ground_clubs: profile.ground_clubs,
            alternate_ground: profile.alternate_ground.map(ClubOptionItem),
            alternate_ground_clubs: profile.alternate_ground_clubs,
            linked_team: profile.linked_team.map(ClubOptionItem),
            linked_team_unresolved: profile.linked_team_unresolved,
            needs_club_name_catalog: profile.needs_club_name_catalog,
            staff: profile.staff.into_iter().map(ClubStaffRowItem).collect(),
            can_swap_manager: profile.can_swap_manager,
            board_goal_options: profile
                .board_goal_options
                .into_iter()
                .map(ClubOptionItem)
                .collect(),
            staff_role_options: profile
                .staff_role_options
                .into_iter()
                .map(ClubOptionItem)
                .collect(),
            can_hire_staff: profile.can_hire_staff,
            staff_role_members: profile
                .staff_role_members
                .into_iter()
                .map(ClubOptionItem)
                .collect(),
            staff_role_vacancies: profile
                .staff_role_vacancies
                .into_iter()
                .map(ClubOptionItem)
                .collect(),
            chairman_swap_options: profile
                .chairman_swap_options
                .into_iter()
                .map(ClubOptionItem)
                .collect(),
            division_swap_options: profile
                .division_swap_options
                .into_iter()
                .map(ClubOptionItem)
                .collect(),
            state_swap_options: profile
                .state_swap_options
                .into_iter()
                .map(ClubOptionItem)
                .collect(),
            last_division_options: profile
                .last_division_options
                .into_iter()
                .map(ClubOptionItem)
                .collect(),
            honour_add_year_max: profile.honour_add_year_max,
        })
    })
}

#[tauri::command]
fn detect_club_links(save_path: PathBuf, editor: State<Editor>) -> Result<Option<usize>, String> {
    editor.use_session(|save| Ok(save.detect_club_links(&save_path)))
}

#[tauri::command]
fn load_club_links(installation: PathBuf, editor: State<Editor>) -> Result<usize, String> {
    editor.use_session(|save| {
        save.load_club_links(&installation)
            .map_err(|error| error.to_string())
    })
}

#[tauri::command]
fn find_club_stadiums(
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, String> {
    editor.use_session(|save| {
        let page = save.club_stadiums(&query, start, 50);
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn find_club_cities(
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, String> {
    editor.use_session(|save| {
        let page = save.club_cities(&query, start, 50);
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn find_club_record_players(
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, String> {
    editor.use_session(|save| {
        let page = save.club_record_players(&query, start, 50);
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn find_club_manager_swaps(
    id: i32,
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, String> {
    editor.use_session(|save| {
        let page = save
            .find_club_manager_swaps(id, &query, start, 15)
            .map_err(|error| error.to_string())?;
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn club_honours(
    id: i32,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubHonourItem>, String> {
    editor.use_session(|save| {
        let page = save
            .club_honours(id, start, 20)
            .map_err(|error| error.to_string())?;
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubHonourItem).collect(),
        })
    })
}

#[tauri::command]
fn club_podium(owner: i32, id: usize, editor: State<Editor>) -> Result<ClubPodiumItem, String> {
    editor.use_session(|save| {
        let podium = save
            .club_podium(owner, id)
            .map_err(|error| error.to_string())?;
        Ok(ClubPodiumItem {
            year: podium.year,
            year_max: podium.year_max,
            competition: podium.competition,
            clubs: podium.clubs.map(ClubOptionItem),
            year_editable: podium.year_editable,
            can_remove: podium.can_remove,
        })
    })
}

#[tauri::command]
fn find_club_honour_competitions(
    owner: i32,
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, String> {
    editor.use_session(|save| {
        let page = save.club_honour_competitions(owner, &query, start, 50);
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn stage_new_club_podium(
    owner: i32,
    competition: i32,
    year: i16,
    clubs: [i32; 3],
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_new_club_podium(owner, competition, year, clubs)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_podium_removal(
    owner: i32,
    id: usize,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club_podium_removal(owner, id)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_podium(
    owner: i32,
    id: usize,
    year: i16,
    clubs: [i32; 3],
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club_podium(owner, id, year, clubs)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club(
    id: i32,
    fields: BTreeMap<String, String>,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club(id, &fields).map_err(ProfileError::from)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_rival_reciprocal(
    id: i32,
    field: String,
    other: i32,
    reciprocal: bool,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club_rival_reciprocal(id, &field, other, reciprocal)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_division_swap(
    id: i32,
    other: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club_division_swap(id, other)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_state_swap(
    id: i32,
    other: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club_state_swap(id, other)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_transfer_clause(
    id: i32,
    clause: u64,
    value: i32,
    games: Option<u8>,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club_transfer_clause_terms(id, clause, value, games)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_staff_role_swap(
    id: i32,
    coach: i32,
    first: Option<i32>,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        if let Some(first) = first {
            save.stage_club_staff_role_exchange(id, first, coach)?;
        } else {
            save.stage_club_staff_role_swap(id, coach)?;
        }
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_staff_role_move(
    id: i32,
    staff: i32,
    job: u8,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club_staff_role_move(id, staff, job)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum StaffSortColumn {
    Name,
    Role,
    Club,
}

#[derive(Deserialize)]
struct StaffSort {
    column: StaffSortColumn,
    descending: bool,
    portuguese: bool,
}

#[tauri::command]
fn find_staff(
    query: String,
    job: Option<u8>,
    club: Option<i32>,
    unattached: Option<bool>,
    start: usize,
    order: Option<StaffSort>,
    editor: State<Editor>,
) -> Result<Page<StaffDirectoryItem>, String> {
    editor.use_session(|save| {
        let order = order.map_or_else(StaffOrder::default, |sort| match sort.column {
            StaffSortColumn::Name if sort.descending => StaffOrder::NameDescending,
            StaffSortColumn::Name => StaffOrder::NameAscending,
            StaffSortColumn::Role => StaffOrder::Role {
                descending: sort.descending,
                portuguese: sort.portuguese,
            },
            StaffSortColumn::Club => StaffOrder::Club {
                descending: sort.descending,
            },
        });
        let page = save.find_staff(
            StaffSearch {
                query: &query,
                job,
                club,
                unattached,
                order,
            },
            start,
            50,
        );
        Ok(Page {
            total: page.total,
            items: page
                .items
                .into_iter()
                .map(StaffDirectoryItem::from)
                .collect(),
        })
    })
}

#[tauri::command]
fn staff_profile(id: i32, editor: State<Editor>) -> Result<StaffProfileData, ProfileError> {
    editor.use_session(|save| {
        let profile = save.staff_profile(id)?;
        Ok(StaffProfileData {
            person: profile.person.into(),
            contract: ClubStaffRowItem(profile.contract),
            attributes: profile
                .attributes
                .into_iter()
                .map(StaffAttributeItem)
                .collect(),
            pending_placement: profile.pending_placement.map(StaffDirectoryItem::from),
            actions: StaffActionsData {
                hire: profile.actions.hire,
                move_club: profile.actions.move_club,
                manager_swap: profile.actions.manager_swap,
                manager_appointment: profile.actions.manager_appointment,
                release: profile.actions.release,
                roles: profile
                    .actions
                    .roles
                    .into_iter()
                    .map(ClubOptionItem)
                    .collect(),
                colleagues: profile
                    .actions
                    .colleagues
                    .into_iter()
                    .map(ClubOptionItem)
                    .collect(),
            },
        })
    })
}

#[tauri::command]
fn stage_staff_profile(
    id: i32,
    fields: BTreeMap<String, String>,
    attributes: BTreeMap<String, u16>,
    editor: State<Editor>,
) -> Result<StaffProfileChanges, ProfileError> {
    editor.use_session(|save| {
        save.stage_staff_profile(id, &fields, &attributes)?;
        Ok(StaffProfileChanges {
            clubs: save
                .club_changes()
                .into_iter()
                .map(ClubChangeItem)
                .collect(),
            staff: save
                .staff_attribute_changes()
                .into_iter()
                .map(StaffAttributeChangeItem)
                .collect(),
        })
    })
}

#[tauri::command]
fn undo_staff_attribute(
    id: i32,
    key: String,
    editor: State<Editor>,
) -> Result<Vec<StaffAttributeChangeItem>, String> {
    editor.use_session(|save| {
        save.undo_staff_attribute(id, &key);
        Ok(save
            .staff_attribute_changes()
            .into_iter()
            .map(StaffAttributeChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_staff_release(
    staff: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_staff_release(staff)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn find_manager_appointment_clubs(
    id: i32,
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, ProfileError> {
    editor.use_session(|save| {
        let page = save.find_manager_appointment_clubs(id, &query, start, 15)?;
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn stage_manager_appointment(
    id: i32,
    staff: i32,
    wage: i32,
    end: String,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_manager_appointment(id, staff, wage, &end)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn find_national_manager_offers(
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, ProfileError> {
    editor.use_session(|save| {
        let page = save.find_national_manager_offers(&query, start, 15)?;
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn stage_national_manager_offer(
    id: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_national_manager_offer(id)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn find_staff_hiring_clubs(
    id: i32,
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, ProfileError> {
    editor.use_session(|save| {
        let page = save.find_staff_hiring_clubs(id, &query, start, 15)?;
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn find_staff_hires(
    id: i32,
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, String> {
    editor.use_session(|save| {
        let page = save
            .find_staff_hires(id, &query, start, 15)
            .map_err(|error| error.to_string())?;
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn stage_staff_hire(
    id: i32,
    staff: i32,
    wage: i32,
    end: String,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_staff_hire(id, staff, wage, &end)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn find_staff_club_destinations(
    id: i32,
    staff: i32,
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<ClubOptionItem>, String> {
    editor.use_session(|save| {
        let page = save
            .find_staff_club_destinations(id, staff, &query, start, 15)
            .map_err(|error| error.to_string())?;
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(ClubOptionItem).collect(),
        })
    })
}

#[tauri::command]
fn stage_staff_club_move(
    id: i32,
    target: i32,
    staff: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_staff_club_move(id, target, staff)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_chairman_swap(
    id: i32,
    director: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club_chairman_swap(id, director)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn stage_club_manager_swap(
    id: i32,
    other: i32,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, ProfileError> {
    editor.use_session(|save| {
        save.stage_club_manager_swap(id, other)?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[tauri::command]
fn undo_club_field(
    id: i32,
    field: String,
    ground: Option<i32>,
    honour: Option<usize>,
    editor: State<Editor>,
) -> Result<Vec<ClubChangeItem>, String> {
    editor.use_session(|save| {
        match honour {
            Some(record) => save.undo_club_podium(record),
            None => save.undo_club_field(id, &field, ground),
        }
        .map_err(|error| error.to_string())?;
        Ok(save
            .club_changes()
            .into_iter()
            .map(ClubChangeItem)
            .collect())
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum PlayerOrderItem {
    NameDesc,
    PositionAsc,
    PositionDesc,
    CaAsc,
    CaDesc,
    PaAsc,
    PaDesc,
    ScoutAsc,
    ScoutDesc,
    AgeAsc,
    AgeDesc,
}

#[derive(Serialize)]
struct AvailabilityIssue {
    id: i32,
    name: String,
    injury_days: Option<i16>,
    suspended: bool,
    unknown: bool,
}

#[derive(Serialize)]
struct SquadReport {
    issues: Vec<AvailabilityIssue>,
    squad_size: usize,
    average_age: Option<f64>,
    rows: Vec<RecruitmentDepthItem>,
}

#[derive(Serialize)]
struct DepthPlayer {
    role_rating: i32,
    side_rating: Option<i32>,
    other_positions: Vec<&'static str>,
    id: i32,
    name: String,
    ca: Option<i16>,
}

impl From<cm_save::DepthPlayer> for DepthPlayer {
    fn from(player: cm_save::DepthPlayer) -> Self {
        Self {
            role_rating: player.role_rating,
            side_rating: player.side_rating,
            other_positions: player.other_positions,
            id: player.id,
            name: player.name,
            ca: player.ca,
        }
    }
}

#[derive(Serialize)]
struct RecruitmentDepthItem {
    position: &'static str,
    slots: usize,
    starters: Vec<DepthPlayer>,
    backups: Vec<DepthPlayer>,
    alternative: Option<DepthPlayer>,
}

#[derive(Deserialize)]
struct RecruitmentFilters {
    tactical_slot: Option<String>,
    minimum_ca: Option<i16>,
    maximum_age: Option<i16>,
    role: Option<String>,
    side: Option<String>,
    show_potential: bool,
    #[serde(default)]
    interested_only: bool,
}

#[derive(Serialize)]
struct RecruitmentCandidateItem {
    id: i32,
    name: String,
    club: Option<String>,
    playing_position: PlayerPositionItem,
    age: Option<i16>,
    ca: i16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pa: Option<i16>,
    asking_price: i32,
    wage: Option<i32>,
}

#[derive(Serialize)]
struct RecruitmentMarketItem {
    limits: Option<RecruitmentLimitsItem>,
    bargains: Vec<RecruitmentCandidateItem>,
    free_agents: Vec<RecruitmentCandidateItem>,
    prospects: Vec<RecruitmentCandidateItem>,
    interest_available: bool,
    interest_incomplete: bool,
}

#[derive(Serialize)]
struct RecruitmentLimitsItem {
    maximum_fee: Option<i64>,
    weekly_wage: Option<i32>,
    squad_ability: Option<i16>,
}

impl From<RecruitmentCandidate<'_>> for RecruitmentCandidateItem {
    fn from(player: RecruitmentCandidate<'_>) -> Self {
        Self {
            id: player.id,
            name: player.name.into(),
            club: player.club.map(str::to_owned),
            playing_position: player.playing_position.into(),
            age: player.age,
            ca: player.ca,
            pa: player.pa,
            asking_price: player.asking_price,
            wage: player.wage,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum PlanSection {
    Development,
    Contracts,
    Advice,
}

#[derive(Serialize)]
struct PlanPage {
    start: usize,
    total: usize,
    #[serde(flatten)]
    content: PlanContent,
}

#[derive(Serialize)]
#[serde(tag = "section", rename_all = "camelCase")]
enum PlanContent {
    Development {
        retirements: [usize; 2],
        ages: [usize; 5],
        players: Vec<DevelopmentRow>,
    },
    Contracts {
        payroll: i64,
        top_three: i64,
        missing_wages: usize,
        savings: Option<i64>,
        missing_expiries: usize,
        expiring: Option<usize>,
        players: Vec<ContractRow>,
    },
    Advice {
        needs: Vec<SquadNeed>,
        players: Vec<AdviceRow>,
    },
}

#[derive(Serialize)]
struct DevelopmentRow {
    id: i32,
    name: String,
    age: Option<i16>,
    ca: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pa: Option<i16>,
    position: Option<&'static str>,
    starter: bool,
    underused: bool,
    prospect: bool,
    retirement: (&'static str, Option<String>),
    successor: Option<(i32, String)>,
}

#[derive(Serialize)]
struct ContractRow {
    id: i32,
    name: String,
    ca: Option<i16>,
    wage: Option<i32>,
    expiry: Option<String>,
    expiring: bool,
    clause_flags: [u8; 4],
    contract_kind: Option<&'static str>,
    release_fee: Option<i32>,
    loan_end: Option<String>,
    lent_out: bool,
    linked_team: Option<String>,
    surplus: bool,
}

#[derive(Serialize)]
struct InternalCandidate {
    id: i32,
    name: String,
    ca: i16,
    linked_team: Option<String>,
    loan_end: Option<String>,
}

#[derive(Serialize)]
struct SquadNeed {
    internal: Option<InternalCandidate>,
    position: &'static str,
    reason: &'static str,
    minimum_ca: Option<i16>,
    maximum_age: Option<i16>,
}

#[derive(Serialize)]
struct AdviceRow {
    id: i32,
    name: String,
    ca: Option<i16>,
    wage: Option<i32>,
    expiry: Option<String>,
    position: Option<&'static str>,
    underused: bool,
    surplus: bool,
}

#[tauri::command]
fn squad_plan(
    club: i32,
    formation: String,
    section: PlanSection,
    reveal: bool,
    start: usize,
    editor: State<Editor>,
) -> Result<PlanPage, String> {
    editor.use_session(|save| {
        let section = match section {
            PlanSection::Development => cm_save::PlanSection::Development,
            PlanSection::Contracts => cm_save::PlanSection::Contracts,
            PlanSection::Advice => cm_save::PlanSection::Advice,
        };
        let plan = save
            .squad_plan(club, &formation, section, reveal, start)
            .map_err(|error| error.to_string())?;
        let content = match section {
            cm_save::PlanSection::Development => PlanContent::Development {
                retirements: plan.retirements,
                ages: plan.ages,
                players: plan
                    .players
                    .into_iter()
                    .map(|p| DevelopmentRow {
                        id: p.id,
                        name: p.name,
                        age: p.age,
                        ca: p.ca,
                        pa: p.pa,
                        position: p.position,
                        starter: p.starter,
                        underused: p.underused,
                        prospect: p.prospect,
                        retirement: p.retirement,
                        successor: p.successor,
                    })
                    .collect(),
            },
            cm_save::PlanSection::Contracts => PlanContent::Contracts {
                payroll: plan.payroll,
                top_three: plan.top_three,
                missing_wages: plan.missing_wages,
                savings: plan.savings,
                missing_expiries: plan.missing_expiries,
                expiring: plan.expiring,
                players: plan
                    .players
                    .into_iter()
                    .map(|p| ContractRow {
                        id: p.id,
                        name: p.name,
                        ca: p.ca,
                        wage: p.wage,
                        expiry: p.expiry,
                        expiring: p.expiring,
                        release_fee: p.release_fee,
                        clause_flags: p.clause_flags,
                        contract_kind: p.contract_kind,
                        loan_end: p.loan_end,
                        lent_out: p.lent_out,
                        linked_team: p.linked_team,
                        surplus: p.surplus,
                    })
                    .collect(),
            },
            cm_save::PlanSection::Advice => PlanContent::Advice {
                needs: plan
                    .needs
                    .into_iter()
                    .map(|need| SquadNeed {
                        internal: need.internal.map(|candidate| InternalCandidate {
                            id: candidate.id,
                            name: candidate.name,
                            ca: candidate.ca,
                            linked_team: candidate.linked_team,
                            loan_end: candidate.loan_end,
                        }),
                        position: need.position,
                        reason: need.reason,
                        minimum_ca: need.minimum_ca,
                        maximum_age: need.maximum_age,
                    })
                    .collect(),
                players: plan
                    .players
                    .into_iter()
                    .map(|p| AdviceRow {
                        id: p.id,
                        name: p.name,
                        ca: p.ca,
                        wage: p.wage,
                        expiry: if p.expiring { p.expiry } else { None },
                        position: p.position,
                        underused: p.underused,
                        surplus: p.surplus,
                    })
                    .collect(),
            },
        };
        Ok(PlanPage {
            start: plan.start,
            total: plan.total,
            content,
        })
    })
}

#[tauri::command]
fn recruitment_depth(
    club: Option<i32>,
    formation: String,
    available_only: bool,
    editor: State<Editor>,
) -> Result<SquadReport, String> {
    editor.use_session(|save| {
        let depth = save
            .recruitment_depth(club, &formation, available_only)
            .map_err(|error| error.to_string())?;
        Ok(SquadReport {
            issues: depth
                .issues
                .into_iter()
                .map(|issue| AvailabilityIssue {
                    id: issue.id,
                    name: issue.name,
                    injury_days: issue.injury_days,
                    suspended: issue.suspended,
                    unknown: issue.unknown,
                })
                .collect(),
            squad_size: depth.squad_size,
            average_age: depth.average_age,
            rows: depth
                .rows
                .into_iter()
                .map(|row| RecruitmentDepthItem {
                    position: row.position,
                    slots: row.slots,
                    starters: row.starters.into_iter().map(Into::into).collect(),
                    backups: row.backups.into_iter().map(Into::into).collect(),
                    alternative: row.alternative.map(Into::into),
                })
                .collect(),
        })
    })
}

#[tauri::command]
async fn recruitment_opportunities(
    filters: RecruitmentFilters,
    editor: State<'_, Editor>,
) -> Result<RecruitmentMarketItem, String> {
    let editor = Editor(Arc::clone(&editor.0));
    tauri::async_runtime::spawn_blocking(move || {
        editor.use_session(|save| {
            let selection = RecruitmentSelection {
                tactical_slot: filters.tactical_slot.as_deref(),
                minimum_ca: filters.minimum_ca,
                maximum_age: filters.maximum_age,
                club: save.managed_clubs().next().map(|club| club.id),
                role: filters.role.as_deref(),
                side: filters.side.as_deref(),
                show_potential: filters.show_potential,
            };
            let market = save
                .recruitment_market_with_interest(selection, filters.interested_only)
                .map_err(|error| error.to_string())?;
            let limits = market.limits.map(|limits| RecruitmentLimitsItem {
                maximum_fee: limits.maximum_fee,
                weekly_wage: limits.weekly_wage,
                squad_ability: limits.squad_ability,
            });
            Ok(RecruitmentMarketItem {
                limits,
                bargains: market.bargains.into_iter().map(Into::into).collect(),
                free_agents: market.free_agents.into_iter().map(Into::into).collect(),
                prospects: market.prospects.into_iter().map(Into::into).collect(),
                interest_available: market.interest_available,
                interest_incomplete: market.interest_incomplete,
            })
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum PlayerAffiliationItem {
    AtClub,
    WithoutClub,
    OnLoan,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlayerFiltersItem {
    #[serde(default)]
    roles: Vec<String>,
    #[serde(default)]
    sides: Vec<String>,
    nationality: Option<i32>,
    age_min: Option<i16>,
    age_max: Option<i16>,
    ca_min: Option<i16>,
    ca_max: Option<i16>,
    pa_min: Option<i16>,
    pa_max: Option<i16>,
    retirement: Option<String>,
    affiliation: Option<PlayerAffiliationItem>,
    contract_kind: Option<String>,
    contract_hours: Option<String>,
    agreement: Option<String>,
    squad_status: Option<u8>,
    transfer_status: Option<u8>,
    #[serde(default)]
    clauses: [u8; 4],
    wage_min: Option<i32>,
    wage_max: Option<i32>,
    release_fee_min: Option<i32>,
    release_fee_max: Option<i32>,
    asking_price_min: Option<i32>,
    asking_price_max: Option<i32>,
    #[serde(default)]
    stat_ranges: BTreeMap<String, (Option<i32>, Option<i32>)>,
}

#[tauri::command]
fn player_filter_fields() -> Vec<(&'static str, &'static str, i32, i32)> {
    player_search_fields()
        .map(|field| (field.key, field.group, field.min, field.max))
        .collect()
}

#[derive(Serialize)]
struct PreferenceReport {
    candidates: usize,
    total: usize,
    items: Vec<PreferenceFinding>,
}

#[derive(Serialize)]
struct PreferenceFinding {
    can_create: bool,
    in_batch: bool,
    player: Option<i32>,
    staff: i32,
    name: String,
    club: Option<String>,
    reference: i32,
    issue: &'static str,
}

#[tauri::command]
fn preference_integrity(
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Option<PreferenceReport>, String> {
    use cm_save::PreferenceIssue;
    editor.use_session(|save| {
        Ok(save
            .preference_integrity(&query, start, 50)
            .map(|page| PreferenceReport {
                candidates: save.preference_batch_candidates(),
                total: page.total,
                items: page
                    .items
                    .into_iter()
                    .map(|row| PreferenceFinding {
                        can_create: row.can_create,
                        in_batch: row.in_batch,
                        player: row.player,
                        staff: row.staff,
                        name: row.name.to_owned(),
                        club: row.club.map(str::to_owned),
                        reference: row.reference,
                        issue: match row.issue {
                            PreferenceIssue::Missing => "missing",
                            PreferenceIssue::Unknown => "unknown",
                            PreferenceIssue::Duplicate => "duplicate",
                            PreferenceIssue::Shared => "shared",
                        },
                    })
                    .collect(),
            }))
    })
}

#[tauri::command]
fn set_preference_batch(enabled: bool, editor: State<Editor>) -> Result<usize, String> {
    editor.use_session(|save| {
        if enabled {
            Ok(save.stage_preference_batch())
        } else {
            save.undo_preference_batch();
            Ok(0)
        }
    })
}

#[tauri::command]
fn find_players(
    query: String,
    club_id: Option<i32>,
    squad: Option<u8>,
    order: Option<PlayerOrderItem>,
    include_position: Option<bool>,
    include_details: Option<bool>,
    filters: Option<PlayerFiltersItem>,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<PlayerItem>, String> {
    editor.use_session(|save| {
        if squad.is_some_and(|team| club_id.is_none() || !matches!(team, 1 | 2)) {
            return Err("Selecione uma equipe do clube.".into());
        }
        let order = order.map(|order| match order {
            PlayerOrderItem::NameDesc => PlayerOrder::NameDescending,
            PlayerOrderItem::PositionAsc => PlayerOrder::PositionAscending,
            PlayerOrderItem::PositionDesc => PlayerOrder::PositionDescending,
            PlayerOrderItem::CaAsc => PlayerOrder::CurrentAscending,
            PlayerOrderItem::CaDesc => PlayerOrder::CurrentDescending,
            PlayerOrderItem::PaAsc => PlayerOrder::PotentialAscending,
            PlayerOrderItem::PaDesc => PlayerOrder::PotentialDescending,
            PlayerOrderItem::ScoutAsc => PlayerOrder::ScoutRatingAscending,
            PlayerOrderItem::ScoutDesc => PlayerOrder::ScoutRatingDescending,
            PlayerOrderItem::AgeAsc => PlayerOrder::AgeAscending,
            PlayerOrderItem::AgeDesc => PlayerOrder::AgeDescending,
        });
        let directory = filters.is_some();
        let page = if let Some(filters) = filters {
            let stat_ranges: Vec<_> = filters
                .stat_ranges
                .iter()
                .map(|(key, &bounds)| PlayerStatRange { key, bounds })
                .collect();
            save.filter_players(
                &query,
                club_id,
                order,
                PlayerFilters {
                    roles: &filters.roles.iter().map(String::as_str).collect::<Vec<_>>(),
                    sides: &filters.sides.iter().map(String::as_str).collect::<Vec<_>>(),
                    nationality: filters.nationality,
                    age: (filters.age_min, filters.age_max),
                    ca: (filters.ca_min, filters.ca_max),
                    pa: (filters.pa_min, filters.pa_max),
                    retirement: filters.retirement.as_deref(),
                    affiliation: filters.affiliation.map(|affiliation| match affiliation {
                        PlayerAffiliationItem::AtClub => PlayerAffiliation::AtClub,
                        PlayerAffiliationItem::WithoutClub => PlayerAffiliation::WithoutClub,
                        PlayerAffiliationItem::OnLoan => PlayerAffiliation::OnLoan,
                    }),
                    contract: PlayerContractFilters {
                        kind: filters.contract_kind.as_deref(),
                        hours: filters.contract_hours.as_deref(),
                        agreement: filters.agreement.as_deref(),
                        squad_status: filters.squad_status,
                        transfer_status: filters.transfer_status,
                        clauses: filters.clauses,
                        wage: (filters.wage_min, filters.wage_max),
                        release_fee: (filters.release_fee_min, filters.release_fee_max),
                        asking_price: (filters.asking_price_min, filters.asking_price_max),
                    },
                    stat_ranges: &stat_ranges,
                },
                start,
                50,
            )
        } else {
            save.find_players(&query, club_id, squad, order, start, 50)
        };
        Ok(Page {
            total: page.total,
            items: page
                .items
                .into_iter()
                .map(|player| {
                    let mut item = PlayerItem::from_player(save, player);
                    if include_details == Some(true) {
                        let identity = save
                            .pending_identity(player)
                            .unwrap_or_else(|| save.identity(player));
                        let state = save
                            .pending_squad_state(player)
                            .unwrap_or_else(|| save.squad_state(player));
                        let contract = save
                            .contract_terms(player)
                            .map(|(terms, pending, _)| pending.unwrap_or(terms));
                        let [nationality, _] = identity.nationalities;
                        item.details = Some(PlayerListDetails {
                            nationality,
                            wage: contract.as_ref().map(|terms| terms.wage),
                            expires: contract.and_then(|terms| terms.ends_on),
                            price: state.asking_price,
                            fitness: state.fitness,
                            morale: state.morale,
                        });
                    }
                    if directory || club_id.is_some() {
                        item.age = save.player_age(player);
                        item.scout_rating = Some(save.player_scout_rating(player));
                    }
                    if directory {
                        item.club = save
                            .player_directory_club(player)
                            .and_then(|id| save.club(id))
                            .map(|club| club.name.clone());
                    } else if club_id.is_some() {
                        item.roster_destination = save.roster_team_destination(player);
                    }
                    if include_position == Some(true) {
                        item.position = Some(save.player_position(player).into());
                    }
                    item
                })
                .collect(),
        })
    })
}

#[tauri::command]
fn find_transfer_exchange_players(
    target_id: i32,
    buyer_id: i32,
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<PlayerItem>, String> {
    editor.use_session(|save| {
        let page = save.transfer_exchange_players(target_id, buyer_id, &query, start, 50);
        Ok(Page {
            total: page.total,
            items: page
                .items
                .into_iter()
                .map(|p| PlayerItem::from_player(save, p))
                .collect(),
        })
    })
}

#[tauri::command]
fn player(id: i32, editor: State<Editor>) -> Result<PlayerProfile, String> {
    editor.use_session(|save| {
        let p = save.player(id).map_err(|e| e.to_string())?;
        Ok(PlayerProfile::from_player(save, p, true))
    })
}

#[tauri::command]
fn preview_attribute_copy(
    destination: i32,
    source: i32,
    draft: AttributeCopyInput,
    editor: State<Editor>,
) -> Result<Vec<AttributeCopyItem>, String> {
    editor.use_session(|save| {
        let rows = save
            .preview_attribute_copy(
                destination,
                source,
                &AttributeCopyDraft {
                    fields: draft.fields,
                    groups: draft
                        .groups
                        .iter()
                        .filter_map(|group| {
                            ATTRIBUTE_GROUPS
                                .iter()
                                .find_map(|&(key, name)| (key == group).then(|| name.to_owned()))
                        })
                        .collect(),
                    copy_ca: draft.copy_ca,
                    copy_pa: draft.copy_pa,
                    excluded: draft.excluded,
                },
            )
            .map_err(|error| error.to_string())?;
        Ok(rows
            .into_iter()
            .map(|row| AttributeCopyItem {
                key: row.key,
                group: attribute_group_key(row.group),
                before: row.before,
                source: row.source,
                after: row.after,
            })
            .collect())
    })
}

#[tauri::command]
fn player_history(
    id: i32,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<CareerRowItem>, String> {
    editor.use_session(|save| {
        let player = save.player(id).map_err(|e| e.to_string())?;
        let page = save.career_history(player, start, 12);
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(Into::into).collect(),
        })
    })
}

#[tauri::command]
fn stage_career_history(
    id: i32,
    changes: Vec<(u32, CareerCounts)>,
    editor: State<Editor>,
) -> Result<Vec<PlayerProfile>, String> {
    editor.use_session(|save| {
        let changes: Vec<_> = changes
            .into_iter()
            .map(|(row, stats)| (row, stats.0))
            .collect();
        save.stage_career_history(id, &changes)
            .map_err(|e| e.to_string())?;
        Ok(save
            .changed_players()
            .map(|player| PlayerProfile::from_player(save, player, false))
            .collect())
    })
}

#[tauri::command]
fn stage_roster_team_move(
    id: i32,
    club: i32,
    destination: u8,
    editor: State<Editor>,
) -> Result<Vec<PlayerProfile>, String> {
    editor.use_session(|save| {
        save.stage_roster_team_move(id, club, destination)
            .map_err(|error| error.to_string())?;
        Ok(save
            .changed_players()
            .map(|player| PlayerProfile::from_player(save, player, false))
            .collect())
    })
}

#[tauri::command]
fn clear_squad_concerns(club: i32, editor: State<Editor>) -> Result<Vec<PlayerProfile>, String> {
    editor.use_session(|save| {
        save.clear_squad_concerns(club)
            .map_err(|error| error.to_string())?;
        Ok(save
            .changed_players()
            .map(|player| PlayerProfile::from_player(save, player, false))
            .collect())
    })
}

#[tauri::command]
fn stage_squad_retirement(
    club: i32,
    years: u8,
    editor: State<Editor>,
) -> Result<Vec<PlayerProfile>, String> {
    editor.use_session(|save| {
        save.stage_squad_retirement(club, years)
            .map_err(|error| error.to_string())?;
        Ok(save
            .changed_players()
            .map(|player| PlayerProfile::from_player(save, player, false))
            .collect())
    })
}

#[tauri::command]
fn stage_call_up(id: i32, team: i32, editor: State<Editor>) -> Result<Vec<PlayerProfile>, String> {
    editor.use_session(|save| {
        save.stage_call_up(id, team)
            .map_err(|error| error.to_string())?;
        Ok(save
            .changed_players()
            .map(|p| PlayerProfile::from_player(save, p, false))
            .collect())
    })
}

#[tauri::command]
fn find_names(
    field: usize,
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<String>, String> {
    editor.use_session(|save| {
        let page = save
            .name_matches(field, &query, start, 15)
            .map_err(|e| e.to_string())?;
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(str::to_owned).collect(),
        })
    })
}

#[tauri::command]
fn find_countries(
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<String>, String> {
    editor.use_session(|save| {
        let page = save.country_matches(&query, start, 30);
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(str::to_owned).collect(),
        })
    })
}

#[tauri::command]
fn find_preference_targets(
    list: usize,
    query: String,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<TargetItem>, String> {
    editor.use_session(|save| {
        let page = save
            .preference_options(list, &query, start, 15)
            .map_err(|e| e.to_string())?;
        Ok(Page {
            total: page.total,
            items: page.items.into_iter().map(Into::into).collect(),
        })
    })
}

#[derive(Serialize)]
struct ProfileError {
    field: Option<String>,
    message: String,
}

impl From<String> for ProfileError {
    fn from(message: String) -> Self {
        Self {
            field: None,
            message,
        }
    }
}

impl From<cm_save::Error> for ProfileError {
    fn from(error: cm_save::Error) -> Self {
        Self {
            field: error.field().map(str::to_owned),
            message: error.to_string(),
        }
    }
}

#[tauri::command]
fn stage_player(
    id: i32,
    profile: ProfileInput,
    editor: State<Editor>,
) -> Result<Vec<PlayerProfile>, ProfileError> {
    editor.use_session(|save| {
        let attributes: Vec<_> = profile
            .attributes
            .iter()
            .map(|field| (field.key.as_str(), field.value))
            .collect();
        let input = ProfileEdit {
            abilities: Abilities {
                ca: profile.ca,
                pa: profile.pa,
            },
            names: profile.names.each_ref().map(String::as_str),
            birth_date: &profile.birth_date,
            nationalities: profile.nationalities.each_ref().map(String::as_str),
            international: profile.international.map(|record| record.0),
            attributes: &attributes,
            preferences: profile.preferences,
            squad_state: profile.squad_state.map(Into::into),
            suspensions: profile.suspensions.as_deref(),
            new_suspension: profile.new_suspension.map(|item| item.0),
            contract: profile.contract.map(Into::into),
            trial_end: profile.trial_end.as_deref(),
            loan_end: profile.loan_end.as_deref(),
            loan_recall: profile.loan_recall,
            loan_options: LoanOptions {
                wage_share: profile.loan_wage_share,
                allow_cup_matches: profile.loan_allow_cup_matches,
                allow_parent_matches: profile.loan_allow_parent_matches,
            },
            new_loan: profile.new_loan.as_ref().map(|loan| NewLoanRequest {
                club_id: loan.club_id,
                end: &loan.end,
                wage_share: loan.wage_share,
                allow_cup_matches: loan.allow_cup_matches,
                allow_parent_matches: loan.allow_parent_matches,
            }),
            release_compensation: profile.release_compensation,
            transfer: profile.transfer.as_ref().map(TransferInput::request),
        };
        let scheduled = profile
            .scheduled_transfer
            .as_ref()
            .map(|scheduled| match scheduled {
                ScheduledTransferInput::Keep => ScheduledTransferRequest::Keep,
                ScheduledTransferInput::Update(transfer) => {
                    ScheduledTransferRequest::Update(transfer.request())
                }
                ScheduledTransferInput::Cancel => ScheduledTransferRequest::Cancel,
            });
        save.stage_player_profile_with_options(
            id,
            input,
            scheduled,
            profile.retirement.as_deref(),
            profile.concerns.as_deref(),
        )?;
        Ok(save
            .changed_players()
            .map(|player| PlayerProfile::from_player(save, player, false))
            .collect())
    })
}

#[tauri::command]
fn undo_field(id: i32, field: String, editor: State<Editor>) -> Result<Vec<PlayerProfile>, String> {
    editor.use_session(|save| {
        save.undo_field(id, &field)
            .map_err(|error| error.to_string())?;
        Ok(save
            .changed_players()
            .map(|p| PlayerProfile::from_player(save, p, false))
            .collect())
    })
}

#[tauri::command]
fn discard_changes(editor: State<Editor>) -> Result<(), String> {
    editor.use_session(|save| {
        save.discard();
        Ok(())
    })
}

#[tauri::command]
async fn export_save(
    path: PathBuf,
    editor: State<'_, Editor>,
    exported: State<'_, ExportedCopy>,
) -> Result<(), SaveOperationError> {
    let state = Editor(editor.0.clone());
    let exported = exported.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut last = exported.lock().map_err(|error| error.to_string())?;
        state.use_session(|save| save.export(&path).map_err(SaveOperationError::from))?;
        *last = Some(path);
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn show_exported_copy_in_folder(exported: State<'_, ExportedCopy>) -> Result<(), ()> {
    let exported = exported.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let path = exported.lock().map_err(|_| ())?.clone().ok_or(())?;
        select_exported_file(&path)
    })
    .await
    .map_err(|_| ())?
}

#[cfg(windows)]
fn select_exported_file(path: &std::path::Path) -> Result<(), ()> {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize},
        UI::Shell::{SHOpenFolderAndSelectItems, SHParseDisplayName},
    };

    let path = std::path::absolute(path).map_err(|_| ())?;
    if !path.is_file() {
        return Err(());
    }
    let target: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // O Shell recebe um caminho terminado em NUL. O PIDL e a inicialização COM
    // são liberados no mesmo thread, inclusive se a seleção falhar.
    unsafe {
        if CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) < 0 {
            return Err(());
        }
        let mut item = null_mut();
        let parsed = SHParseDisplayName(target.as_ptr(), null_mut(), &mut item, 0, null_mut());
        let selected =
            parsed >= 0 && !item.is_null() && SHOpenFolderAndSelectItems(item, 0, null(), 0) >= 0;
        CoTaskMemFree(item.cast());
        CoUninitialize();
        selected.then_some(()).ok_or(())
    }
}

#[cfg(not(windows))]
fn select_exported_file(_: &std::path::Path) -> Result<(), ()> {
    Err(())
}

fn main() {
    tauri::Builder::default()
        .manage(Editor::default())
        .manage(ExportedCopy::default())
        .manage(updates::AppUpdate::default())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if app.config().plugins.0.contains_key("updater") {
                app.handle()
                    .plugin(tauri_plugin_updater::Builder::new().build())?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            updates::check_app_update,
            updates::download_app_update,
            updates::install_app_update,
            updates::open_project_link,
            open_save,
            search_save,
            plan_quick_squad,
            plan_quick_staff,
            stage_quick_staff,
            plan_quick_staff_renewal,
            stage_quick_staff_renewal,
            preview_player_transformation,
            stage_quick_squad,
            plan_destroy_rival,
            stage_destroy_rival,
            undo_quick_squad,
            read_game_currency,
            find_clubs,
            find_club_directory,
            find_competitions,
            competition_calendar,
            competition_edit_target,
            league_impacts,
            stage_fixture_date,
            stage_uefa_quota,
            stage_uefa_repair,
            stage_qualification_swap,
            stage_state_entries,
            stage_cup_entries,
            stage_league_ranking,
            stage_league_movement,
            stage_extra_promotion,
            stage_points_deduction,
            club_directory_countries,
            player_nationalities,
            player_filter_fields,
            club_overview,
            club_profile,
            preview_club_transfer_budget_goal,
            club_transfer_clauses,
            load_club_links,
            detect_club_links,
            find_club_stadiums,
            find_club_cities,
            find_club_record_players,
            find_club_manager_swaps,
            club_honours,
            club_podium,
            stage_club_podium,
            stage_club_podium_removal,
            find_club_honour_competitions,
            stage_new_club_podium,
            stage_club,
            undo_club_field,
            stage_club_rival_reciprocal,
            stage_club_division_swap,
            stage_club_state_swap,
            stage_club_staff_role_swap,
            stage_club_staff_role_move,
            stage_staff_club_move,
            find_staff_club_destinations,
            find_staff,
            staff_profile,
            stage_staff_profile,
            undo_staff_attribute,
            stage_staff_release,
            find_staff_hiring_clubs,
            find_manager_appointment_clubs,
            stage_manager_appointment,
            find_national_manager_offers,
            stage_national_manager_offer,
            find_staff_hires,
            stage_staff_hire,
            stage_club_chairman_swap,
            stage_club_transfer_clause,
            stage_club_manager_swap,
            preference_integrity,
            set_preference_batch,
            find_players,
            recruitment_depth,
            squad_plan,
            recruitment_opportunities,
            find_transfer_exchange_players,
            player,
            preview_attribute_copy,
            player_history,
            stage_career_history,
            stage_call_up,
            stage_roster_team_move,
            find_names,
            find_countries,
            find_preference_targets,
            stage_player,
            clear_squad_concerns,
            stage_squad_retirement,
            undo_field,
            discard_changes,
            export_save,
            show_exported_copy_in_folder,
        ])
        .run(tauri::generate_context!())
        .expect("Falha ao iniciar o CM 01/02 Save Editor");
}
