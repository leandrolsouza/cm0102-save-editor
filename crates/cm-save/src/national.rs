use crate::{
    Block, Index, Result,
    call_up_calendar::{CallUpCalendar, ClubCountChanges},
    contracts::{LINK_SIZE, LINK_START},
    date::Date,
    i32_at, invalid, latin1,
    session::{Patch, visit_rows},
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
};

const TEAM_SIZE: usize = 581;
const NATION_SIZE: u64 = 290;
const TEAM_NATION_OFFSET: usize = 83;
const ROSTER: std::ops::Range<usize> = 215..415;
const STAFF_SIZE: usize = 110;
const SELECTION_SIZE: usize = 145;
const NATION_STATE_SIZE: u64 = 110;
const ELIGIBILITY_FLAGS_OFFSET: u64 = 12;
const PRIMARY_ONLY: u8 = 2;

pub enum CallUp<'a> {
    Free,
    Selected { team: &'a str, squad: NationalSquad },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NationalSquad {
    Senior,
    B,
    Under21,
}

impl NationalSquad {
    fn index(self) -> usize {
        match self {
            Self::Senior => 0,
            Self::B => 1,
            Self::Under21 => 2,
        }
    }

    fn flags(self) -> u8 {
        match self {
            Self::B => 8,
            Self::Senior | Self::Under21 => 4,
        }
    }
}

struct Team {
    name: String,
    youth_label: Option<String>,
    b_label: String,
    country: i32,
    manager: i32,
    offset: u64,
    roster: [i32; 50],
}

impl Team {
    fn squad(&self, flags: u8) -> Option<NationalSquad> {
        match (self.youth_label.is_some(), flags & 12) {
            (false, 4) => Some(NationalSquad::Senior),
            (false, 8) => Some(NationalSquad::B),
            (true, 4) => Some(NationalSquad::Under21),
            _ => None,
        }
    }

    fn option_name(&self, squad: NationalSquad) -> &str {
        match squad {
            NationalSquad::Senior => &self.name,
            NationalSquad::B => &self.b_label,
            NationalSquad::Under21 => self.youth_label.as_deref().unwrap_or(&self.name),
        }
    }
}

pub(crate) struct NationalTeams {
    teams: HashMap<i32, Team>,
    members: HashMap<i32, Option<i32>>,
    editing: Option<Editing>,
}

struct Editing {
    squads: Vec<[SquadSchedule; 3]>,
    duty: HashSet<i32>,
    calendar: Option<CallUpCalendar>,
    tactics: Block,
    club_count: u64,
    staff: Block,
    nationality_flags: Option<(u64, Vec<u8>)>,
    portugal: Option<i32>,
}

#[derive(Clone, Copy, Default)]
struct SquadSchedule {
    limit: u8,
    protected: bool,
    end: Option<Date>,
}

type Roster = [Option<(i32, NationalSquad)>; 50];
type ScheduledRoster = (NationalSquad, Roster, Vec<Date>);

#[derive(Clone, Copy)]
pub(crate) struct CallUpChange {
    pub staff: i32,
    pub from: i32,
    pub to: i32,
    pub moving_club: bool,
}

#[derive(Default)]
pub(crate) struct CallUpPlan {
    pub patches: Vec<Patch>,
    pub club_counts: ClubCountChanges,
}

