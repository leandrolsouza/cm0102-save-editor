use super::super::{Date, quick_squad::QuickContractRenewal};
use super::super::{HUMAN_MANAGER_SLOTS, Person};
use super::{
    ClubOption, ClubStaffRow, ContractRecord, MAX_WAGE, Patch, STAFF_JOB, STAFF_SIZE, STAFF_SLOTS,
    Session, StaffTerm, available_staff_roles, fold_search, i32_at, indexed_record_position,
    invalid, matches_query, page, staff_slot_offsets,
};
use super::{STAFF_CLUB_OFFSET, STAFF_END_BYTES, StaffRelease};
use crate::contracts::{CONTRACT_SIZE, LINK_SIZE, contract_table};
use crate::{Index, Page, Result};
use std::{
    cmp::Reverse,
    collections::BTreeMap,
    io::{Read, Seek, SeekFrom},
};

pub struct StaffDirectoryEntry {
    pub id: i32,
    pub name: String,
    pub role: &'static str,
    pub club: Option<ClubOption>,
    pub unattached: bool,
}

#[derive(Clone, Copy, Default)]
pub enum StaffOrder {
    #[default]
    NameAscending,
    NameDescending,
    Role {
        descending: bool,
        portuguese: bool,
    },
    Club {
        descending: bool,
    },
}

#[derive(Default)]
pub struct StaffSearch<'a> {
    pub query: &'a str,
    pub job: Option<u8>,
    pub club: Option<i32>,
    pub unattached: Option<bool>,
    pub order: StaffOrder,
}

pub struct StaffProfile {
    pub person: StaffDirectoryEntry,
    pub contract: ClubStaffRow,
    pub attributes: Vec<StaffAttribute>,
    pub actions: StaffActions,
    pub pending_placement: Option<StaffDirectoryEntry>,
}

#[derive(Default)]
pub struct StaffActions {
    pub hire: bool,
    pub move_club: bool,
    pub manager_swap: bool,
    pub manager_appointment: bool,
    pub release: bool,
    pub roles: Vec<ClubOption>,
    pub colleagues: Vec<ClubOption>,
}

pub struct StaffAttribute {
    pub key: &'static str,
    pub original: u16,
    pub value: u16,
    pub minimum: u16,
    pub maximum: u16,
    pub editable: bool,
    pub options: Vec<ClubOption>,
}

pub struct StaffAttributeChange {
    pub id: i32,
    pub name: String,
    pub key: &'static str,
    pub before: u16,
    pub after: u16,
}

#[derive(Clone, Copy)]
pub enum StaffImprovementPreset {
    Outfield,
    Goalkeepers,
    Scouting,
    Physiotherapy,
}

