use super::super::{
    CLUB_SIZE, Club, Date, Patch, STAFF_CLUB_OFFSET, STAFF_PLAYER_OFFSET, STAFF_SIZE, Session,
    fold_search,
};
use super::{ClubOption, MANAGER_SLOT, STAFF_JOB};
use crate::{Block, Index, Page, Result, i32_at, invalid, u32_at};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
};

pub(super) const BOARD_ROW_SIZE: usize = 73;
const MANAGEMENT_LIST_SIZES: [usize; 5] = [38, 6, 14, 4, 25];
const MANAGER_JOB: u8 = 5;
const NATIONAL_JOB: usize = 36;
const START_OFFSET: usize = 62;
const END_OFFSET: usize = 70;

struct Manager {
    club: i32,
    staff_offset: u64,
    start: [u8; 8],
}

pub(in crate::session) struct ManagerMarket {
    board: Block,
    references: MarketReferences,
    managers: BTreeMap<i32, Manager>,
    pub(super) swap: Option<ManagerSwap>,
    vacancies: BTreeMap<i32, Option<ManagerVacancy>>,
    pub(super) appointments: BTreeMap<i32, ManagerAppointment>,
}

#[derive(Default)]
struct MarketReferences {
    staff: BTreeSet<i32>,
    clubs: BTreeSet<i32>,
    departures: BTreeSet<i32>,
    unclassified: BTreeSet<i32>,
}

impl MarketReferences {
    fn record(&mut self, row: &[u8], staff_count: u64, club_count: u64) {
        let valid = |id, count| u64::try_from(id).is_ok_and(|id| id < count);
        match row.len() {
            38 => {
                // A vacancy stores three staff references and the club with the opening.
                self.staff.extend(
                    [2, 6, 10]
                        .map(|offset| i32_at(row, offset))
                        .into_iter()
                        .filter(|&id| valid(id, staff_count)),
                );
                let club = i32_at(row, 14);
                if valid(club, club_count) {
                    self.clubs.insert(club);
                }
            }
            6 | 4 => {
                // Both pending departures and board ultimatums apply to the club's current manager.
                let club = i32_at(row, row.len() - 4);
                if valid(club, club_count) {
                    self.clubs.insert(club);
                    self.departures.insert(club);
                }
            }
            25 => {
                // A suspension appeal starts with the player, followed by its outcome and dates.
                let staff = i32_at(row, 0);
                if valid(staff, staff_count) {
                    self.staff.insert(staff);
                }
            }
            _ => self.unclassified.extend(
                row.windows(4)
                    .map(|bytes| i32_at(bytes, 0))
                    .filter(|&id| valid(id, staff_count.max(club_count))),
            ),
        }
    }

    fn blocks_swap(&self, staff: i32, club: i32) -> bool {
        self.staff.contains(&staff)
            || self.clubs.contains(&club)
            || self.unclassified.contains(&staff)
            || self.unclassified.contains(&club)
    }
}

struct ManagerVacancy {
    offset: u64,
    candidate: i32,
    scheduled: Date,
}

pub(super) struct ManagerAppointment {
    pub(super) staff: i32,
    pub(super) scheduled: Date,
    pub(super) end: Date,
    pub(super) wage: i32,
    pub(super) patches: Vec<Patch>,
}

pub(super) struct ManagerSwap {
    pub(super) clubs: [i32; 2],
    managers: [i32; 2],
    pub(super) patches: Vec<Patch>,
}