impl NationalTeams {
    pub fn read(
        input: &mut BufReader<File>,
        index: &Index,
        today: Option<Date>,
    ) -> Result<Option<Self>> {
        let (Ok(nations), Ok(teams)) = (index.block("nation.dat"), index.block("nat_club.dat"))
        else {
            return Ok(None);
        };
        let count = nations.size / NATION_SIZE;
        if count == 0
            || !nations.size.is_multiple_of(NATION_SIZE)
            || count.checked_mul(2 * TEAM_SIZE as u64) != Some(teams.size)
        {
            return Ok(None);
        }
        let mut result = Self {
            teams: HashMap::new(),
            members: HashMap::new(),
            editing: None,
        };
        let mut valid = true;
        let mut indexed = true;
        let club_count = index.block("club.dat")?.size / TEAM_SIZE as u64;
        visit_rows::<TEAM_SIZE>(input, teams, |offset, row| {
            let ordinal = (offset - teams.offset) / TEAM_SIZE as u64;
            let id = i32_at(row, 0);
            let country = i32_at(row, TEAM_NATION_OFFSET);
            let name = latin1(&row[4..54]).trim().to_owned();
            let youth_label = (ordinal >= count).then(|| format!("{name} — Sub-21"));
            let b_label = if youth_label.is_none() {
                format!("{name} — Equipe B")
            } else {
                String::new()
            };
            valid &= id >= 0 && u64::try_from(country) == Ok(ordinal % count);
            indexed &= u64::try_from(id) == Ok(club_count + ordinal);
            let roster = std::array::from_fn(|i| i32_at(row, ROSTER.start + 4 * i));
            valid &= result
                .teams
                .insert(
                    id,
                    Team {
                        name,
                        youth_label,
                        b_label,
                        country,
                        manager: i32_at(row, 207),
                        offset,
                        roster,
                    },
                )
                .is_none();
            for member in roster {
                if member >= 0 {
                    result
                        .members
                        .entry(member)
                        .and_modify(|team| *team = None)
                        .or_insert(Some(id));
                }
            }
            Ok(())
        })?;
        if valid && indexed {
            result.editing = Editing::read(input, index, count, club_count + 2 * count, today)?;
        }
        Ok(valid.then_some(result))
    }