impl StaffImprovementPreset {
    fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Outfield => &["coaching"],
            Self::Goalkeepers => &["coaching_goalkeepers"],
            Self::Scouting => &["judging_ability", "judging_potential"],
            Self::Physiotherapy => &["physiotherapy"],
        }
    }

    fn suggests(self, role: &str) -> bool {
        match self {
            Self::Outfield | Self::Goalkeepers => {
                matches!(role, "Preparador físico" | "Auxiliar técnico")
            }
            Self::Scouting => role == "Olheiro",
            Self::Physiotherapy => role == "Fisioterapeuta",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffImprovementRating {
    pub key: &'static str,
    pub before: u16,
    pub after: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffImprovementMember {
    pub id: i32,
    pub name: String,
    pub role: &'static str,
    pub suggested: bool,
    pub attributes: Vec<StaffImprovementRating>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffImprovementPreview {
    pub id: u32,
    pub members: Vec<StaffImprovementMember>,
}

#[derive(Clone, Copy)]
pub(super) struct StaffImprovementRequest {
    club: i32,
    preset: StaffImprovementPreset,
    minimum: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffRenewalMember {
    pub id: i32,
    pub name: String,
    pub role: &'static str,
    pub terms: QuickContractRenewal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaffRenewalPreview {
    pub id: u32,
    pub members: Vec<StaffRenewalMember>,
}

pub(super) struct StaffRenewalUndo {
    pub(super) batch: u32,
    pub(super) previous: Option<Patch>,
}

#[derive(Clone, Copy)]
enum StaffAttributeScale {
    Reputation,
    Relative,
    CoachingStyle,
}

use StaffAttributeScale::{
    CoachingStyle, Relative as RelativeStaffRating, Reputation as StaffReputation,
};

pub(super) const PREFERRED_ROLE: &str = "preferred_staff_role";

const STAFF_ATTRIBUTES: [(&str, usize, StaffAttributeScale); 9] = [
    ("home_reputation", 8, StaffReputation),
    ("current_reputation", 10, StaffReputation),
    ("world_reputation", 12, StaffReputation),
    ("coaching", 16, RelativeStaffRating),
    ("coaching_goalkeepers", 17, RelativeStaffRating),
    ("coaching_style", 18, CoachingStyle),
    ("judging_ability", 23, RelativeStaffRating),
    ("judging_potential", 24, RelativeStaffRating),
    ("physiotherapy", 30, RelativeStaffRating),
];

impl StaffAttributeScale {
    fn display(self, bytes: &[u8], ability: i16) -> u16 {
        match self {
            Self::Reputation => u16::from_le_bytes(bytes.try_into().unwrap()),
            Self::Relative => {
                crate::attributes::relative_rating(i32::from(bytes[0] as i8), ability, false) as u16
            }
            Self::CoachingStyle => match bytes[0] as i8 {
                0..=5 => 1,
                6..=14 => 2,
                15..=20 => 3,
                _ => 0,
            },
        }
    }

    fn width(self) -> usize {
        if matches!(self, Self::Reputation) {
            2
        } else {
            1
        }
    }

    fn bounds(self) -> (u16, u16) {
        match self {
            Self::Reputation => (0, 10_000),
            Self::Relative => (1, 20),
            Self::CoachingStyle => (1, 3),
        }
    }

    fn editable(self, original: u16, ability: i16) -> bool {
        let (minimum, maximum) = self.bounds();
        (minimum..=maximum).contains(&original)
            && match self {
                Self::Reputation => true,
                Self::Relative => (0..=200).contains(&ability),
                Self::CoachingStyle => true,
            }
    }

    fn encode(self, bytes: &[u8], value: u16, ability: i16) -> Option<Box<[u8]>> {
        if self.display(bytes, ability) == value {
            return Some(bytes.into());
        }
        match self {
            Self::Reputation => Some(value.to_le_bytes().into()),
            Self::Relative => (-128_i32..=127)
                .filter(|&raw| {
                    crate::attributes::relative_rating(raw, ability, false) == i32::from(value)
                })
                .min_by_key(|&raw| raw.abs_diff(i32::from(bytes[0] as i8)))
                .map(|raw| [raw as i8 as u8].into()),
            Self::CoachingStyle => {
                let range = match value {
                    1 => 1..=5,
                    2 => 6..=14,
                    3 => 15..=20,
                    _ => return None,
                };
                Some([bytes[0].clamp(*range.start(), *range.end())].into())
            }
        }
    }
}

pub(super) struct StaffAttributeEdit {
    pub(super) patch: Patch,
    before: u16,
    after: u16,
}

type StaffAttributePatch = ((i32, &'static str), Option<StaffAttributeEdit>);

fn staff_role(job: u8) -> Option<&'static str> {
    let job = staff_role_category(job);
    STAFF_SLOTS
        .iter()
        .find_map(|&(_, _, role, _, _, code)| (job == code.unwrap_or(5)).then_some(role))
}

fn staff_role_category(job: u8) -> u8 {
    match job {
        12 => 5,
        13 => 6,
        15 => 8,
        _ => job,
    }
}

impl Session {
    fn staff_renewal_members(&mut self, club: i32, years: u8) -> Result<Vec<StaffRenewalMember>> {
        let Some(today) = self.current_date else {
            return Ok(Vec::new());
        };
        let row = self.club_profile_row(club)?;
        let owner = self.profile_club(club)?;
        let mut members = Vec::new();
        for (_, _, role, start, count, _) in STAFF_SLOTS {
            for index in 0..count {
                let id = i32_at(&row.club, start + 4 * index);
                let Some(person) = self.person(id).filter(|person| {
                    person.club == Some(club) && staff_role(person.job) == Some(role)
                }) else {
                    continue;
                };
                if staff_slot_offsets()
                    .filter(|&slot| i32_at(&row.club, slot) == id)
                    .count()
                    != 1
                    || self
                        .club_profiles
                        .staff_renewal_undo
                        .contains_key(&(club, id))
                    || self
                        .club_profiles
                        .staff_releases
                        .get(&club)
                        .is_some_and(|release| release.staff == id)
                    || self
                        .club_profiles
                        .staff_club_move
                        .as_ref()
                        .is_some_and(|movement| movement.staff == id)
                {
                    continue;
                }
                let Some(contract) = self
                    .editable_staff_contract(owner, id)
                    .filter(|&contract| self.can_edit_staff_end(contract))
                else {
                    continue;
                };
                let placement =
                    self.pending_staff_placement(&self.staff_directory_entry(person, role));
                if placement.as_ref().is_some_and(|placement| {
                    placement.club.as_ref().map(|club| club.id) != Some(club)
                }) {
                    continue;
                }
                let mut record = contract.terms.unwrap();
                let pending = &self.club_profiles.staff_terms;
                if let Some(patch) = pending.get(&(club, id, StaffTerm::End)) {
                    record.raw[STAFF_END_BYTES].copy_from_slice(&patch.after);
                }
                let Some(end) = Date::decode(record.raw[STAFF_END_BYTES].try_into().unwrap())
                    .filter(|&end| end > today)
                else {
                    continue;
                };
                let Some(after) = end.add_years(years).map(Date::iso) else {
                    continue;
                };
                let mut terms = ContractRecord::terms(record.raw);
                let wage = pending
                    .get(&(club, id, StaffTerm::Wage))
                    .map_or(terms.wage, |patch| i32_at(&patch.after, 0));
                terms.ends_on = Some(after.clone());
                if record.prepare(terms, Some(today)).is_err() {
                    continue;
                }
                members.push(StaffRenewalMember {
                    id,
                    name: person.name.clone(),
                    role: placement.map_or(role, |placement| placement.role),
                    terms: QuickContractRenewal {
                        before: end.iso(),
                        after,
                        wage,
                        suggested: today.add_years(1).is_none_or(|limit| end <= limit),
                    },
                });
            }
        }
        members.sort_by(|a, b| {
            a.terms
                .before
                .cmp(&b.terms.before)
                .then(a.name.cmp(&b.name))
        });
        Ok(members)
    }

    pub fn preview_staff_renewal(&mut self, club: i32, years: u8) -> Result<StaffRenewalPreview> {
        use super::super::quick_squad::stale_preview;

        self.club_profiles.staff_renewal_preview = None;
        if !(1..=89).contains(&years) {
            return Err(invalid("Informe um mínimo válido para a edição rápida."));
        }
        let id = self
            .club_profiles
            .staff_renewal_id
            .checked_add(1)
            .ok_or_else(stale_preview)?;
        let preview = StaffRenewalPreview {
            id,
            members: self.staff_renewal_members(club, years)?,
        };
        self.club_profiles.staff_renewal_id = id;
        self.club_profiles.staff_renewal_preview = Some((club, years, preview.clone()));
        Ok(preview)
    }

    pub fn stage_staff_renewal(&mut self, id: u32, staff: &[i32]) -> Result<()> {
        use super::super::quick_squad::stale_preview;

        let (club, years, preview) = self
            .club_profiles
            .staff_renewal_preview
            .as_ref()
            .filter(|(_, _, preview)| preview.id == id)
            .cloned()
            .ok_or_else(stale_preview)?;
        if staff.is_empty()
            || staff.len() > preview.members.len()
            || staff
                .iter()
                .any(|id| !preview.members.iter().any(|member| member.id == *id))
        {
            return Err(stale_preview());
        }
        if self.staff_renewal_members(club, years)? != preview.members {
            self.club_profiles.staff_renewal_preview = None;
            return Err(stale_preview());
        }
        let mut fields = BTreeMap::new();
        let mut undo = BTreeMap::new();
        for member in preview
            .members
            .into_iter()
            .filter(|member| staff.contains(&member.id))
        {
            fields.insert(
                format!("{}{staff}", StaffTerm::End.prefix(), staff = member.id),
                member.terms.after,
            );
            let previous = self
                .club_profiles
                .staff_terms
                .get(&(club, member.id, StaffTerm::End))
                .cloned();
            undo.insert(
                (club, member.id),
                StaffRenewalUndo {
                    batch: id,
                    previous,
                },
            );
        }
        self.stage_club(club, &fields)?;
        self.club_profiles.staff_renewal_undo.extend(undo);
        self.club_profiles.staff_renewal_preview = None;
        Ok(())
    }

    pub(super) fn undo_staff_renewal_end(&mut self, club: i32, staff: i32) -> bool {
        let Some(undo) = self.club_profiles.staff_renewal_undo.remove(&(club, staff)) else {
            return false;
        };
        let key = (club, staff, StaffTerm::End);
        if let Some(previous) = undo.previous {
            self.club_profiles.staff_terms.insert(key, previous);
        } else {
            self.club_profiles.staff_terms.remove(&key);
        }
        true
    }

    fn staff_improvement_members(
        &mut self,
        request: StaffImprovementRequest,
    ) -> Result<Vec<StaffImprovementMember>> {
        let StaffImprovementRequest {
            club,
            preset,
            minimum,
        } = request;
        let mut incoming = Vec::new();
        if let Some(hire) = self.club_profiles.staff_hires.get(&club) {
            incoming.push(hire.staff);
        }
        if let Some(movement) = &self.club_profiles.staff_club_move
            && movement.clubs[1] == club
        {
            incoming.push(movement.staff);
        }
        if let Some(market) = &self.club_profiles.managers {
            incoming.extend(market.incoming_manager(club));
            incoming.extend(
                market
                    .appointments
                    .get(&club)
                    .map(|appointment| appointment.staff),
            );
        }
        let people: Vec<_> = self
            .people
            .iter()
            .filter(|person| person.club == Some(club) || incoming.contains(&person.id))
            .filter_map(|person| {
                let entry = self.staff_directory_entry(person, staff_role(person.job)?);
                let entry = self.pending_staff_placement(&entry).unwrap_or(entry);
                entry
                    .club
                    .as_ref()
                    .is_some_and(|owner| owner.id == club)
                    .then_some(entry)
            })
            .collect();
        let mut members = Vec::new();
        for person in people {
            let attributes: Vec<_> = self
                .staff_attributes(person.id)?
                .into_iter()
                .filter(|field| {
                    field.editable && field.value < minimum && preset.fields().contains(&field.key)
                })
                .map(|field| StaffImprovementRating {
                    key: field.key,
                    before: field.value,
                    after: minimum,
                })
                .collect();
            if !attributes.is_empty() {
                members.push(StaffImprovementMember {
                    id: person.id,
                    name: person.name,
                    role: person.role,
                    suggested: preset.suggests(person.role),
                    attributes,
                });
            }
        }
        Ok(members)
    }

    pub fn preview_staff_improvement(
        &mut self,
        club: i32,
        preset: StaffImprovementPreset,
        minimum: u16,
    ) -> Result<StaffImprovementPreview> {
        if self.club(club).is_none() || !(1..=20).contains(&minimum) {
            return Err(invalid("Informe um mínimo válido para a edição rápida."));
        }
        let request = StaffImprovementRequest {
            club,
            preset,
            minimum,
        };
        let id = self
            .club_profiles
            .staff_improvement_id
            .checked_add(1)
            .ok_or_else(super::super::quick_squad::stale_preview)?;
        let preview = StaffImprovementPreview {
            id,
            members: self.staff_improvement_members(request)?,
        };
        self.club_profiles.staff_improvement_id = id;
        self.club_profiles.staff_improvement_preview = Some((request, preview.clone()));
        Ok(preview)
    }

    pub fn stage_staff_improvement(&mut self, id: u32, staff: &[i32]) -> Result<()> {
        use super::super::quick_squad::stale_preview;

        let (request, preview) = self
            .club_profiles
            .staff_improvement_preview
            .as_ref()
            .filter(|(_, preview)| preview.id == id)
            .cloned()
            .ok_or_else(stale_preview)?;
        if staff.is_empty()
            || staff
                .iter()
                .any(|id| !preview.members.iter().any(|member| member.id == *id))
        {
            return Err(stale_preview());
        }
        if self.staff_improvement_members(request)? != preview.members {
            self.club_profiles.staff_improvement_preview = None;
            return Err(stale_preview());
        }
        let mut edits = Vec::new();
        for member in preview
            .members
            .iter()
            .filter(|member| staff.contains(&member.id))
        {
            let attributes = member
                .attributes
                .iter()
                .map(|field| (field.key.to_owned(), field.after))
                .collect();
            self.prepare_staff_ratings(member.id, &attributes, &mut edits)?;
        }
        self.apply_staff_rating_edits(edits);
        self.club_profiles.staff_improvement_preview = None;
        Ok(())
    }

    fn staff_directory_entry(&self, person: &Person, role: &'static str) -> StaffDirectoryEntry {
        StaffDirectoryEntry {
            id: person.id,
            name: person.name.clone(),
            role,
            club: person
                .club
                .and_then(|id| self.club(id))
                .map(|club| ClubOption {
                    id: club.id,
                    label: club.name.clone(),
                    detail: None,
                }),
            unattached: person.unattached,
        }
    }

    pub fn find_staff(
        &self,
        search: StaffSearch<'_>,
        start: usize,
        limit: usize,
    ) -> Page<StaffDirectoryEntry> {
        let query = fold_search(search.query);
        let mut matches: Vec<_> = self
            .people
            .iter()
            .filter_map(|person| {
                let role = staff_role(person.job)?;
                (search
                    .job
                    .is_none_or(|job| job == staff_role_category(person.job))
                    && search.club.is_none_or(|id| person.club == Some(id))
                    && search.unattached.is_none_or(|free| {
                        if free {
                            person.unattached
                        } else {
                            person.club.is_some()
                        }
                    })
                    && matches_query(&person.search, &query))
                .then_some((person, role))
            })
            .collect();
        match search.order {
            StaffOrder::NameAscending => {}
            StaffOrder::NameDescending => matches.reverse(),
            StaffOrder::Role {
                descending,
                portuguese,
            } => {
                // Alphabetical order of the role labels shown in each interface language.
                let roles = if portuguese {
                    [6, 10, 9, 8, 5]
                } else {
                    [6, 8, 5, 10, 9]
                };
                matches.sort_by_key(|(person, _)| {
                    let job = staff_role_category(person.job);
                    let rank = roles
                        .iter()
                        .position(|&role| role == job)
                        .unwrap_or(roles.len());
                    if descending { roles.len() - rank } else { rank }
                });
            }
            StaffOrder::Club { descending } => {
                let club_name = |person: &Person| {
                    person
                        .club
                        .and_then(|id| self.club(id))
                        .map(|club| fold_search(&club.name))
                };
                if descending {
                    matches.sort_by_cached_key(|(person, _)| Reverse(club_name(person)));
                } else {
                    matches.sort_by_cached_key(|(person, _)| {
                        let name = club_name(person);
                        (name.is_none(), name)
                    });
                }
            }
        }
        let page = page(matches.into_iter(), start, limit.min(100));
        Page {
            total: page.total,
            items: page
                .items
                .into_iter()
                .map(|(person, role)| self.staff_directory_entry(person, role))
                .collect(),
        }
    }

    pub fn staff_profile(&mut self, id: i32) -> Result<StaffProfile> {
        let person = self
            .person(id)
            .and_then(|person| Some(self.staff_directory_entry(person, staff_role(person.job)?)))
            .ok_or_else(|| invalid("Contrato da comissão indisponível."))?;
        let mut contract = ClubStaffRow {
            id,
            name: person.name.clone(),
            role: person.role,
            wage: None,
            ends_on: None,
            rolling: false,
            max_wage: None,
            can_edit_end: false,
        };
        if let Some(club) = person.club.as_ref() {
            let saved = self
                .club_staff_contracts
                .get(&id)
                .filter(|saved| saved.club == club.id)
                .and_then(|saved| saved.terms)
                .map(|terms| ContractRecord::terms(terms.raw));
            if let Some(saved) = saved {
                let row = self.club_profile_row(club.id)?;
                let matching_slots = staff_slot_offsets()
                    .filter(|&offset| i32_at(&row.club, offset) == id)
                    .count();
                let expected_slot = STAFF_SLOTS.iter().any(|&(_, _, role, start, count, _)| {
                    role == person.role
                        && (0..count).any(|slot| i32_at(&row.club, start + 4 * slot) == id)
                });
                let moving = self
                    .club_profiles
                    .staff_club_move
                    .as_ref()
                    .is_some_and(|edit| edit.staff == id);
                let releasing = self
                    .club_profiles
                    .staff_releases
                    .get(&club.id)
                    .is_some_and(|edit| edit.staff == id);
                if matching_slots == 1
                    && expected_slot
                    && !moving
                    && !releasing
                    && let Some(editable) = self
                        .club(club.id)
                        .and_then(|club| self.editable_staff_contract(club, id))
                {
                    contract.max_wage = Some(MAX_WAGE);
                    contract.can_edit_end = self.can_edit_staff_end(editable);
                }
                let terms = &self.club_profiles.staff_terms;
                contract.wage = terms
                    .get(&(club.id, id, StaffTerm::Wage))
                    .map_or(Some(saved.wage), |edit| Some(i32_at(&edit.after, 0)))
                    .filter(|&wage| wage >= 0);
                contract.ends_on = terms
                    .get(&(club.id, id, StaffTerm::End))
                    .map_or(saved.ends_on, |edit| {
                        Some(StaffTerm::End.display(&edit.after))
                    });
                contract.rolling = saved.rolling;
                if releasing {
                    contract.wage = None;
                    contract.ends_on = None;
                    contract.rolling = false;
                }
            } else if let Some((wage, end)) = self.saved_manager_terms(id, club.id)? {
                contract.wage = Some(wage);
                contract.ends_on = Some(end.iso());
            }
        }
        let pending_placement = self.pending_staff_placement(&person);
        if let Some(hire) = pending_placement.as_ref().and_then(|placement| {
            let club = placement.club.as_ref()?;
            self.club_profiles
                .staff_hires
                .get(&club.id)
                .filter(|hire| hire.staff == id)
        }) {
            let terms = ContractRecord::terms(hire.contract[12..54].try_into().unwrap());
            contract.wage = Some(terms.wage);
            contract.ends_on = terms.ends_on;
            contract.rolling = terms.rolling;
        }
        if let Some(appointment) = self.club_profiles.managers.as_ref().and_then(|market| {
            market
                .appointments
                .values()
                .find(|appointment| appointment.staff == id)
        }) {
            contract.wage = Some(appointment.wage);
            contract.ends_on = Some(appointment.end.iso());
        }
        let mut attributes = self.staff_attributes(id)?;
        if let Some((_, original)) = self.staff_role_preference(id)? {
            let value = self
                .club_profiles
                .staff_attributes
                .get(&(id, PREFERRED_ROLE))
                .map_or(u16::from(original), |edit| edit.after);
            attributes.push(StaffAttribute {
                key: PREFERRED_ROLE,
                original: u16::from(original),
                value,
                minimum: 5,
                maximum: 10,
                editable: true,
                options: [5, 6, 8, 9, 10]
                    .into_iter()
                    .map(|job| ClubOption {
                        id: i32::from(job),
                        label: staff_role(job).unwrap().into(),
                        detail: None,
                    })
                    .collect(),
            });
        }
        let actions = self.staff_actions(id)?;
        Ok(StaffProfile {
            person,
            contract,
            attributes,
            actions,
            pending_placement,
        })
    }

    fn pending_staff_placement(&self, person: &StaffDirectoryEntry) -> Option<StaffDirectoryEntry> {
        let (club_id, role) = if let Some(club) = &person.club {
            if self
                .club_profiles
                .staff_releases
                .get(&club.id)
                .is_some_and(|release| release.staff == person.id)
            {
                return Some(StaffDirectoryEntry {
                    id: person.id,
                    name: person.name.clone(),
                    role: person.role,
                    club: None,
                    unattached: true,
                });
            }
            if let Some(edit) = self
                .club_profiles
                .staff_club_move
                .as_ref()
                .filter(|edit| edit.staff == person.id)
            {
                (edit.clubs[1], person.role)
            } else if let Some(edit) = self.club_profiles.staff_roles.get(&club.id) {
                let index = edit.slots.iter().position(|slot| slot.staff == person.id)?;
                (club.id, edit.slots[1 - index].role)
            } else {
                let swap = self.club_profiles.managers.as_ref()?.swap.as_ref()?;
                let index = swap.clubs.iter().position(|&id| id == club.id)?;
                let partner = swap.clubs[1 - index];
                if self
                    .club_profiles
                    .managers
                    .as_ref()?
                    .incoming_manager(partner)
                    != Some(person.id)
                {
                    return None;
                }
                (partner, person.role)
            }
        } else {
            let target = self
                .club_profiles
                .staff_hires
                .iter()
                .find_map(|(&id, hire)| (hire.staff == person.id).then_some(id))
                .or_else(|| {
                    self.club_profiles
                        .managers
                        .as_ref()?
                        .appointments
                        .iter()
                        .find_map(|(&id, appointment)| {
                            (appointment.staff == person.id).then_some(id)
                        })
                })?;
            (target, person.role)
        };
        let club = self.club(club_id)?;
        Some(StaffDirectoryEntry {
            id: person.id,
            name: person.name.clone(),
            role,
            club: Some(ClubOption {
                id: club.id,
                label: club.name.clone(),
                detail: None,
            }),
            unattached: false,
        })
    }

    fn staff_actions(&mut self, id: i32) -> Result<StaffActions> {
        let mut actions = StaffActions::default();
        let Some(person) = self.person(id) else {
            return Ok(actions);
        };
        if person.record_player.is_some() {
            return Ok(actions);
        }
        let job = person.job;
        let Some(club_id) = person.club else {
            if job == 5 {
                actions.manager_appointment = self.manager_appointment_available(id)?;
                return Ok(actions);
            }
            actions.hire = person.unattached
                && matches!(job, 6 | 8..=10)
                && self.club_profiles.save_version.is_some()
                && self.current_date.is_some()
                && self.staff_hire_link(id)?.is_some();
            return Ok(actions);
        };
        let Some(club) = self.club(club_id) else {
            return Ok(actions);
        };
        if job == 5 {
            actions.manager_swap = club.manager == id && self.can_swap_manager(club);
            return Ok(actions);
        }
        if self.club_profiles.has_staff_role_exchange(club_id) {
            return Ok(actions);
        }
        let contract = self.editable_staff_contract(club, id);
        let recognized = self.club_profiles.save_version.is_some();
        let Some(linked) = self.linked_club_staff(club_id)? else {
            return Ok(actions);
        };
        let row = self.club_profile_row(club_id)?.club;
        let mut members = self.staff_role_targets(club_id, &row, &linked.members);
        if !members.any(|slot| slot.staff == id) {
            return Ok(actions);
        }
        actions.colleagues = self
            .staff_role_targets(club_id, &row, &linked.members)
            .filter(|slot| slot.job != job)
            .filter_map(|slot| {
                Some(ClubOption {
                    id: slot.staff,
                    label: self.person(slot.staff)?.name.clone(),
                    detail: Some(slot.role.into()),
                })
            })
            .collect();
        if recognized && contract.is_some() {
            actions.roles = available_staff_roles(&row, &linked)
                .filter(|slot| slot.job != job)
                .map(|slot| ClubOption {
                    id: i32::from(slot.job),
                    label: slot.role.into(),
                    detail: None,
                })
                .collect();
        }
        actions.release = recognized
            && contract.is_some_and(|contract| self.can_edit_staff_end(contract))
            && self.club_profiles.staff_release_links.contains_key(&id)
            && !self
                .club_profiles
                .staff_terms
                .keys()
                .any(|&(_, staff, _)| staff == id)
            && self
                .accepted_offers
                .as_ref()
                .is_some_and(|offers| !offers.contains(id));
        actions.move_club = recognized
            && self.club_profiles.staff_club_move.is_none()
            && contract.is_some_and(|contract| self.can_edit_staff_end(contract))
            && !self
                .club_profiles
                .staff_terms
                .keys()
                .any(|&(_, staff, _)| staff == id);
        Ok(actions)
    }

    pub fn stage_staff_release(&mut self, staff: i32) -> Result<()> {
        let unavailable = || invalid("Dispensa da comissão indisponível.").at("staff_release");
        if !self.staff_actions(staff)?.release {
            return Err(unavailable());
        }
        let person = self.person(staff).ok_or_else(unavailable)?;
        let (job, source) = (person.job, person.club.ok_or_else(unavailable)?);
        let club = self.profile_club(source)?;
        let club_offset = club.offset;
        let contract = self
            .editable_staff_contract(club, staff)
            .ok_or_else(unavailable)?;
        let row = self.club_profile_row(source)?.club;
        let slot = self
            .staff_role_targets(source, &row, &[])
            .find(|slot| slot.staff == staff)
            .ok_or_else(unavailable)?;
        let (offset, person_row) = self.read_staff_role_record(source, staff, job, unavailable)?;
        if i32_at(&person_row, 36) != -1 {
            return Err(unavailable());
        }
        let link_index = self.club_profiles.staff_release_links[&staff];
        self.source.seek(SeekFrom::Start(0))?;
        let index = Index::read(&mut self.source, self.length)?;
        let table = contract_table(&mut self.source, index.block("contract.dat")?)?
            .ok_or_else(unavailable)?;
        if indexed_record_position(table, link_index, CONTRACT_SIZE) != Some(contract.offset) {
            return Err(unavailable());
        }
        let link_offset = self
            .general_links
            .zip(u64::try_from(staff).ok())
            .and_then(|(base, id)| base.checked_add(id.checked_mul(LINK_SIZE as u64)?))
            .ok_or_else(unavailable)?;

        // Retire the record in place so every other contract ordinal stays valid.
        let absent = (-1_i32).to_le_bytes();
        self.club_profiles.staff_releases.insert(
            source,
            StaffRelease {
                staff,
                slot: slot.offset,
                patches: [
                    Patch::bytes(
                        club_offset + slot.offset as u64,
                        staff.to_le_bytes(),
                        absent,
                    ),
                    Patch::bytes(
                        offset + STAFF_CLUB_OFFSET as u64,
                        source.to_le_bytes(),
                        absent,
                    ),
                    Patch::bytes(contract.offset, staff.to_le_bytes(), absent),
                    Patch::bytes(link_offset, link_index.to_le_bytes(), absent),
                ],
            },
        );
        Ok(())
    }

    pub fn find_staff_hiring_clubs(
        &mut self,
        id: i32,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<ClubOption>> {
        let mut result = Page {
            total: 0,
            items: Vec::new(),
        };
        if !self.staff_actions(id)?.hire {
            return Ok(result);
        }
        let job = self.person(id).unwrap().job;
        let query = fold_search(query);
        let candidates: Vec<_> = self
            .clubs
            .iter()
            .filter(|club| club.indexed && matches_query(&club.search, &query))
            .map(|club| club.id)
            .collect();
        for target in candidates {
            if self.staff_hiring_available(target)
                && self.staff_club_destination(target, id, job)?.is_some()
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

    fn staff_role_preference(&mut self, id: i32) -> Result<Option<(u64, u8)>> {
        let Some(person) = self.person(id) else {
            return Ok(None);
        };
        let job = person.job;
        if !person.unattached
            || person.record_player.is_some()
            || !matches!(job, 5 | 6 | 8..=10)
            || self
                .club_profiles
                .managers
                .as_ref()
                .is_none_or(|market| !market.allows_candidate(id))
            || self.staff_unattached_link(id)?.is_none()
            || self
                .staff_attribute_record(id)?
                .is_none_or(|(_, _, editable)| !editable)
        {
            return Ok(None);
        }
        let (offset, row) = self.read_staff_role_record(-1, id, job, || {
            invalid("O cargo preferido está indisponível.").at(PREFERRED_ROLE)
        })?;
        Ok((i32_at(&row, 36) == -1).then_some((offset, job)))
    }

    fn staff_attribute_record(&mut self, id: i32) -> Result<Option<(u64, [u8; 68], bool)>> {
        let (Some(staff), Some(nonplayers)) = (
            self.club_profiles.staff_block,
            self.club_profiles.nonplayer_block,
        ) else {
            return Ok(None);
        };
        let Some(position) = indexed_record_position(staff, id, STAFF_SIZE) else {
            return Ok(None);
        };
        if u64::try_from(id).unwrap_or(u64::MAX)
            >= (staff.size / STAFF_SIZE as u64).saturating_sub(HUMAN_MANAGER_SLOTS)
        {
            return Ok(None);
        }
        let mut person = [0; STAFF_SIZE];
        self.source.seek(SeekFrom::Start(position))?;
        self.source.read_exact(&mut person)?;
        if i32_at(&person, 0) != id || staff_role(person[STAFF_JOB]).is_none() {
            return Ok(None);
        }
        let nonplayer = i32_at(&person, 105);
        let Some(position) = indexed_record_position(nonplayers, nonplayer, 68) else {
            return Ok(None);
        };
        let mut row = [0; 68];
        self.source.seek(SeekFrom::Start(position))?;
        self.source.read_exact(&mut row)?;
        if i32_at(&row, 0) != nonplayer {
            return Ok(None);
        }
        let editable = self.club_profiles.save_version.is_some()
            && self.club_profiles.nonplayer_owners.get(&nonplayer) == Some(&1);
        Ok(Some((position, row, editable)))
    }

    fn staff_attributes(&mut self, id: i32) -> Result<Vec<StaffAttribute>> {
        let Some((_, row, editable)) = self.staff_attribute_record(id)? else {
            return Ok(Vec::new());
        };
        let ability = i16::from_le_bytes([row[4], row[5]]);
        Ok(STAFF_ATTRIBUTES
            .iter()
            .map(|&(key, offset, scale)| {
                let (minimum, maximum) = scale.bounds();
                let original = scale.display(&row[offset..offset + scale.width()], ability);
                let value = self
                    .club_profiles
                    .staff_attributes
                    .get(&(id, key))
                    .map_or(original, |edit| edit.after);
                StaffAttribute {
                    key,
                    original,
                    value,
                    minimum,
                    maximum,
                    editable: editable && scale.editable(original, ability),
                    options: if matches!(scale, CoachingStyle) {
                        [(1, "Físico"), (2, "Geral"), (3, "Técnico")]
                            .into_iter()
                            .map(|(id, label)| ClubOption {
                                id,
                                label: label.into(),
                                detail: None,
                            })
                            .collect()
                    } else {
                        Vec::new()
                    },
                }
            })
            .collect())
    }

    pub fn stage_staff_profile(
        &mut self,
        id: i32,
        fields: &BTreeMap<String, String>,
        attributes: &BTreeMap<String, u16>,
    ) -> Result<()> {
        let unavailable = || invalid("Contrato da comissão indisponível.");
        let mut edits = Vec::new();
        if let Some(&value) = attributes.get(PREFERRED_ROLE) {
            let invalid_role =
                || invalid("O cargo preferido está indisponível.").at(PREFERRED_ROLE);
            let (offset, before) = self.staff_role_preference(id)?.ok_or_else(invalid_role)?;
            let after = u8::try_from(value)
                .ok()
                .filter(|job| matches!(job, 5 | 6 | 8..=10))
                .ok_or_else(invalid_role)?;
            edits.push((
                (id, PREFERRED_ROLE),
                (before != after).then(|| StaffAttributeEdit {
                    patch: Patch::bytes(offset + STAFF_JOB as u64, [before], [after]),
                    before: u16::from(before),
                    after: value,
                }),
            ));
        }
        self.prepare_staff_ratings(id, attributes, &mut edits)?;
        if !fields.is_empty() {
            let profile = self.staff_profile(id)?;
            let club = profile.person.club.ok_or_else(unavailable)?;
            for field in fields.keys() {
                let permitted = StaffTerm::from_key(field).is_some_and(|(term, member)| {
                    member.parse::<i32>() == Ok(id)
                        && match term {
                            StaffTerm::Wage => profile.contract.max_wage.is_some(),
                            StaffTerm::End => profile.contract.can_edit_end,
                        }
                });
                if !permitted {
                    return Err(unavailable().at(field));
                }
            }
            self.stage_club(club.id, fields)?;
        }
        self.apply_staff_rating_edits(edits);
        Ok(())
    }

    fn prepare_staff_ratings(
        &mut self,
        id: i32,
        attributes: &BTreeMap<String, u16>,
        edits: &mut Vec<StaffAttributePatch>,
    ) -> Result<()> {
        let unavailable = || invalid("Contrato da comissão indisponível.");
        if attributes.keys().any(|key| key != PREFERRED_ROLE) {
            let (position, row, _) = self
                .staff_attribute_record(id)?
                .filter(|(_, _, editable)| *editable)
                .ok_or_else(unavailable)?;
            let ability = i16::from_le_bytes([row[4], row[5]]);
            for (field, &value) in attributes
                .iter()
                .filter(|(key, _)| key.as_str() != PREFERRED_ROLE)
            {
                let &(key, offset, scale) = STAFF_ATTRIBUTES
                    .iter()
                    .find(|&&(key, _, _)| key == field)
                    .ok_or_else(|| unavailable().at(field))?;
                let before = &row[offset..offset + scale.width()];
                let original = scale.display(before, ability);
                let (minimum, maximum) = scale.bounds();
                if !(minimum..=maximum).contains(&value) || !scale.editable(original, ability) {
                    return Err(unavailable().at(field));
                }
                let after = scale.encode(before, value, ability).ok_or_else(|| {
                    invalid("A nota não pode ser gravada na escala deste registro.").at(field)
                })?;
                edits.push((
                    (id, key),
                    (value != original).then(|| StaffAttributeEdit {
                        patch: Patch {
                            offset: position + offset as u64,
                            before: before.into(),
                            after,
                        },
                        before: original,
                        after: value,
                    }),
                ));
            }
        }
        Ok(())
    }

    fn apply_staff_rating_edits(&mut self, edits: Vec<StaffAttributePatch>) {
        for (field, patch) in edits {
            if let Some(patch) = patch {
                self.club_profiles.staff_attributes.insert(field, patch);
            } else {
                self.club_profiles.staff_attributes.remove(&field);
            }
        }
    }

    pub fn staff_attribute_changes(&self) -> Vec<StaffAttributeChange> {
        self.club_profiles
            .staff_attributes
            .iter()
            .filter_map(|(&(id, key), edit)| {
                Some(StaffAttributeChange {
                    id,
                    name: self.person(id)?.name.clone(),
                    key,
                    before: edit.before,
                    after: edit.after,
                })
            })
            .collect()
    }

    pub fn undo_staff_attribute(&mut self, id: i32, key: &str) {
        if key == PREFERRED_ROLE {
            self.club_profiles
                .staff_attributes
                .remove(&(id, PREFERRED_ROLE));
        } else if let Some(&(key, _, _)) =
            STAFF_ATTRIBUTES.iter().find(|&&(field, _, _)| field == key)
        {
            self.club_profiles.staff_attributes.remove(&(id, key));
        }
    }
}
