use super::super::{
    CLUB_SIZE, Club, Date, Patch, STAFF_CLUB_OFFSET, STAFF_PLAYER_OFFSET, STAFF_SIZE, Session,
    fold_search,
};
use super::{ClubOption, MANAGER_SLOT, STAFF_JOB};
use crate::{Block, Index, Page, Result, i32_at, invalid, u32_at};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom, Write},
};

pub(super) const BOARD_ROW_SIZE: usize = 73;
const MANAGEMENT_LIST_SIZES: [usize; 5] = [38, 6, 14, 4, 25];
const MANAGER_JOB: u8 = 5;
const NATIONAL_JOB: usize = 36;
const START_OFFSET: usize = 62;
const END_OFFSET: usize = 70;
const HISTORY_EVENT_SIZE: usize = 57;
const HISTORY_NEXT: usize = 53;

fn matches_national_team(name: &str, query: &str) -> bool {
    let name = fold_search(name);
    name.contains(query)
        || match name.as_str() {
            "brazil" => "brasil".contains(query),
            "brasil" => "brazil".contains(query),
            _ => false,
        }
}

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
    national_vacancies: BTreeMap<i32, Option<ManagerVacancy>>,
    contract_free_national_managers: BTreeSet<i32>,
    pub(super) national_appointment: Option<NationalAppointment>,
    departure_queue: MarketList,
    vacancy_queue: MarketList,
    staff_history: Option<StaffHistory>,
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

pub(super) struct NationalAppointment {
    pub(super) club: i32,
    pub(super) team: String,
    pub(super) action: NationalAction,
}

pub(super) enum NationalAction {
    Offer {
        scheduled: Date,
        patch: Patch,
    },
    Departure {
        team: i32,
        incumbent: String,
    },
    Replacement {
        incumbent: String,
        vacancy: [u8; 38],
        event: [u8; HISTORY_EVENT_SIZE],
        patches: Vec<Patch>,
    },
}

#[derive(Clone, Copy)]
struct MarketList {
    block: Block,
    entry: u64,
    count_at: u64,
    count: u32,
}

#[derive(Clone, Copy)]
struct StaffHistory {
    block: Block,
    entry: u64,
    staff_pairs: u64,
    staff_count: u64,
}

impl StaffHistory {
    fn read(index: &Index, staff_count: u64, club_count: u64) -> Option<Self> {
        let block = index.block("staff history.tmp").ok()?;
        let records = index.block("staff records.dat").ok()?;
        let pairs = staff_count.checked_add(club_count)?.checked_mul(8)?;
        let prefix = records.size.checked_sub(pairs.checked_add(4)?)?;
        // In this format the two arrays follow the 210-byte staff statistics.
        if !prefix.is_multiple_of(210) || prefix == 0 {
            return None;
        }
        Some(Self {
            block,
            entry: index.entry_offset("staff history.tmp"),
            staff_pairs: records.offset + prefix,
            staff_count,
        })
    }