impl ManagerMarket {
    pub(super) fn read(input: &mut BufReader<File>, index: &Index) -> Result<Option<Self>> {
        let (Ok(board), Ok(clubs), Ok(nations), Ok(staff)) = (
            index.block("man_conf.dat"),
            index.block("club.dat"),
            index.block("nat_club.dat"),
            index.block("staff.dat"),
        ) else {
            return Ok(None);
        };
        if board.size < 4 || !nations.size.is_multiple_of(CLUB_SIZE as u64) {
            return Ok(None);
        }
        let count = (clubs.size + nations.size) / CLUB_SIZE as u64;
        let Some(lists_start) = count
            .checked_mul(BOARD_ROW_SIZE as u64)
            .and_then(|size| size.checked_add(4))
        else {
            return Ok(None);
        };
        if lists_start > board.size {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(board.offset))?;
        let mut count_bytes = [0; 4];
        input.read_exact(&mut count_bytes)?;
        if u64::from(u32_at(&count_bytes, 0)) != count {
            return Ok(None);
        }
        let staff_count = staff.size / STAFF_SIZE as u64;
        let max_id = staff_count.max(count);
        input.seek(SeekFrom::Start(board.offset + lists_start))?;
        let mut remaining = board.size - lists_start;
        let mut references = MarketReferences::default();
        let mut vacancies = BTreeMap::new();
        for width in MANAGEMENT_LIST_SIZES {
            if remaining < 4 {
                return Ok(None);
            }
            input.read_exact(&mut count_bytes)?;
            remaining -= 4;
            let records = u64::from(u32_at(&count_bytes, 0));
            let size = records * width as u64;
            if records > max_id || size > remaining {
                return Ok(None);
            }
            let mut row = [0; MANAGEMENT_LIST_SIZES[0]];
            for _ in 0..records {
                let offset = input.stream_position()?;
                input.read_exact(&mut row[..width])?;
                references.record(&row[..width], staff_count, count);
                if width == 38 {
                    let club = i32_at(&row, 14);
                    let candidate = i32_at(&row, 6);
                    let scheduled = Date::decode(row[22..30].try_into().unwrap());
                    let ordinary = row[..2] == [0; 2]
                        && i32_at(&row, 2) == -1
                        && i32_at(&row, 10) == -1
                        && u64::try_from(candidate).is_ok_and(|id| id < staff_count);
                    let vacancy = scheduled
                        .filter(|_| ordinary)
                        .map(|scheduled| ManagerVacancy {
                            offset,
                            candidate,
                            scheduled,
                        });
                    vacancies
                        .entry(club)
                        .and_modify(|slot| *slot = None)
                        .or_insert(vacancy);
                }
            }
            remaining -= size;
        }
        Ok((remaining == 0).then_some(Self {
            board: Block {
                offset: board.offset + 4,
                size: lists_start - 4,
            },
            references,
            managers: BTreeMap::new(),
            swap: None,
            vacancies,
            appointments: BTreeMap::new(),
        }))
    }

    pub(super) fn board_offset(&self, club: i32) -> Option<u64> {
        let offset = u64::try_from(club)
            .ok()?
            .checked_mul(BOARD_ROW_SIZE as u64)?;
        (offset.checked_add(BOARD_ROW_SIZE as u64)? <= self.board.size)
            .then_some(self.board.offset + offset)
    }

    pub(in crate::session) fn record_staff(
        &mut self,
        staff_offset: u64,
        row: &[u8; STAFF_SIZE],
        links: Option<[i32; 2]>,
        today: Date,
    ) {
        let id = i32_at(row, 0);
        let club = i32_at(row, STAFF_CLUB_OFFSET);
        if row[STAFF_JOB] != MANAGER_JOB
            || links != Some([-1, -1])
            || club < 0
            || i32_at(row, NATIONAL_JOB) != -1
            || i32_at(row, STAFF_PLAYER_OFFSET) != -1
            || self.references.blocks_swap(id, club)
        {
            return;
        }
        let start = row[START_OFFSET..END_OFFSET].try_into().unwrap();
        let end = row[END_OFFSET..END_OFFSET + 8].try_into().unwrap();
        if Date::decode(start).is_some_and(|start| start <= today)
            && Date::decode(end).is_some_and(|end| end > today)
        {
            self.managers.insert(
                id,
                Manager {
                    club,
                    staff_offset,
                    start,
                },
            );
        }
    }

    fn eligible(&self, club: &Club) -> Option<&Manager> {
        let manager = self.managers.get(&club.manager)?;
        (club.indexed && club.nation >= 0 && manager.club == club.id).then_some(manager)
    }

    fn vacancy(&self, club: i32, today: Date) -> Option<&ManagerVacancy> {
        let vacancy = self.vacancies.get(&club)?.as_ref()?;
        (vacancy.scheduled >= today
            && !self.references.departures.contains(&club)
            && !self.references.unclassified.contains(&club)
            && !self.appointments.contains_key(&club))
        .then_some(vacancy)
    }

    pub(super) fn allows_candidate(&self, staff: i32) -> bool {
        !self.references.staff.contains(&staff)
            && !self.references.unclassified.contains(&staff)
            && !self.appointments.values().any(|edit| edit.staff == staff)
    }

    pub(in crate::session) fn incoming_manager(&self, club: i32) -> Option<i32> {
        let swap = self.swap.as_ref()?;
        let side = swap.clubs.iter().position(|&id| id == club)?;
        Some(swap.managers[1 - side])
    }
}

impl Session {
    pub(super) fn saved_manager_terms(
        &mut self,
        id: i32,
        club: i32,
    ) -> Result<Option<(i32, Date)>> {
        let Some(owner) = self.club(club) else {
            return Ok(None);
        };
        let Some(manager) = self
            .club_profiles
            .managers
            .as_ref()
            .and_then(|market| market.eligible(owner))
            .filter(|_| owner.manager == id)
        else {
            return Ok(None);
        };
        let offset = manager.staff_offset;
        let mut terms = [0; 12];
        self.source
            .seek(SeekFrom::Start(offset + END_OFFSET as u64))?;
        self.source.read_exact(&mut terms)?;
        let wage = i32_at(&terms, 8);
        let end = Date::decode(terms[..8].try_into().unwrap());
        Ok(end.filter(|_| wage >= 0).map(|end| (wage, end)))
    }

