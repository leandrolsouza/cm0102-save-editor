use crate::{
    Block, Index, Result,
    date::Date,
    i32_at, invalid, latin1,
    session::{Patch, visit_rows},
    u32_at,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom, Write},
};

const CLUB_HEADER_SIZE: u64 = 6;
const COUNT_ROW_SIZE: usize = 9;
const FIXTURE_SIZE: usize = 79;

#[derive(Clone, Copy)]
pub(crate) struct ClubCallUpCount {
    pub offset: u64,
    pub count: u8,
}

pub(crate) type ClubCountChanges = BTreeMap<(i32, Date), u8>;

pub(crate) struct CallUpCalendar {
    pub club_eligible: Vec<bool>,
    pub counts: BTreeMap<(i32, Date), ClubCallUpCount>,
    dates: HashMap<(i32, usize), Vec<(Date, Date)>>,
    recorded_dates: BTreeSet<Date>,
    today: Date,
    remaining_today: BTreeSet<(i32, usize)>,
    youth_match_days: BTreeSet<(i32, Date)>,
    block: Block,
    entry_offset: u64,
    headers_start: u64,
    records_start: u64,
    club_headers: Vec<[u8; 6]>,
}

impl CallUpCalendar {
    pub fn read(
        input: &mut BufReader<File>,
        index: &Index,
        schedule: Block,
        headers_start: u64,
        club_count: u64,
        today: Date,
    ) -> Result<Option<Self>> {
        let Some(records_start) = club_count
            .checked_mul(CLUB_HEADER_SIZE)
            .and_then(|size| headers_start.checked_add(size))
            .filter(|&end| end <= schedule.size)
        else {
            return Ok(None);
        };
        let mut club_headers = Vec::new();
        input.seek(SeekFrom::Start(schedule.offset + headers_start))?;
        for _ in 0..club_count {
            let mut header = [0; CLUB_HEADER_SIZE as usize];
            input.read_exact(&mut header)?;
            if header[4] > i8::MAX as u8 || header[5] > header[4] {
                return Ok(None);
            }
            club_headers.push(header);
        }
        let row_total = club_headers
            .iter()
            .map(|header| u64::from(header[5]))
            .sum::<u64>();
        if row_total
            .checked_mul(COUNT_ROW_SIZE as u64)
            .and_then(|bytes| records_start.checked_add(bytes))
            .is_none_or(|end| end > schedule.size)
        {
            return Ok(None);
        }
        let mut counts = BTreeMap::new();
        let mut recorded_dates = BTreeSet::new();
        let mut position = schedule.offset + records_start;
        for (club, header) in club_headers.iter().enumerate() {
            let mut previous = None;
            for _ in 0..header[5] {
                let mut row = [0; COUNT_ROW_SIZE];
                input.read_exact(&mut row)?;
                let Some(date) = Date::decode(row[..8].try_into().unwrap()) else {
                    return Ok(None);
                };
                if previous.is_some_and(|day| day >= date) {
                    return Ok(None);
                }
                previous = Some(date);
                let entry = ClubCallUpCount {
                    offset: position + 8,
                    count: row[8],
                };
                if entry.count > i8::MAX as u8
                    || counts.insert((club as i32, date), entry).is_some()
                {
                    return Ok(None);
                }
                recorded_dates.insert(date);
                position += COUNT_ROW_SIZE as u64;
            }
        }
        let mut nations = Vec::new();
        let mut valid = true;
        visit_rows::<290>(input, index.block("nation.dat")?, |_, row| {
            valid &= i32_at(row, 0) == nations.len() as i32;
            nations.push(row[284] != 0 && &row[83..86] != b"BRA");
            Ok(())
        })?;
        let mut club_eligible = Vec::new();
        visit_rows::<581>(input, index.block("club.dat")?, |_, row| {
            valid &= i32_at(row, 0) == club_eligible.len() as i32;
            let country = i32_at(row, 83);
            let active = usize::try_from(country).ok().and_then(|id| nations.get(id));
            valid &= country == -1 || active.is_some();
            club_eligible.push(active.copied().unwrap_or(false));
            Ok(())
        })?;
        if !valid || recorded_dates.is_empty() {
            return Ok(None);
        }

        let senior_start = club_count as i32;
        let senior_range = senior_start..senior_start + nations.len() as i32;
        let (finals, b_competitions) = international_competitions(input, index)?;
        let youth_range = senior_range.end..senior_range.end + nations.len() as i32;
        let mut dates: HashMap<_, Vec<_>> = HashMap::new();
        let mut remaining_today = BTreeSet::new();
        let mut youth_match_days = BTreeSet::new();
        for (name, &block) in index.blocks() {
            if !name.starts_with("fixtures_") || !name.ends_with(".tmp") || block.size == 0 {
                continue;
            }
            if block.size < 4 || !(block.size - 4).is_multiple_of(FIXTURE_SIZE as u64) {
                return Ok(None);
            }
            input.seek(SeekFrom::Start(block.offset))?;
            let mut count = [0; 4];
            input.read_exact(&mut count)?;
            if u64::from(u32_at(&count, 0)) != (block.size - 4) / FIXTURE_SIZE as u64 {
                return Ok(None);
            }
            let rows = Block {
                offset: block.offset + 4,
                size: block.size - 4,
            };
            visit_rows::<FIXTURE_SIZE>(input, rows, |_, row| {
                let teams = [i32_at(row, 12), i32_at(row, 16)];
                let competition = i32_at(row, 0);
                let senior = teams.iter().all(|id| senior_range.contains(id));
                let youth = teams.iter().all(|id| youth_range.contains(id));
                let b_match = senior && b_competitions.contains(&competition);
                if (row[64] == 0 && !b_match) || finals.contains(&competition) || !(senior || youth)
                {
                    return Ok(());
                }
                let year = i16::from_le_bytes([row[40], row[41]]);
                let ordinal = i16::from_le_bytes([row[42], row[43]]);
                let Some(date) = Date::from_ordinal(year, ordinal) else {
                    valid = false;
                    return Ok(());
                };
                // A completed fixture cannot be edited retrospectively.
                if !(0..=14).contains(&date.days_since(today)) || row[67..71] != [255; 4] {
                    return Ok(());
                }
                if youth || b_match {
                    for team in teams {
                        let key = if youth {
                            let senior = team - nations.len() as i32;
                            youth_match_days.insert((senior, date));
                            (senior, 2)
                        } else {
                            (team, 1)
                        };
                        if date == today {
                            remaining_today.insert(key);
                        }
                    }
                    return Ok(());
                }
                for team in teams {
                    for (category, flag) in [(0, 0), (1, 1), (2, 2)] {
                        if flag != 0 && row[78] & flag == 0 {
                            continue;
                        }
                        let count_date = if category == 0 {
                            Some(date)
                        } else {
                            date.previous_day()
                        };
                        if let Some(day) = count_date.filter(|&day| day >= today) {
                            dates.entry((team, category)).or_default().push((date, day));
                        }
                    }
                }
                Ok(())
            })?;
        }
        Ok(valid.then_some(Self {
            club_eligible,
            counts,
            dates,
            recorded_dates,
            today,
            remaining_today,
            youth_match_days,
            block: schedule,
            entry_offset: index.entry_offset("national_teams.dat"),
            headers_start,
            records_start,
            club_headers,
        }))
    }