    pub fn call_up(&self, staff: i32, link: i32, squad_flags: u8) -> Option<CallUp<'_>> {
        if link == -1 {
            return (!self.members.contains_key(&staff) && squad_flags & 12 == 0)
                .then_some(CallUp::Free);
        }
        let team = self.teams.get(&link)?;
        if self.members.get(&staff) != Some(&Some(link)) || team.name.is_empty() {
            return None;
        }
        Some(CallUp::Selected {
            team: &team.name,
            squad: team.squad(squad_flags)?,
        })
    }

    // The B squad shares the senior team ID in the save. Keys below -1 identify
    // B squads in the editor. Only -1 means no call-up.
    pub fn selection_id(link: i32, flags: u8) -> i32 {
        if link >= 0 && flags & 12 == 8 {
            Self::b_key(link).unwrap_or(link)
        } else {
            link
        }
    }

    fn b_key(link: i32) -> Option<i32> {
        link.checked_add(2).map(|id| -id)
    }

    fn selection(&self, key: i32) -> Option<(i32, &Team, NationalSquad)> {
        let (link, flags) = match key {
            -1 => return None,
            ..=-2 => (-(key + 2), 8),
            _ => (key, 4),
        };
        let team = self.teams.get(&link)?;
        Some((link, team, team.squad(flags)?))
    }

    pub fn selection_link(&self, id: i32) -> Option<(i32, u8)> {
        self.selection(id)
            .map(|(link, _, squad)| (link, squad.flags()))
    }

    pub fn team_name(&self, id: i32) -> Option<&str> {
        self.selection(id)
            .map(|(_, team, squad)| team.option_name(squad))
    }

    pub fn editable(&self, id: i32) -> bool {
        let (Some(editing), Some((link, team, squad))) = (&self.editing, self.selection(id)) else {
            return false;
        };
        let schedule = editing.squad_schedule(team, squad);
        !team.name.is_empty()
            && (1..=50).contains(&schedule.limit)
            && (!schedule.protected || editing.squad_dates(team, squad).is_some())
            // The duty list applies to players marked with bit 4. The B squad
            // shares the senior team ID, but its players have bit 8 instead.
            && (squad == NationalSquad::B || !editing.duty.contains(&link))
    }

    pub fn candidates(
        &self,
        countries: [i32; 2],
        caps: u8,
        primary_only: Option<bool>,
        age: i16,
    ) -> impl Iterator<Item = (i32, &str)> {
        let secondary_allowed = caps == 0
            && self.editing.as_ref().is_some_and(|editing| {
                editing
                    .portugal
                    .is_some_and(|portugal| countries[1] != portugal)
                    && primary_only == Some(false)
            });
        self.teams.iter().flat_map(move |(&id, team)| {
            let eligible =
                team.country == countries[0] || (secondary_allowed && team.country == countries[1]);
            let mut keys = [None; 2];
            if eligible {
                if team.youth_label.is_none() {
                    keys = [Some(id), Self::b_key(id)];
                } else if (0..=21).contains(&age) {
                    keys[0] = Some(id);
                }
            }
            keys.into_iter()
                .flatten()
                .filter(move |&key| self.editable(key))
                .filter_map(move |key| self.team_name(key).map(|name| (key, name)))
        })
    }

    pub fn primary_only(&self, staff: i32) -> Option<bool> {
        let (_, flags) = self.editing.as_ref()?.nationality_flags.as_ref()?;
        Some(flags.get(usize::try_from(staff).ok()?)? & PRIMARY_ONLY != 0)
    }

    pub fn eligibility_patch(&self, staff: i32, primary_only: bool) -> Option<Patch> {
        let (start, flags) = self.editing.as_ref()?.nationality_flags.as_ref()?;
        let previous = *flags.get(usize::try_from(staff).ok()?)?;
        let next = if primary_only {
            previous | PRIMARY_ONLY
        } else {
            previous & !PRIMARY_ONLY
        };
        let offset = u64::try_from(staff).ok()?.checked_mul(LINK_SIZE as u64)?;
        let position = start
            .checked_add(offset)?
            .checked_add(ELIGIBILITY_FLAGS_OFFSET)?;
        Some(Patch::bytes(position, [previous], [next]))
    }

    pub fn plan(
        &self,
        input: &mut BufReader<File>,
        changes: &[CallUpChange],
    ) -> Result<CallUpPlan> {
        let editing = self
            .editing
            .as_ref()
            .ok_or_else(|| invalid("A edição de convocações está indisponível neste save."))?;
        let mut rosters = BTreeMap::new();
        let mut removals: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
        let mut calendar_rosters = BTreeMap::new();
        for change in changes {
            for key in [change.from, change.to]
                .into_iter()
                .filter(|&key| key != -1)
            {
                let Some((id, team, squad)) = self.selection(key).filter(|_| self.editable(key))
                else {
                    return Err(invalid(
                        "A seleção está indisponível para edição durante compromissos internacionais.",
                    ));
                };
                if let std::collections::btree_map::Entry::Vacant(entry) = rosters.entry(id) {
                    entry.insert(editing.read_roster(input, id, team)?);
                }
                if editing.squad_schedule(team, squad).protected {
                    if change.moving_club {
                        return Err(invalid(
                            "Exporte a convocação antes de mudar o clube do jogador.",
                        ));
                    }
                    calendar_rosters
                        .entry((id, squad.index()))
                        .or_insert_with(|| {
                            (
                                squad,
                                rosters[&id],
                                editing.squad_dates(team, squad).unwrap(),
                            )
                        });
                }
            }
            if let Some((id, _, squad)) = self.selection(change.from) {
                let roster = rosters.get_mut(&id).unwrap();
                let slot = roster
                    .iter_mut()
                    .find(|slot| **slot == Some((change.staff, squad)))
                    .ok_or_else(|| invalid("A vaga do jogador na seleção está indisponível."))?;
                *slot = None;
                removals.entry(id).or_default().push(change.staff);
            }
        }
        for change in changes {
            let Some((id, team, squad)) = self.selection(change.to) else {
                continue;
            };
            let roster = rosters.get_mut(&id).unwrap();
            if roster
                .iter()
                .flatten()
                .filter(|(_, group)| *group == squad)
                .count()
                >= usize::from(editing.squad_schedule(team, squad).limit)
            {
                return Err(invalid(format!(
                    "O elenco de {} atingiu o limite de convocados.",
                    team.option_name(squad)
                )));
            }
            *roster
                .iter_mut()
                .find(|slot| slot.is_none())
                .ok_or_else(|| invalid("O elenco da seleção está completo."))? =
                Some((change.staff, squad));
        }
        let club_counts = editing.club_count_changes(input, calendar_rosters, &rosters)?;
        let mut patches = Vec::new();
        for (id, roster) in rosters {
            let team = &self.teams[&id];
            for (slot, (&before, after)) in team.roster.iter().zip(roster).enumerate() {
                let after = after.map_or(-1, |(staff, _)| staff);
                if before != after {
                    patches.push(Patch::number(
                        team.offset + (ROSTER.start + 4 * slot) as u64,
                        before as u32,
                        after as u32,
                    ));
                }
            }
        }
        let staff_count = editing.staff.size / STAFF_SIZE as u64;
        for (id, withdrawn) in removals {
            let team = &self.teams[&id];
            let mut rows = vec![id as u64];
            if team.youth_label.is_none()
                && let Ok(manager) = u64::try_from(team.manager)
                && (staff_count.saturating_sub(32)..staff_count).contains(&manager)
            {
                rows.push(editing.club_count + staff_count - manager + 15);
            }
            for row in rows {
                let relative = row * SELECTION_SIZE as u64;
                if relative + SELECTION_SIZE as u64 > editing.tactics.size {
                    return Err(invalid(
                        "O registro de escalação da seleção está indisponível.",
                    ));
                }
                let offset = editing.tactics.offset + relative;
                input.seek(SeekFrom::Start(offset))?;
                let mut before = [0; SELECTION_SIZE];
                input.read_exact(&mut before)?;
                let after = remove_from_tactics(before, &withdrawn);
                for field in (2..134).step_by(4) {
                    if before[field..field + 4] != after[field..field + 4] {
                        patches.push(Patch::number(
                            offset + field as u64,
                            i32_at(&before, field) as u32,
                            i32_at(&after, field) as u32,
                        ));
                    }
                }
            }
        }
        Ok(CallUpPlan {
            patches,
            club_counts,
        })
    }

    pub fn write_club_counts(
        &self,
        input: &mut BufReader<File>,
        output: &mut File,
        length: u64,
        changes: ClubCountChanges,
        patches: &mut Vec<Patch>,
    ) -> Result<u64> {
        if changes.is_empty() {
            return Ok(length);
        }
        self.editing
            .as_ref()
            .and_then(|edit| edit.calendar.as_ref())
            .ok_or_else(|| invalid("O calendário das seleções está indisponível."))?
            .write(input, output, length, changes, patches)
    }
}