    pub(super) fn manager_appointment_available(&mut self, staff: i32) -> Result<bool> {
        let (Some(today), Some(market), Some(person), Some(block)) = (
            self.current_date,
            self.club_profiles.managers.as_ref(),
            self.person(staff),
            self.club_profiles.staff_block,
        ) else {
            return Ok(false);
        };
        if !person.unattached
            || person.job != MANAGER_JOB
            || person.record_player.is_some()
            || !market.allows_candidate(staff)
            || u64::try_from(staff).unwrap_or(u64::MAX)
                >= (block.size / STAFF_SIZE as u64)
                    .saturating_sub(super::super::HUMAN_MANAGER_SLOTS)
            || self.club_profiles.save_version.is_none()
        {
            return Ok(false);
        }
        let unavailable = || invalid("Nomeação de treinador indisponível.");
        let Ok((_, row)) = self.read_staff_role_record(-1, staff, MANAGER_JOB, unavailable) else {
            return Ok(false);
        };
        if i32_at(&row, NATIONAL_JOB) != -1
            || i32_at(&row, 105) < 0
            || Date::decode(row[16..24].try_into().unwrap()).is_none_or(|birth| birth >= today)
            || i32_at(&row, 26) < 0
        {
            return Ok(false);
        }
        Ok(self.staff_hire_link(staff)?.is_some())
    }

    fn manager_appointment_club(&self, id: i32) -> Option<&ManagerVacancy> {
        let club = self.club(id)?;
        if !club.indexed
            || club.nation < 0
            || club.manager != -1
            || self.club_profiles.has_staff_role_exchange(id)
            || !self.club_profiles.has_league_file(club.division)
            || club.has_linked_team
                && self.club_links.get(&id).is_none_or(|link| {
                    !link.is_senior
                        || self
                            .club(link.partner)
                            .is_none_or(|partner| partner.manager != -1)
                })
        {
            return None;
        }
        self.club_profiles
            .managers
            .as_ref()?
            .vacancy(id, self.current_date?)
    }