    pub fn squad_dates(&self, senior: i32, category: usize, end: Date) -> Option<Vec<Date>> {
        let fixtures = self.dates.get(&(senior, category))?;
        // The B and youth slots can store their own match day or the senior date.
        let own_match_day = (category == 1
            || category == 2 && self.youth_match_days.contains(&(senior, end)))
            && fixtures.iter().any(|&(_, day)| day == end);
        let anchor = |(date, day)| if own_match_day { day } else { date };
        if !fixtures
            .iter()
            .copied()
            .any(|fixture| anchor(fixture) == end)
        {
            return None;
        }
        fixtures
            .iter()
            .filter(|&&fixture| anchor(fixture) <= end)
            .map(|&(_, day)| {
                (self.recorded_dates.contains(&day)
                    && (category == 0
                        || day > self.today
                        || self.remaining_today.contains(&(senior, category))))
                .then_some(day)
            })
            .collect()
    }

    pub fn validate_changes(&self, changes: &ClubCountChanges) -> Result<()> {
        let mut additions = BTreeMap::<i32, u16>::new();
        for (&key, &count) in changes {
            if count != 0 && !self.counts.contains_key(&key) {
                *additions.entry(key.0).or_default() += 1;
            }
        }
        for (club, added) in additions {
            extend_header(self.club_headers[club as usize], added)?;
        }
        Ok(())
    }