fn remove_from_tactics(mut row: [u8; SELECTION_SIZE], staff: &[i32]) -> [u8; SELECTION_SIZE] {
    for field in (2..86).step_by(4) {
        if staff.contains(&i32_at(&row, field)) {
            row[field..field + 4].copy_from_slice(&(-1i32).to_le_bytes());
        }
    }
    for field in (86..134).step_by(8) {
        let first = i32_at(&row, field);
        let second = i32_at(&row, field + 4);
        if staff.contains(&first) {
            let next = if staff.contains(&second) { -1 } else { second };
            row[field..field + 4].copy_from_slice(&next.to_le_bytes());
            row[field + 4..field + 8].copy_from_slice(&(-1i32).to_le_bytes());
        } else if staff.contains(&second) {
            row[field + 4..field + 8].copy_from_slice(&(-1i32).to_le_bytes());
        }
    }
    row
}

impl Editing {
    fn squad_schedule(&self, team: &Team, squad: NationalSquad) -> SquadSchedule {
        self.squads[team.country as usize][squad.index()]
    }

    fn squad_dates(&self, team: &Team, squad: NationalSquad) -> Option<Vec<Date>> {
        let calendar = self.calendar.as_ref()?;
        let senior_start = calendar.club_eligible.len() as i32;
        let end = self.squad_schedule(team, squad).end?;
        calendar.squad_dates(senior_start + team.country, squad.index(), end)
    }