    pub fn find_manager_appointment_clubs(
        &mut self,
        staff: i32,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<ClubOption>> {
        if !self.manager_appointment_available(staff)? {
            return Ok(Page {
                total: 0,
                items: Vec::new(),
            });
        }
        let query = fold_search(query);
        Ok(super::page(
            self.clubs.iter().filter_map(|club| {
                if !super::matches_query(&club.search, &query) {
                    return None;
                }
                let vacancy = self.manager_appointment_club(club.id)?;
                Some(ClubOption {
                    id: club.id,
                    label: club.name.clone(),
                    detail: Some(vacancy.scheduled.iso()),
                })
            }),
            start,
            limit.min(100),
        ))
    }

    pub fn stage_manager_appointment(
        &mut self,
        id: i32,
        staff: i32,
        wage: i32,
        end: &str,
    ) -> Result<()> {
        let unavailable =
            || invalid("Nomeação de treinador indisponível.").at("staff_manager_appointment");
        if !(0..=crate::contracts::MAX_WAGE).contains(&wage)
            || !self.manager_appointment_available(staff)?
        {
            return Err(unavailable());
        }
        let vacancy = self.manager_appointment_club(id).ok_or_else(unavailable)?;
        let (candidate, scheduled, vacancy_offset) =
            (vacancy.candidate, vacancy.scheduled, vacancy.offset);
        let end = Date::parse(end)
            .ok()
            .filter(|end| (2..=i32::from(i16::MAX)).contains(&end.days_since(scheduled)))
            .ok_or_else(unavailable)?;
        let (staff_offset, row) =
            self.read_staff_role_record(-1, staff, MANAGER_JOB, unavailable)?;
        let mut patches = vec![Patch::bytes(
            vacancy_offset + 6,
            candidate.to_le_bytes(),
            staff.to_le_bytes(),
        )];
        for (offset, before, after) in [
            (70, &row[70..78], end.encode().to_vec()),
            (78, &row[78..82], wage.to_le_bytes().to_vec()),
        ] {
            if before != after {
                patches.push(Patch {
                    offset: staff_offset + offset,
                    before: before.into(),
                    after: after.into(),
                });
            }
        }
        self.club_profiles
            .managers
            .as_mut()
            .unwrap()
            .appointments
            .insert(
                id,
                ManagerAppointment {
                    staff,
                    scheduled,
                    end,
                    wage,
                    patches,
                },
            );
        Ok(())
    }

    pub(super) fn can_swap_manager(&self, club: &Club) -> bool {
        let eligible_link = !club.has_linked_team
            || self.club_links.get(&club.id).is_some_and(|link| {
                link.is_senior
                    && self
                        .club(link.partner)
                        .is_some_and(|team| team.manager == -1)
            });
        eligible_link
            && self
                .club_profiles
                .managers
                .as_ref()
                .is_some_and(|market| market.swap.is_none() && market.eligible(club).is_some())
            && self.club_profiles.has_league_file(club.division)
    }

    pub fn find_club_manager_swaps(
        &self,
        id: i32,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<ClubOption>> {
        let club = self.profile_club(id)?;
        let mut items = Vec::new();
        let mut total = 0;
        if self.can_swap_manager(club) {
            let query = fold_search(query);
            for other in &self.clubs {
                if other.id == id || other.nation != club.nation || !self.can_swap_manager(other) {
                    continue;
                }
                let Some(manager) = self.person(other.manager) else {
                    continue;
                };
                if !other.search.contains(&query) && !fold_search(&manager.name).contains(&query) {
                    continue;
                }
                if total >= start && items.len() < limit.min(100) {
                    items.push(ClubOption {
                        id: other.id,
                        label: other.name.clone(),
                        detail: Some(manager.name.clone()),
                    });
                }
                total += 1;
            }
        }
        Ok(Page { total, items })
    }

    pub fn stage_club_manager_swap(&mut self, id: i32, other: i32) -> Result<()> {
        let unavailable = || {
            invalid("Escolha outro clube elegível do mesmo país para trocar os treinadores.")
                .at("manager_swap")
        };
        let clubs = [self.profile_club(id)?, self.profile_club(other)?];
        if id == other
            || clubs[0].nation != clubs[1].nation
            || !clubs.iter().all(|club| self.can_swap_manager(club))
        {
            return Err(unavailable());
        }
        let today = self.current_date.ok_or_else(unavailable)?.encode();
        let market = self
            .club_profiles
            .managers
            .as_ref()
            .ok_or_else(unavailable)?;
        let managers = clubs.map(|club| club.manager);
        let mut patches = Vec::with_capacity(6);
        for (i, club) in clubs.into_iter().enumerate() {
            let other = clubs[1 - i];
            let manager = market.eligible(club).ok_or_else(unavailable)?;
            patches.extend([
                Patch::bytes(
                    club.offset + MANAGER_SLOT as u64,
                    club.manager.to_le_bytes(),
                    other.manager.to_le_bytes(),
                ),
                Patch::bytes(
                    manager.staff_offset + STAFF_CLUB_OFFSET as u64,
                    club.id.to_le_bytes(),
                    other.id.to_le_bytes(),
                ),
                Patch::bytes(
                    manager.staff_offset + START_OFFSET as u64,
                    manager.start,
                    today,
                ),
            ]);
        }
        self.club_profiles.managers.as_mut().unwrap().swap = Some(ManagerSwap {
            clubs: [id, other],
            managers,
            patches,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::MarketReferences;

    #[test]
    fn manager_market_distinguishes_staff_clubs_and_vacancy_scores() {
        let mut references = MarketReferences::default();
        let mut vacancy = [0; 38];
        for (offset, id) in [(2, 10i32), (6, 11), (10, 12), (14, 13), (18, 14)] {
            vacancy[offset..offset + 4].copy_from_slice(&id.to_le_bytes());
        }
        references.record(&vacancy, 100, 100);
        references.record(&[1, 0, 15, 0, 0, 0], 100, 100);
        references.record(&16i32.to_le_bytes(), 100, 100);
        let mut unclassified = [0; 14];
        unclassified[..4].copy_from_slice(&17i32.to_le_bytes());
        references.record(&unclassified, 100, 100);
        let mut appeal = [0; 25];
        appeal[..4].copy_from_slice(&18i32.to_le_bytes());
        appeal[13..17].copy_from_slice(&19i32.to_le_bytes());
        references.record(&appeal, 100, 100);

        assert!(references.blocks_swap(10, 50));
        assert!(references.blocks_swap(11, 50));
        assert!(references.blocks_swap(12, 50));
        assert!(references.blocks_swap(50, 13));
        assert!(references.blocks_swap(50, 15));
        assert!(!references.blocks_swap(16, 50));
        assert!(references.blocks_swap(50, 16));
        assert!(references.blocks_swap(17, 50));
        assert!(references.blocks_swap(50, 17));
        assert!(references.blocks_swap(18, 50));
        assert!(!references.blocks_swap(50, 18));
        assert!(!references.blocks_swap(19, 19));
        assert!(!references.blocks_swap(13, 10));
        assert!(!references.blocks_swap(14, 14));
    }
}