    pub fn write(
        &self,
        input: &mut BufReader<File>,
        output: &mut File,
        length: u64,
        changes: ClubCountChanges,
        patches: &mut Vec<Patch>,
    ) -> Result<u64> {
        let mut additions = BTreeMap::<i32, Vec<Date>>::new();
        for (&(club, date), &count) in &changes {
            if count != 0 && !self.counts.contains_key(&(club, date)) {
                additions.entry(club).or_default().push(date);
            }
        }
        if additions.is_empty() {
            for (key, count) in changes {
                if let Some(row) = self.counts.get(&key) {
                    patches.push(Patch::bytes(row.offset, [row.count], [count]));
                }
            }
            return Ok(length);
        }
        let extra = additions
            .values()
            .map(|days| days.len() as u64)
            .sum::<u64>()
            * COUNT_ROW_SIZE as u64;
        let (size, end) = self
            .block
            .size
            .checked_add(extra)
            .and_then(|size| length.checked_add(size).map(|end| (size, end)))
            .filter(|&(_, end)| end <= u64::from(u32::MAX))
            .ok_or_else(|| invalid("O novo bloco de convocações excede o tamanho do formato."))?;
        output.seek(SeekFrom::Start(length))?;
        input.seek(SeekFrom::Start(self.block.offset))?;
        copy_segment(input, output, self.headers_start)?;
        for (club, old) in self.club_headers.iter().enumerate() {
            let added = additions
                .get(&(club as i32))
                .map_or(0, |days| days.len() as u16);
            let header = extend_header(*old, added)?;
            output.write_all(&header)?;
            if added != 0 {
                let position = length + self.headers_start + club as u64 * CLUB_HEADER_SIZE;
                patches.push(Patch::bytes(position, header, header));
            }
        }
        input.seek(SeekFrom::Start(self.block.offset + self.records_start))?;
        let mut position = length + self.records_start;
        for (club, header) in self.club_headers.iter().enumerate() {
            let club = club as i32;
            let mut extra_days = additions
                .remove(&club)
                .unwrap_or_default()
                .into_iter()
                .peekable();
            let mut rows = Vec::with_capacity(usize::from(header[5]) + extra_days.len());
            for _ in 0..header[5] {
                let mut row = [0; COUNT_ROW_SIZE];
                input.read_exact(&mut row)?;
                let Some(date) = Date::decode(row[..8].try_into().unwrap()) else {
                    return Err(invalid("Uma data de convocação do clube está inválida."));
                };
                while let Some(&next) = extra_days.peek().filter(|&&day| day < date) {
                    extra_days.next();
                    rows.push((next, None));
                }
                rows.push((date, Some(row)));
            }
            rows.extend(extra_days.map(|day| (day, None)));
            for (date, row) in rows {
                if let Some(row) = row {
                    output.write_all(&row)?;
                    if let Some(&count) = changes.get(&(club, date)) {
                        patches.push(Patch::bytes(position + 8, [row[8]], [count]));
                    }
                    position += COUNT_ROW_SIZE as u64;
                } else {
                    let mut row = [0; COUNT_ROW_SIZE];
                    row[..8].copy_from_slice(&date.encode());
                    row[8] = changes[&(club, date)];
                    output.write_all(&row)?;
                    patches.push(Patch::bytes(position, row, row));
                    position += COUNT_ROW_SIZE as u64;
                }
            }
        }
        let tail = end
            .checked_sub(position)
            .ok_or_else(|| invalid("O novo bloco de convocações tem tamanho incompatível."))?;
        copy_segment(input, output, tail)?;
        patches.extend([
            Patch::number(self.entry_offset, self.block.offset as u32, length as u32),
            Patch::number(self.entry_offset + 4, self.block.size as u32, size as u32),
        ]);
        Ok(end)
    }
}

fn extend_header(mut header: [u8; 6], added: u16) -> Result<[u8; 6]> {
    let used = u16::from(header[5]) + added;
    let capacity = u16::from(header[4]);
    let grown = capacity + used.saturating_sub(capacity).div_ceil(3) * 3;
    if grown > 127 {
        return Err(invalid(
            "O clube atingiu o limite de datas registradas de convocação.",
        ));
    }
    header[4] = grown as u8;
    header[5] = used as u8;
    Ok(header)
}

fn copy_segment(input: &mut BufReader<File>, output: &mut File, bytes: u64) -> Result<()> {
    if io::copy(&mut input.take(bytes), output)? != bytes {
        return Err(invalid("O bloco das seleções está incompleto."));
    }
    Ok(())
}