    fn club_count_changes(
        &self,
        input: &mut BufReader<File>,
        scheduled: BTreeMap<(i32, usize), ScheduledRoster>,
        rosters: &BTreeMap<i32, Roster>,
    ) -> Result<ClubCountChanges> {
        if scheduled.is_empty() {
            return Ok(BTreeMap::new());
        }
        let calendar = self.calendar.as_ref().unwrap();
        let mut totals = BTreeMap::<_, [u16; 2]>::new();
        for ((team, _), (squad, before, dates)) in scheduled {
            for (side, roster) in [&before, &rosters[&team]].into_iter().enumerate() {
                let counts = self.roster_club_counts(input, calendar, roster, squad)?;
                for &date in &dates {
                    for (&club, &count) in &counts {
                        totals.entry((club, date)).or_default()[side] += u16::from(count);
                    }
                }
            }
        }
        let inconsistent = || {
            invalid(
                "As contagens de convocados por clube não coincidem com o calendário deste save.",
            )
        };
        let changes = totals
            .into_iter()
            .filter(|(_, [before, after])| before != after)
            .map(|(key, [before, after])| {
                let count = calendar.counts.get(&key).map_or(0, |row| row.count);
                let count = u16::from(count)
                    .checked_sub(before)
                    .and_then(|remaining| remaining.checked_add(after))
                    .and_then(|count| i8::try_from(count).ok())
                    .ok_or_else(inconsistent)?;
                Ok((key, count as u8))
            })
            .collect::<Result<_>>()?;
        calendar.validate_changes(&changes)?;
        Ok(changes)
    }

    fn roster_club_counts(
        &self,
        input: &mut BufReader<File>,
        calendar: &CallUpCalendar,
        roster: &Roster,
        squad: NationalSquad,
    ) -> Result<BTreeMap<i32, u8>> {
        let mut counts = BTreeMap::new();
        let mut clubless = false;
        let unavailable = || invalid("O vínculo de clube de um convocado está indisponível.");
        for &(staff, group) in roster.iter().flatten() {
            if group != squad {
                continue;
            }
            let ordinal = u64::try_from(staff).map_err(|_| unavailable())?;
            if ordinal >= self.staff.size / STAFF_SIZE as u64 {
                return Err(unavailable());
            }
            input.seek(SeekFrom::Start(
                self.staff.offset + ordinal * STAFF_SIZE as u64,
            ))?;
            let mut row = [0; STAFF_SIZE];
            input.read_exact(&mut row)?;
            if i32_at(&row, 0) != staff {
                return Err(unavailable());
            }
            let club = i32_at(&row, 57);
            if club == -1 {
                clubless = true;
            } else if (0..self.club_count as i32).contains(&club) {
                *counts.entry(club).or_insert(0) += 1;
            } else {
                return Err(unavailable());
            }
        }
        // The game flushes a club's group only when the next valid player has a
        // different club. A clubless player sorts after all the club groups.
        if !clubless {
            counts.pop_last();
        }
        counts.retain(|&club, _| calendar.club_eligible.get(club as usize) == Some(&true));
        Ok(counts)
    }

    fn read_roster(&self, input: &mut BufReader<File>, id: i32, team: &Team) -> Result<Roster> {
        let mut roster = [None; 50];
        let unavailable = || invalid("O elenco da seleção contém vínculos incompatíveis.");
        for (&staff, slot) in team.roster.iter().zip(&mut roster) {
            if staff == -1 {
                continue;
            }
            let ordinal = u64::try_from(staff).map_err(|_| unavailable())?;
            if ordinal >= self.staff.size / STAFF_SIZE as u64 {
                return Err(unavailable());
            }
            let offset = self.staff.offset + ordinal * STAFF_SIZE as u64;
            input.seek(SeekFrom::Start(offset))?;
            let mut row = [0; STAFF_SIZE];
            input.read_exact(&mut row)?;
            if i32_at(&row, 0) != staff || i32_at(&row, 36) != id {
                return Err(unavailable());
            }
            *slot = Some((staff, team.squad(row[94]).ok_or_else(unavailable)?));
        }
        Ok(roster)
    }