    fn stage(
        self,
        source: &mut BufReader<File>,
        staff: i32,
        team: i32,
        today: Date,
    ) -> Result<Option<([u8; HISTORY_EVENT_SIZE], [Patch; 2])>> {
        let Some(staff) = u64::try_from(staff)
            .ok()
            .filter(|&id| id < self.staff_count)
        else {
            return Ok(None);
        };
        let pair_offset = self.staff_pairs + staff * 8;
        let mut pair = [0; 8];
        source.seek(SeekFrom::Start(pair_offset))?;
        source.read_exact(&mut pair)?;
        let (head, tail) = (i32_at(&pair, 0), i32_at(&pair, 4));
        let mut cursor = head;
        let mut prior = None;
        let mut row = [0; HISTORY_EVENT_SIZE];
        while let Ok(offset) = u64::try_from(cursor) {
            if offset + HISTORY_EVENT_SIZE as u64 > self.block.size
                || prior.is_some_and(|prior| offset < prior + HISTORY_EVENT_SIZE as u64)
            {
                return Ok(None);
            }
            source.seek(SeekFrom::Start(self.block.offset + offset))?;
            source.read_exact(&mut row)?;
            prior = Some(offset);
            cursor = i32_at(&row, HISTORY_NEXT);
        }
        if cursor != -1 || prior != u64::try_from(tail).ok() || (prior.is_none() && tail != -1) {
            return Ok(None);
        }
        let Ok(new_offset) = i32::try_from(self.block.size) else {
            return Ok(None);
        };
        let next = prior.map_or(pair_offset, |offset| {
            self.block.offset + offset + HISTORY_NEXT as u64
        });
        let mut event = [0; HISTORY_EVENT_SIZE];
        event[..8].copy_from_slice(&today.encode());
        event[8..12].copy_from_slice(&team.to_le_bytes());
        event[12] = 0x96;
        event[13] = 2;
        event[HISTORY_NEXT..].fill(255);
        Ok(Some((
            event,
            [
                Patch::bytes(next, (-1_i32).to_le_bytes(), new_offset.to_le_bytes()),
                Patch::bytes(
                    pair_offset + 4,
                    tail.to_le_bytes(),
                    new_offset.to_le_bytes(),
                ),
            ],
        )))
    }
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
        let mut national_vacancies = BTreeMap::new();
        let domestic_count = clubs.size / CLUB_SIZE as u64;
        let mut departure_queue = None;
        let mut vacancy_queue = None;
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
            if width == 6 || width == 38 {
                let list = MarketList {
                    block: board,
                    entry: index.entry_offset("man_conf.dat"),
                    count_at: input.stream_position()? - 4,
                    count: records as u32,
                };
                if width == 6 {
                    departure_queue = Some(list);
                } else {
                    vacancy_queue = Some(list);
                }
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
                    if u64::try_from(club).is_ok_and(|id| (domestic_count..count).contains(&id)) {
                        let previous = i32_at(&row, 10);
                        let known = row[0] == 1
                            && row[1] <= 1
                            && (previous == -1
                                || u64::try_from(previous)
                                    .is_ok_and(|id| id < staff_count.saturating_sub(16)))
                            && [i32_at(&row, 2), candidate]
                                .into_iter()
                                .all(|id| u64::try_from(id).is_ok_and(|id| id < staff_count));
                        // The market compares the ordinal and year, then
                        // processes the vacancy after that day has passed.
                        let vacancy = Date::from_calendar_ordinal(row[22..26].try_into().unwrap())
                            .and_then(Date::next_day)
                            .filter(|_| known)
                            .map(|scheduled| ManagerVacancy {
                                offset,
                                candidate,
                                scheduled,
                            });
                        national_vacancies
                            .entry(club)
                            .and_modify(|slot| *slot = None)
                            .or_insert(vacancy);
                    }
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
            national_vacancies,
            contract_free_national_managers: BTreeSet::new(),
            national_appointment: None,
            departure_queue: departure_queue.unwrap(),
            vacancy_queue: vacancy_queue.unwrap(),
            staff_history: StaffHistory::read(index, staff_count, count),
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
        if i32_at(row, NATIONAL_JOB) >= 0 && row[40] == MANAGER_JOB && links == Some([-1, -1]) {
            self.contract_free_national_managers.insert(id);
        }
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

fn append_market_row(
    source: &mut BufReader<File>,
    output: &mut File,
    length: u64,
    edits: &mut Vec<Patch>,
    list: MarketList,
    row: &[u8],
) -> Result<u64> {
    let unavailable = || invalid("Proposta de seleção indisponível.");
    let count_at = list
        .count_at
        .checked_sub(list.block.offset)
        .ok_or_else(unavailable)?;
    let count = list.count.checked_add(1).ok_or_else(unavailable)?;
    let insertion = count_at + 4 + u64::from(list.count) * row.len() as u64;
    let after = append_block_row(
        source,
        output,
        length,
        edits,
        (list.block, list.entry),
        insertion,
        row,
    )?;
    edits.push(Patch::number(length + count_at, list.count, count));
    Ok(after)
}

fn append_block_row(
    source: &mut BufReader<File>,
    output: &mut File,
    length: u64,
    edits: &mut Vec<Patch>,
    indexed_block: (Block, u64),
    insertion: u64,
    row: &[u8],
) -> Result<u64> {
    let (block, entry) = indexed_block;
    let unavailable = || invalid("Proposta de seleção indisponível.");
    let offset = u32::try_from(length).map_err(|_| unavailable())?;
    let added = row.len() as u64;
    let size = u32::try_from(block.size + added).map_err(|_| unavailable())?;
    let rest = block.size.checked_sub(insertion).ok_or_else(unavailable)?;
    source.seek(SeekFrom::Start(block.offset))?;
    output.seek(SeekFrom::Start(length))?;
    if io::copy(&mut source.by_ref().take(insertion), output)? != insertion {
        return Err(unavailable());
    }
    output.write_all(row)?;
    if io::copy(&mut source.by_ref().take(rest), output)? != rest {
        return Err(unavailable());
    }
    let mut actual = vec![0; row.len()];
    output.seek(SeekFrom::Start(length + insertion))?;
    output.read_exact(&mut actual)?;
    if actual != row {
        return Err(unavailable());
    }
    for edit in edits.iter_mut() {
        if let Some(relative) = edit
            .offset
            .checked_sub(block.offset)
            .filter(|&pos| pos < block.size)
        {
            edit.offset = length + relative + if relative >= insertion { added } else { 0 };
        }
    }
    edits.extend([
        Patch::number(entry, block.offset as u32, offset),
        Patch::number(entry + 4, block.size as u32, size),
    ]);
    Ok(length + u64::from(size))
}

impl Session {
    fn national_offer_context(&mut self) -> Result<Option<(i32, i32, Date, Date)>> {
        let Some(today) = self.current_date else {
            return Ok(None);
        };
        let (club, staff) = {
            let mut clubs = self.managed_clubs();
            let Some(club) = clubs.next() else {
                return Ok(None);
            };
            if !club.indexed || clubs.next().is_some() {
                return Ok(None);
            }
            (club.id, club.manager)
        };
        let Some(market) = &self.club_profiles.managers else {
            return Ok(None);
        };
        if market.national_appointment.is_some()
            || market.references.blocks_swap(staff, club)
            || self
                .national_teams
                .as_ref()
                .is_none_or(|teams| teams.has_manager(staff))
        {
            return Ok(None);
        }
        let unavailable = || invalid("Proposta de seleção indisponível.");
        if self
            .person(staff)
            .is_none_or(|person| person.job != MANAGER_JOB)
        {
            return Ok(None);
        }
        let (_, row) = self.read_staff_role_record(club, staff, MANAGER_JOB, unavailable)?;
        let Some(start) = Date::decode(row[START_OFFSET..END_OFFSET].try_into().unwrap()) else {
            return Ok(None);
        };
        Ok(
            (start <= today && i32_at(&row, NATIONAL_JOB) == -1 && row[40] == 0 && row[95] != 0)
                .then_some((club, staff, today, start)),
        )
    }

    fn national_offer_options(
        &self,
        today: Date,
        start: Date,
    ) -> impl Iterator<Item = (i32, &str, &ManagerVacancy)> {
        self.club_profiles.managers.iter().flat_map(move |market| {
            market
                .national_vacancies
                .iter()
                .filter_map(move |(&id, vacancy)| {
                    let vacancy = vacancy.as_ref()?;
                    let team = self.national_teams.as_ref()?.vacant_senior_team(id)?;
                    (vacancy.scheduled >= today
                        && vacancy.scheduled.days_since(start) >= 90
                        && !market.references.departures.contains(&id))
                    .then_some((id, team, vacancy))
                })
        })
    }

    fn national_departure_options(&self) -> impl Iterator<Item = (i32, &str, i32, &str)> {
        let market = self.club_profiles.managers.as_ref();
        self.national_teams.iter().flat_map(move |teams| {
            teams
                .senior_managers()
                .filter_map(move |(id, name, staff, country)| {
                    let market = market?;
                    let person = self.person(staff)?;
                    (!market.national_vacancies.contains_key(&id)
                        && self.countries.iter().any(|nation| {
                            nation.id == country && nation.national_management_rating > 150
                        })
                        && !market.references.blocks_swap(staff, id)
                        && !u64::try_from(staff)
                            .is_ok_and(|id| self.human_staff_range.contains(&id))
                        && (person.club.is_none()
                            || market.contract_free_national_managers.contains(&staff))
                        && person.record_player.is_none())
                    .then_some((id, name, staff, person.name.as_str()))
                })
        })
    }

    pub fn find_national_manager_offers(
        &mut self,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Result<Page<ClubOption>> {
        let mut matches = Vec::new();
        if let Some((_, _, today, began)) = self.national_offer_context()? {
            let query = fold_search(query);
            matches.extend(
                self.national_offer_options(today, began)
                    .filter(|(_, name, _)| matches_national_team(name, &query))
                    .map(|(id, name, vacancy)| ClubOption {
                        id,
                        label: name.to_owned(),
                        detail: Some(vacancy.scheduled.iso()),
                    }),
            );
            if today.days_since(began) >= 90 {
                matches.extend(
                    self.national_departure_options()
                        .filter(|(_, name, _, _)| matches_national_team(name, &query))
                        .map(|(id, name, _, incumbent)| ClubOption {
                            id,
                            label: name.to_owned(),
                            detail: Some(incumbent.to_owned()),
                        }),
                );
            }
            matches.sort_by_cached_key(|option| (fold_search(&option.label), option.id));
        }
        Ok(Page {
            total: matches.len(),
            items: matches.into_iter().skip(start).take(limit).collect(),
        })
    }

    pub fn stage_national_manager_offer(&mut self, id: i32) -> Result<()> {
        let unavailable = || invalid("Proposta de seleção indisponível.");
        let (club, staff, today, start) = self.national_offer_context()?.ok_or_else(unavailable)?;
        let (team, action) = if let Some((_, team, vacancy)) = self
            .national_offer_options(today, start)
            .find(|(team, _, _)| *team == id)
        {
            (
                team.to_owned(),
                NationalAction::Offer {
                    scheduled: vacancy.scheduled,
                    patch: Patch::bytes(
                        vacancy.offset + 6,
                        vacancy.candidate.to_le_bytes(),
                        staff.to_le_bytes(),
                    ),
                },
            )
        } else {
            if today.days_since(start) < 90 {
                return Err(unavailable());
            }
            let (_, team, outgoing, incumbent) = self
                .national_departure_options()
                .find(|(team, _, _, _)| *team == id)
                .ok_or_else(unavailable)?;
            let (team, incumbent) = (team.to_owned(), incumbent.to_owned());
            let block = self.club_profiles.staff_block.ok_or_else(unavailable)?;
            let relative = u64::try_from(outgoing)
                .ok()
                .and_then(|id| id.checked_mul(STAFF_SIZE as u64))
                .filter(|offset| {
                    offset
                        .checked_add(STAFF_SIZE as u64)
                        .is_some_and(|end| end <= block.size)
                })
                .ok_or_else(unavailable)?;
            let mut row = [0; STAFF_SIZE];
            self.source.seek(SeekFrom::Start(block.offset + relative))?;
            self.source.read_exact(&mut row)?;
            let incumbent_club = i32_at(&row, STAFF_CLUB_OFFSET);
            if i32_at(&row, 0) != outgoing
                || i32_at(&row, NATIONAL_JOB) != id
                || (incumbent_club != -1
                    && (self.club(incumbent_club).is_none()
                        || !self.club_profiles.managers.as_ref().is_some_and(|market| {
                            market.contract_free_national_managers.contains(&outgoing)
                        })))
                || row[40] != MANAGER_JOB
            {
                return Err(unavailable());
            }
            let market = self.club_profiles.managers.as_ref().unwrap();
            let replacement = self.club_profiles.uses_installation_club_names()
                && market.contract_free_national_managers.contains(&outgoing);
            let history = market.staff_history.filter(|_| replacement);
            let team_slot = self
                .national_teams
                .as_ref()
                .and_then(|teams| teams.manager_slot(id, outgoing));
            let action = if let (Some(history), Some(team_slot)) = (history, team_slot)
                && let Some((event, history_patches)) =
                    history.stage(&mut self.source, outgoing, id, today)?
            {
                let mut vacancy = [0; 38];
                // The human branch consumes this row and computes a new AI shortlist.
                vacancy[..2].copy_from_slice(&[1, 1]);
                vacancy[2..6].copy_from_slice(&outgoing.to_le_bytes());
                vacancy[6..10].copy_from_slice(&staff.to_le_bytes());
                vacancy[10..14].copy_from_slice(&outgoing.to_le_bytes());
                vacancy[14..18].copy_from_slice(&id.to_le_bytes());
                vacancy[22..30].copy_from_slice(&today.encode());
                vacancy[30..38].copy_from_slice(&today.encode());
                let mut patches = Vec::from(history_patches);
                patches.extend([
                    Patch::bytes(
                        block.offset + relative + NATIONAL_JOB as u64,
                        id.to_le_bytes(),
                        (-1_i32).to_le_bytes(),
                    ),
                    Patch::bytes(
                        block.offset + relative + 41,
                        row[41..49].try_into().unwrap(),
                        today.encode(),
                    ),
                    Patch::bytes(team_slot, outgoing.to_le_bytes(), (-1_i32).to_le_bytes()),
                ]);
                NationalAction::Replacement {
                    incumbent,
                    vacancy,
                    event,
                    patches,
                }
            } else {
                NationalAction::Departure {
                    team: id,
                    incumbent,
                }
            };
            (team, action)
        };
        self.club_profiles
            .managers
            .as_mut()
            .unwrap()
            .national_appointment = Some(NationalAppointment { club, team, action });
        Ok(())
    }

    pub(in crate::session) fn export_national_manager_change(
        &mut self,
        output: &mut File,
        length: u64,
        edits: &mut Vec<Patch>,
    ) -> Result<u64> {
        let Some(market) = &self.club_profiles.managers else {
            return Ok(length);
        };
        let Some(appointment) = &market.national_appointment else {
            return Ok(length);
        };
        match &appointment.action {
            NationalAction::Offer { .. } => Ok(length),
            NationalAction::Departure { team, .. } => {
                // The game's daily market closes the incumbent's job and opens the vacancy.
                let mut row = [1, 0, 0, 0, 0, 0];
                row[2..].copy_from_slice(&team.to_le_bytes());
                append_market_row(
                    &mut self.source,
                    output,
                    length,
                    edits,
                    market.departure_queue,
                    &row,
                )
            }
            NationalAction::Replacement { vacancy, event, .. } => {
                let history = market
                    .staff_history
                    .ok_or_else(|| invalid("Proposta de seleção indisponível."))?;
                let length = append_market_row(
                    &mut self.source,
                    output,
                    length,
                    edits,
                    market.vacancy_queue,
                    vacancy,
                )?;
                append_block_row(
                    &mut self.source,
                    output,
                    length,
                    edits,
                    (history.block, history.entry),
                    history.block.size,
                    event,
                )
            }
        }
    }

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
    use super::{MarketReferences, matches_national_team};

    #[test]
    fn finds_brazil_using_either_localized_name() {
        assert!(matches_national_team("Brazil", "brasil"));
        assert!(matches_national_team("Brasil", "braz"));
        assert!(matches_national_team("Portugal", "port"));
        assert!(!matches_national_team("Portugal", "brasil"));
    }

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