fn international_competitions(
    input: &mut BufReader<File>,
    index: &Index,
) -> Result<(BTreeSet<i32>, BTreeSet<i32>)> {
    let mut finals = BTreeSet::new();
    let mut b_competitions = BTreeSet::new();
    if let Ok(block) = index.block("nation_comp.dat") {
        if !block.size.is_multiple_of(107) {
            return Ok((finals, b_competitions));
        }
        visit_rows::<107>(input, block, |_, row| {
            let name = latin1(&row[4..55]).to_lowercase();
            if matches!(
                name.as_str(),
                "fifa world cup"
                    | "world cup"
                    | "campeonato do mundo"
                    | "copa do mundo"
                    | "campeonato do mundo da fifa"
                    | "football tournament of the olympic games"
                    | "olympic games"
                    | "jogos olímpicos"
                    | "european football championship"
                    | "campeonato europeu de futebol"
                    | "campeonato europeu de futebol da uefa"
                    | "copa america"
                    | "copa américa"
                    | "african cup of nations"
                    | "taça das nações africanas"
                    | "asian cup"
                    | "taça asiática"
                    | "taça das nações asiáticas"
                    | "oceania nations cup"
                    | "taça das nações oceânicas"
                    | "football tournament of the asian games"
                    | "asian games football tournament"
                    | "torneio de futebol dos jogos asiáticos"
                    | "confederations cup"
                    | "taça das confederações"
                    | "taça das confederações da fifa"
            ) {
                finals.insert(i32_at(row, 0));
            }
            if matches!(
                name.as_str(),
                "international \"b\""
                    | "internacional \"b\""
                    | "international 'b'"
                    | "'b' international"
                    | "\"b\" international"
                    | "amigável 'b'"
            ) {
                b_competitions.insert(i32_at(row, 0));
            }
            Ok(())
        })?;
    }
    Ok((finals, b_competitions))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_b_match_day_when_the_squad_slot_stores_that_day() {
        let today = Date::parse("2002-04-23").unwrap();
        let senior_day = today.next_day().unwrap();
        let later_b_day = senior_day.next_day().unwrap();
        let later_senior_day = later_b_day.next_day().unwrap();
        let mut calendar = CallUpCalendar {
            club_eligible: Vec::new(),
            counts: BTreeMap::new(),
            dates: HashMap::from([(
                (10, 1),
                vec![(senior_day, today), (later_senior_day, later_b_day)],
            )]),
            recorded_dates: BTreeSet::from([today, later_b_day]),
            today,
            remaining_today: BTreeSet::new(),
            youth_match_days: BTreeSet::new(),
            block: Block { offset: 0, size: 0 },
            entry_offset: 0,
            headers_start: 0,
            records_start: 0,
            club_headers: Vec::new(),
        };
        assert_eq!(calendar.squad_dates(10, 1, today), None);
        calendar.remaining_today.insert((10, 1));
        assert_eq!(calendar.squad_dates(10, 1, today), Some(vec![today]));
        assert_eq!(calendar.squad_dates(10, 1, senior_day), Some(vec![today]));
        assert_eq!(
            calendar.squad_dates(10, 1, later_b_day),
            Some(vec![today, later_b_day])
        );
        assert_eq!(calendar.squad_dates(10, 0, today), None);
    }

    #[test]
    fn recognizes_the_youth_match_day_only_with_a_pending_youth_fixture() {
        let today = Date::parse("2027-03-13").unwrap();
        let youth_day = Date::parse("2027-03-24").unwrap();
        let senior_day = youth_day.next_day().unwrap();
        let mut calendar = CallUpCalendar {
            club_eligible: Vec::new(),
            counts: BTreeMap::new(),
            dates: HashMap::from([((10, 2), vec![(senior_day, youth_day)])]),
            recorded_dates: BTreeSet::from([youth_day]),
            today,
            remaining_today: BTreeSet::new(),
            youth_match_days: BTreeSet::from([(11, youth_day)]),
            block: Block { offset: 0, size: 0 },
            entry_offset: 0,
            headers_start: 0,
            records_start: 0,
            club_headers: Vec::new(),
        };
        assert_eq!(calendar.squad_dates(10, 2, youth_day), None);
        calendar.youth_match_days.insert((10, youth_day));
        assert_eq!(
            calendar.squad_dates(10, 2, youth_day),
            Some(vec![youth_day])
        );
        assert_eq!(
            calendar.squad_dates(10, 2, senior_day),
            Some(vec![youth_day])
        );
    }
}