    fn read(
        input: &mut BufReader<File>,
        index: &Index,
        nations: u64,
        club_count: u64,
        today: Option<Date>,
    ) -> Result<Option<Self>> {
        let (Ok(schedule), Ok(tactics), Ok(staff)) = (
            index.block("national_teams.dat"),
            index.block("tactics.dat"),
            index.block("staff.dat"),
        ) else {
            return Ok(None);
        };
        let mut table = 0;
        for _ in 0..2 {
            let Some(next) = counted_end(input, tactics, table, 6371)? else {
                return Ok(None);
            };
            table = next;
        }
        let Some(tactics_end) = counted_end(input, tactics, table, SELECTION_SIZE as u64)? else {
            return Ok(None);
        };
        let tactics_size = tactics_end - table - 4;
        if tactics_size < club_count * SELECTION_SIZE as u64 {
            return Ok(None);
        }
        let mut cursor = nations * NATION_STATE_SIZE;
        for _ in 0..2 {
            let Some(next) = counted_end(input, schedule, cursor, 4)? else {
                return Ok(None);
            };
            cursor = next;
        }
        if cursor + 2 > schedule.size {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(schedule.offset + cursor))?;
        let mut count = [0; 2];
        input.read_exact(&mut count)?;
        let duty_count = u64::from(u16::from_le_bytes(count));
        if cursor + 2 + duty_count * 18 > schedule.size {
            return Ok(None);
        }
        // The date in the record marks the start. The game removes the entry
        // when the separate release day is processed.
        let mut duty = HashSet::new();
        for _ in 0..duty_count {
            let mut row = [0; 18];
            input.read_exact(&mut row)?;
            if Date::decode(row[8..16].try_into().unwrap()).is_none() {
                return Ok(None);
            }
            duty.insert(i32_at(&row, 0));
        }
        let calendar = if let Some(today) = today {
            CallUpCalendar::read(
                input,
                index,
                schedule,
                cursor + 2 + duty_count * 18,
                club_count - 2 * nations,
                today,
            )?
        } else {
            None
        };
        input.seek(SeekFrom::Start(schedule.offset))?;
        let mut squads = Vec::new();
        for _ in 0..nations {
            let mut row = [0; NATION_STATE_SIZE as usize];
            input.read_exact(&mut row)?;
            squads.push([58, 78, 98].map(|start| {
                let bytes = row[start..start + 8].try_into().unwrap();
                let end = Date::decode(bytes);
                // The game checks a player's international fixtures from
                // yesterday to tomorrow when determining club availability.
                let protected = bytes != [0; 8]
                    && end
                        .is_none_or(|fixture| today.is_none_or(|day| day.days_since(fixture) <= 1));
                SquadSchedule {
                    limit: row[start + 8],
                    protected,
                    end,
                }
            }));
        }
        Ok(Some(Self {
            squads,
            duty,
            calendar,
            tactics: Block {
                offset: tactics.offset + table + 4,
                size: tactics_size,
            },
            club_count,
            staff,
            nationality_flags: nationality_flags(input, index, staff.size / STAFF_SIZE as u64)?,
            portugal: portugal_id(input, index)?,
        }))
    }
}

fn portugal_id(input: &mut BufReader<File>, index: &Index) -> Result<Option<i32>> {
    let mut portugal = None;
    let mut unique = true;
    visit_rows::<{ NATION_SIZE as usize }>(input, index.block("nation.dat")?, |_, row| {
        if &row[83..87] == b"POR\0" {
            unique &= portugal.replace(i32_at(row, 0)).is_none();
        }
        Ok(())
    })?;
    Ok(portugal.filter(|_| unique))
}

