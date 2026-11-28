#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cm_save::{
    Abilities, AttributeValue, ContractTerms, Identity, InjuryRecovery, InternationalRecord,
    LoanContract, NewLoanRequest, Player, PreferenceIds, PreferenceTarget, Preferences,
    ProfileEdit, Session, SquadState, Suspension, TransferRequest,
};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::State;

#[derive(Default)]
struct Editor(Arc<Mutex<Option<Session>>>);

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
}

#[derive(Serialize)]
struct ClubItem {
    id: i32,
    name: String,
}

#[derive(Serialize)]
struct PlayerItem {
    id: i32,
    name: String,
    club: Option<String>,
    ca: i16,
    pa: i16,
    editable: bool,
    pending: Option<AbilityItem>,
}

#[derive(Serialize)]
struct AbilityItem {
    ca: i16,
    pa: i16,
}

#[derive(Serialize)]
struct PlayerProfile {
    #[serde(flatten)]
    item: PlayerItem,
    names: [String; 3],
    pending_names: Option<[String; 3]>,
    can_create_names: [bool; 3],
    identity: IdentityItem,
    pending_identity: Option<IdentityItem>,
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
    suspensions: Vec<SuspensionItem>,
    contract: Option<ContractItem>,
    contract_club: Option<String>,
    loan: Option<LoanItem>,
    release: Option<ReleaseItem>,
    future_transfer: Option<FutureTransferItem>,
    pending_transfer: Option<FutureTransferItem>,
    can_schedule_transfer: bool,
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
    club_id: i32,
    club: String,
    date: String,
    fee: i32,
    wage: Option<i32>,
    contract_end: Option<String>,
}

impl From<cm_save::FutureTransfer<'_>> for FutureTransferItem {
    fn from(deal: cm_save::FutureTransfer<'_>) -> Self {
        Self {
            club_id: deal.club_id,
            club: deal.club.to_owned(),
            date: deal.date,
            fee: deal.fee,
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
        }
    }
}