fn nationality_flags(
    input: &mut BufReader<File>,
    index: &Index,
    count: u64,
) -> Result<Option<(u64, Vec<u8>)>> {
    let Ok(block) = index.block("general.dat") else {
        return Ok(None);
    };
    let Some(end) = counted_end(input, block, LINK_START - 4, LINK_SIZE as u64)? else {
        return Ok(None);
    };
    if end - LINK_START != count * LINK_SIZE as u64 {
        return Ok(None);
    }
    let records = Block {
        offset: block.offset + LINK_START,
        size: end - LINK_START,
    };
    let mut flags = Vec::new();
    visit_rows::<LINK_SIZE>(input, records, |_, row| {
        flags.push(row[ELIGIBILITY_FLAGS_OFFSET as usize]);
        Ok(())
    })?;
    Ok(Some((records.offset, flags)))
}

fn counted_end(
    input: &mut BufReader<File>,
    block: Block,
    start: u64,
    width: u64,
) -> Result<Option<u64>> {
    if start + 4 > block.size {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(block.offset + start))?;
    let mut count = [0; 4];
    input.read_exact(&mut count)?;
    let end = u64::from(u32::from_le_bytes(count))
        .checked_mul(width)
        .and_then(|bytes| bytes.checked_add(start + 4));
    Ok(end.filter(|&end| end <= block.size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_matching_roster_ownership_and_uses_club_range_for_youth() {
        let teams = NationalTeams {
            teams: HashMap::from([
                (
                    20,
                    Team {
                        name: "Brasil".into(),
                        youth_label: None,
                        b_label: "Brasil — Equipe B".into(),
                        country: 0,
                        manager: -1,
                        offset: 0,
                        roster: [-1; 50],
                    },
                ),
                (
                    21,
                    Team {
                        name: "Brasil".into(),
                        youth_label: Some("Brasil — Sub-21".into()),
                        b_label: String::new(),
                        country: 0,
                        manager: -1,
                        offset: 581,
                        roster: [-1; 50],
                    },
                ),
            ]),
            members: HashMap::from([(8, Some(20)), (9, Some(21)), (10, None)]),
            editing: None,
        };
        assert!(matches!(
            teams.call_up(8, 20, 5),
            Some(CallUp::Selected {
                team: "Brasil",
                squad: NationalSquad::Senior
            })
        ));
        assert!(matches!(
            teams.call_up(8, 20, 9),
            Some(CallUp::Selected {
                squad: NationalSquad::B,
                ..
            })
        ));
        assert!(matches!(
            teams.call_up(9, 21, 4),
            Some(CallUp::Selected {
                squad: NationalSquad::Under21,
                ..
            })
        ));
        assert!(matches!(teams.call_up(11, -1, 1), Some(CallUp::Free)));
        assert!(teams.call_up(8, 21, 4).is_none());
        assert!(teams.call_up(10, 20, 4).is_none());
        assert!(teams.call_up(9, -1, 0).is_none());
    }

    #[test]
    fn removes_tactical_references_and_promotes_the_remaining_taker() {
        let mut row = [0x20; SELECTION_SIZE];
        for (offset, id) in [
            (2, 8i32),
            (6, 7),
            (82, 8),
            (86, 8),
            (90, 9),
            (94, 8),
            (98, 8),
            (102, 11),
            (106, 8),
        ] {
            row[offset..offset + 4].copy_from_slice(&id.to_le_bytes());
        }
        let after = remove_from_tactics(row, &[8]);
        for (offset, id) in [
            (2, -1),
            (6, 7),
            (82, -1),
            (86, 9),
            (90, -1),
            (94, -1),
            (98, -1),
            (102, 11),
            (106, -1),
        ] {
            assert_eq!(i32_at(&after, offset), id);
        }
        assert_eq!(after[..2], row[..2]);
        assert_eq!(after[110..], row[110..]);
    }

    #[test]
    fn candidates_respect_secondary_nationality_and_active_duty() {
        let mut teams = NationalTeams {
            teams: HashMap::from_iter(
                ["França", "Portugal", "Brasil"]
                    .into_iter()
                    .enumerate()
                    .map(|(id, name)| {
                        (
                            id as i32,
                            Team {
                                name: name.to_owned(),
                                youth_label: None,
                                b_label: format!("{name} — Equipe B"),
                                country: id as i32,
                                manager: -1,
                                offset: 0,
                                roster: [-1; 50],
                            },
                        )
                    }),
            ),
            members: HashMap::new(),
            editing: Some(Editing {
                squads: vec![
                    [
                        SquadSchedule {
                            limit: 26,
                            ..SquadSchedule::default()
                        },
                        SquadSchedule::default(),
                        SquadSchedule {
                            limit: 26,
                            ..SquadSchedule::default()
                        },
                    ];
                    3
                ],
                duty: HashSet::from([0]),
                calendar: None,
                tactics: Block { offset: 0, size: 0 },
                club_count: 3,
                staff: Block {
                    offset: 0,
                    size: 220,
                },
                nationality_flags: Some((4007, vec![128, 130])),
                portugal: Some(1),
            }),
        };
        let eligible = |staff, countries, caps| {
            teams
                .candidates(countries, caps, teams.primary_only(staff), 22)
                .collect::<Vec<_>>()
        };
        assert_eq!(eligible(0, [0, 2], 0), [(2, "Brasil")]);
        assert!(eligible(1, [0, 2], 0).is_empty());
        assert!(eligible(0, [0, 2], 1).is_empty());
        assert!(eligible(0, [0, 1], 0).is_empty());
        assert_eq!(eligible(0, [1, 0], 3), [(1, "Portugal")]);
        assert_eq!(teams.primary_only(99), None);
        assert_eq!(teams.candidates([0, 2], 0, Some(false), 22).count(), 1);
        assert_eq!(teams.candidates([0, 2], 0, Some(true), 22).count(), 0);
        teams.teams.insert(
            5,
            Team {
                name: "Brasil".into(),
                youth_label: Some("Brasil — Sub-21".into()),
                b_label: String::new(),
                country: 2,
                manager: -1,
                offset: 0,
                roster: [-1; 50],
            },
        );
        let youth_allowed = |teams: &NationalTeams, age| {
            teams
                .candidates([2, -1], 0, Some(false), age)
                .any(|(id, name)| id == 5 && name == "Brasil — Sub-21")
        };
        assert!(youth_allowed(&teams, 21));
        assert!(!youth_allowed(&teams, 22));
        teams.editing.as_mut().unwrap().duty.insert(5);
        assert!(!youth_allowed(&teams, 21));
        assert!(teams.editable(2));
        let editing = teams.editing.as_mut().unwrap();
        editing.duty.remove(&5);
        editing.squads[2][2].limit = 0;
        assert!(!youth_allowed(&teams, 21));
        teams.editing.as_mut().unwrap().squads[2][1].limit = 24;
        let b_key = NationalTeams::selection_id(2, 9);
        assert_eq!(teams.selection_link(b_key), Some((2, 8)));
        assert_eq!(teams.team_name(b_key), Some("Brasil — Equipe B"));
        let eligible_b = |teams: &NationalTeams| {
            teams
                .candidates([2, -1], 0, Some(false), 30)
                .any(|(id, _)| id == b_key)
        };
        assert!(eligible_b(&teams));
        teams.editing.as_mut().unwrap().duty.insert(2);
        assert!(!teams.editable(2));
        assert!(eligible_b(&teams));
        teams.editing.as_mut().unwrap().squads[2][1].protected = true;
        assert!(!eligible_b(&teams));
    }
}