#[derive(Deserialize, Serialize)]
struct SquadItem {
    morale: u8,
    fitness: Option<i16>,
    match_fitness: Option<i16>,
    shirt_number: Option<u8>,
    squad_status: Option<u8>,
    transfer_status: Option<u8>,
    injury: Option<InjuryItem>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
struct InjuryItem {
    full_days: i16,
    light_days: i16,
}

impl From<SquadState> for SquadItem {
    fn from(state: SquadState) -> Self {
        Self {
            morale: state.morale,
            fitness: state.fitness,
            match_fitness: state.match_fitness,
            shirt_number: state.shirt_number,
            squad_status: state.squad_status,
            transfer_status: state.transfer_status,
            injury: state.injury.map(|injury| InjuryItem {
                full_days: injury.full_days,
                light_days: injury.light_days,
            }),
        }
    }
}

impl From<SquadItem> for SquadState {
    fn from(item: SquadItem) -> Self {
        Self {
            morale: item.morale,
            fitness: item.fitness,
            match_fitness: item.match_fitness,
            shirt_number: item.shirt_number,
            squad_status: item.squad_status,
            transfer_status: item.transfer_status,
            injury: item.injury.map(|injury| InjuryRecovery {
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
            original: map(preferences.original),
            pending: preferences.pending.map(map),
            editable: preferences.editable,
            current_club: preferences.current_club.map(Into::into),
            manager: preferences.manager.map(Into::into),
        }
    }
}

#[derive(Serialize)]
struct AttributeItem {
    key: &'static str,
    label: &'static str,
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
            label: value.label,
            group: value.group,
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
struct ProfileInput {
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
    contract: Option<ContractTermsItem>,
    trial_end: Option<String>,
    loan_end: Option<String>,
    #[serde(default)]
    loan_recall: bool,
    new_loan: Option<NewLoanInput>,
    release_compensation: Option<i32>,
    transfer: Option<TransferInput>,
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
    club_id: i32,
    date: String,
    fee: i32,
    wage: i32,
    contract_end: String,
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
                    NationalSquad::Senior => "Principal",
                    NationalSquad::B => "Equipe B",
                    NationalSquad::Under21 => "Sub-21",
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
        Self {
            item: PlayerItem::from_player(save, player),
            names: save.names(player).map(str::to_owned),
            pending_names: save
                .pending_names(player)
                .map(|names| names.map(str::to_owned)),
            can_create_names: save
                .supports_new_names()
                .map(|can_create| player.editable && can_create),
            identity: save.identity(player).into(),
            pending_identity: save.pending_identity(player).map(Into::into),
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
                name: name.unwrap_or("Sem convocação").to_owned(),
            }),
            current_date: save.current_date(),
            has_country_catalog: save.has_country_catalog(),
            attributes: save
                .attributes(player)
                .filter(|field| include_all_attributes || field.edited)
                .map(Into::into)
                .collect(),
            preferences: save
                .preferences(player)
                .filter(|preferences| include_all_attributes || preferences.pending.is_some())
                .map(Into::into),
            squad_state: (include_all_attributes || pending_squad.is_some())
                .then(|| save.squad_state(player).into()),
            pending_squad_state: pending_squad.map(Into::into),
            suspensions: save
                .suspensions(player)
                .filter(|suspension| {
                    include_all_attributes || suspension.value != suspension.original
                })
                .map(Into::into)
                .collect(),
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
                .filter(|loan| include_all_attributes || loan.pending_end.is_some())
                .map(Into::into),
            release: save
                .release_status(player)
                .filter(|(_, compensation)| include_all_attributes || compensation.is_some())
                .map(|(queued, pending_compensation)| ReleaseItem {
                    queued,
                    pending_compensation,
                }),
            future_transfer: include_all_attributes
                .then(|| save.future_transfer(player))
                .flatten()
                .map(Into::into),
            pending_transfer: save.pending_transfer(player).map(Into::into),
            can_schedule_transfer: include_all_attributes && save.can_schedule_transfer(player),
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
            id: p.id,
            name: p.name.clone(),
            club: p
                .club_id
                .and_then(|id| save.club(id))
                .map(|club| club.name.clone()),
            ca: p.abilities.ca,
            pa: p.abilities.pa,
            editable: p.editable,
            pending: save.pending(p).map(|value| AbilityItem {
                ca: value.ca,
                pa: value.pa,
            }),
        }
    }
}

#[tauri::command]
async fn open_save(path: PathBuf, editor: State<'_, Editor>) -> Result<SaveInfo, String> {
    let state = editor.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let save = Session::open(&path).map_err(|e| e.to_string())?;
        let result = SaveInfo {
            path: path.display().to_string(),
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        };
        *state
            .lock()
            .map_err(|_| "Reinicie o editor e abra o save novamente.")? = Some(save);
        Ok(result)
    })
    .await
    .map_err(|e| e.to_string())?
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

#[tauri::command]
fn find_players(
    query: String,
    club_id: Option<i32>,
    start: usize,
    editor: State<Editor>,
) -> Result<Page<PlayerItem>, String> {
    editor.use_session(|save| {
        let page = save.players(&query, club_id, start, 50);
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
        save.stage_player_profile(
            id,
            ProfileEdit {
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
                contract: profile.contract.map(Into::into),
                trial_end: profile.trial_end.as_deref(),
                loan_end: profile.loan_end.as_deref(),
                loan_recall: profile.loan_recall,
                new_loan: profile.new_loan.as_ref().map(|loan| NewLoanRequest {
                    club_id: loan.club_id,
                    end: &loan.end,
                    wage_share: loan.wage_share,
                    allow_cup_matches: loan.allow_cup_matches,
                    allow_parent_matches: loan.allow_parent_matches,
                }),
                release_compensation: profile.release_compensation,
                transfer: profile.transfer.as_ref().map(|deal| TransferRequest {
                    club_id: deal.club_id,
                    date: &deal.date,
                    fee: deal.fee,
                    wage: deal.wage,
                    contract_end: &deal.contract_end,
                }),
            },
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
async fn export_save(path: PathBuf, editor: State<'_, Editor>) -> Result<(), String> {
    let state = Editor(editor.0.clone());
    tauri::async_runtime::spawn_blocking(move || {
        state.use_session(|save| save.export(&path).map_err(|e| e.to_string()))
    })
    .await
    .map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .manage(Editor::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            open_save,
            find_clubs,
            find_players,
            player,
            player_history,
            stage_career_history,
            stage_call_up,
            find_names,
            find_countries,
            find_preference_targets,
            stage_player,
            undo_field,
            discard_changes,
            export_save,
        ])
        .run(tauri::generate_context!())
        .expect("Falha ao iniciar o CM 01/02 Save Editor");
}
