use crate::{
    Block, Index, Result,
    active_stats::{ActiveStats, RECORD_SIZE},
    i32_at, invalid, u32_at,
};
use std::{
    collections::BTreeMap,
    io::{Read, Seek, SeekFrom, Write},
};

const HISTORY_SIZE: usize = 47;
const PLAYER_STATS_SIZE: u64 = 39;
const CATEGORY_STATS_SIZE: u64 = 32;
const STAT_OFFSETS: [usize; 6] = [6, 7, 8, 12, 16, 17];
const SENIOR: u8 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CareerStats {
    pub starts: u8,
    pub substitute_apps: u8,
    pub goals: u8,
    pub assists: u8,
    pub yellow_cards: u8,
    pub red_cards: u8,
}

impl CareerStats {
    pub(crate) fn league_delta(self, before: Self) -> [i64; 2] {
        let apps = |stats: Self| i64::from(stats.starts) + i64::from(stats.substitute_apps);
        [
            apps(self) - apps(before),
            i64::from(self.goals) - i64::from(before.goals),
        ]
    }

    pub(crate) fn from_record(mut bytes: [u8; 6]) -> Self {
        bytes[0] = bytes[0].saturating_sub(bytes[1]);
        Self::from_bytes(bytes)
    }

    pub(crate) fn record_bytes(self) -> Result<[u8; 6]> {
        let mut bytes = self.bytes();
        bytes[0] = self
            .starts
            .checked_add(self.substitute_apps)
            .ok_or_else(|| {
                invalid("Titularidades e entradas como suplente devem somar no máximo 255.")
            })?;
        Ok(bytes)
    }

    pub(crate) fn from_bytes(
        [
            starts,
            substitute_apps,
            goals,
            assists,
            yellow_cards,
            red_cards,
        ]: [u8; 6],
    ) -> Self {
        Self {
            starts,
            substitute_apps,
            goals,
            assists,
            yellow_cards,
            red_cards,
        }
    }

    pub(crate) fn bytes(self) -> [u8; 6] {
        [
            self.starts,
            self.substitute_apps,
            self.goals,
            self.assists,
            self.yellow_cards,
            self.red_cards,
        ]
    }
}

pub struct CareerRow<'a> {
    pub id: u32,
    pub current: bool,
    pub year: u16,
    pub club: Option<&'a str>,
    pub club_id: i32,
    pub category: u8,
    pub original: CareerStats,
    pub pending: Option<CareerStats>,
    pub editable: bool,
}

pub(crate) struct History {
    archive: Block,
    rows: Vec<[u8; HISTORY_SIZE]>,
    players: Vec<HistoryChain>,
}

struct HistoryChain {
    entries: Vec<u32>,
    editable: bool,
}

pub(crate) struct LoanHistory {
    pub player: i32,
    pub origin: i32,
    pub year: Option<u16>,
}

pub(crate) fn export_loan_history(
    output: &mut (impl Read + Seek + Write),
    index: &Index,
    active: &ActiveStats,
    history: Option<&History>,
    loans: &[LoanHistory],
) -> Result<()> {
    let invalid_copy = || invalid("A verificação do histórico do empréstimo falhou.");
    let unavailable = || invalid("O histórico do clube de origem está indisponível.");
    let rows = loans
        .iter()
        .map(|loan| active.record_offsets(loan.player).iter().flatten().count() as u64)
        .sum::<u64>();
    let length = index.length;
    let archive = if rows == 0 {
        None
    } else {
        let old = index.block("player stats history.tmp")?;
        let size = rows
            .checked_mul(HISTORY_SIZE as u64)
            .and_then(|added| old.size.checked_add(added))
            .filter(|&size| i32::try_from(size).is_ok())
            .ok_or_else(unavailable)?;
        let offset = u32::try_from(length).map_err(|_| unavailable())?;
        let mut buffer = [0; 32768];
        let mut copied = 0;
        while copied < old.size {
            let count = (old.size - copied).min(buffer.len() as u64) as usize;
            output.seek(SeekFrom::Start(old.offset + copied))?;
            output.read_exact(&mut buffer[..count])?;
            output.seek(SeekFrom::Start(length + copied))?;
            output.write_all(&buffer[..count])?;
            copied += count as u64;
        }
        output.seek(SeekFrom::Start(
            index.entry_offset("player stats history.tmp"),
        ))?;
        output.write_all(&offset.to_le_bytes())?;
        output.write_all(&(size as u32).to_le_bytes())?;
        Some((old.size, size))
    };
    let mut next = archive.map_or(0, |(old_size, _)| old_size);
    let mut written = Vec::new();
    for loan in loans {
        let player_row = active.player_offset(loan.player);
        let offsets = active.record_offsets(loan.player);
        let count = offsets.iter().flatten().count() as u64;
        if count != 0 {
            let history = history
                .filter(|history| history.can_append(loan.player))
                .ok_or_else(unavailable)?;
            let year = loan.year.ok_or_else(unavailable)?;
            if let Some(&tail) = history.entries(loan.player).last() {
                output.seek(SeekFrom::Start(
                    length + u64::from(tail) * HISTORY_SIZE as u64 + 43,
                ))?;
            } else {
                output.seek(SeekFrom::Start(player_row + 24))?;
            }
            output.write_all(&(next as i32).to_le_bytes())?;
            let last = next + (count - 1) * HISTORY_SIZE as u64;
            output.seek(SeekFrom::Start(player_row + 28))?;
            output.write_all(&(last as i32).to_le_bytes())?;
            let first = next;
            let mut records = Vec::new();
            for (category, offset) in offsets.into_iter().enumerate() {
                let Some(offset) = offset else {
                    continue;
                };
                let mut row = [0; HISTORY_SIZE];
                row[..2].copy_from_slice(&year.to_le_bytes());
                row[2..6].copy_from_slice(&loan.origin.to_le_bytes());
                output.seek(SeekFrom::Start(offset))?;
                output.read_exact(&mut row[6..6 + RECORD_SIZE])?;
                output.seek(SeekFrom::Start(offset))?;
                output.write_all(&[0; RECORD_SIZE])?;
                row[38..42].copy_from_slice(&(-1_i32).to_le_bytes());
                row[42] = ((category as u8 + 1) << 3) | 1;
                let link = if next == last {
                    -1
                } else {
                    (next + HISTORY_SIZE as u64) as i32
                };
                row[43..].copy_from_slice(&link.to_le_bytes());
                output.seek(SeekFrom::Start(length + next))?;
                output.write_all(&row)?;
                next += HISTORY_SIZE as u64;
                records.push(row);
            }
            written.push((loan.player, first, records));
        }
        output.seek(SeekFrom::Start(player_row + 32))?;
        output.write_all(&[0; 4])?;
    }

    if let Some((_, size)) = archive {
        if next != size {
            return Err(invalid_copy());
        }
        output.seek(SeekFrom::Start(0))?;
        let verified_index = Index::read(&mut *output, length + size)?;
        let verified = History::read(
            output,
            verified_index.block("player stats.dat")?,
            verified_index.block("player stats history.tmp")?,
            active.player_count(),
        )?
        .ok_or_else(invalid_copy)?;
        for (player, first, rows) in written {
            let entries = verified.entries(player);
            let Some(appended) = entries.get(entries.len().saturating_sub(rows.len())..) else {
                return Err(invalid_copy());
            };
            let first_id = (first / HISTORY_SIZE as u64) as u32;
            if !verified.can_append(player)
                || !appended
                    .iter()
                    .copied()
                    .eq(first_id..first_id + rows.len() as u32)
                || verified.rows[first_id as usize..first_id as usize + rows.len()] != rows
            {
                return Err(invalid_copy());
            }
        }
    }
    for loan in loans {
        let mut row = [0; RECORD_SIZE];
        for offset in active.record_offsets(loan.player).into_iter().flatten() {
            output.seek(SeekFrom::Start(offset))?;
            output.read_exact(&mut row)?;
            if row != [0; RECORD_SIZE] {
                return Err(invalid_copy());
            }
        }
        output.seek(SeekFrom::Start(active.player_offset(loan.player) + 32))?;
        output.read_exact(&mut row[..4])?;
        if row[..4] != [0; 4] {
            return Err(invalid_copy());
        }
    }
    Ok(())
}

impl History {
    pub fn can_append(&self, player: i32) -> bool {
        self.players
            .get(player as usize)
            .is_some_and(|chain| chain.editable)
    }

    pub fn read(
        input: &mut (impl Read + Seek),
        stats: Block,
        archive: Block,
        player_count: u64,
    ) -> Result<Option<Self>> {
        if stats.size < 12 || !archive.size.is_multiple_of(HISTORY_SIZE as u64) {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(stats.offset))?;
        let mut header = [0; 8];
        input.read_exact(&mut header)?;
        let count = u32_at(&header, 4);
        let index = 8 + u64::from(count) * CATEGORY_STATS_SIZE;
        let Some(end) = player_count
            .checked_mul(PLAYER_STATS_SIZE)
            .and_then(|len| len.checked_add(index + 4))
        else {
            return Ok(None);
        };
        if end > stats.size || count > u32_at(&header, 0) {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(stats.offset + index))?;
        let mut declared = [0; 4];
        input.read_exact(&mut declared)?;
        if u64::from(u32::from_le_bytes(declared)) != player_count {
            return Ok(None);
        }
        let mut links = Vec::new();
        links
            .try_reserve_exact(player_count as usize)
            .map_err(|_| invalid("Índice do histórico grande demais."))?;
        let mut player = [0; PLAYER_STATS_SIZE as usize];
        for _ in 0..player_count {
            input.read_exact(&mut player)?;
            links.push((i32_at(&player, 24), i32_at(&player, 28)));
        }
        let count = (archive.size / HISTORY_SIZE as u64) as usize;
        let mut rows = Vec::new();
        rows.try_reserve_exact(count)
            .map_err(|_| invalid("O histórico do save é grande demais."))?;
        input.seek(SeekFrom::Start(archive.offset))?;
        for _ in 0..count {
            let mut row = [0; HISTORY_SIZE];
            input.read_exact(&mut row)?;
            rows.push(row);
        }
        let mut seen = Vec::new();
        seen.try_reserve_exact(count)
            .map_err(|_| invalid("O histórico do save é grande demais."))?;
        seen.resize(count, false);
        let mut players = Vec::new();
        players
            .try_reserve_exact(links.len())
            .map_err(|_| invalid("Índice do histórico grande demais."))?;
        for (mut offset, tail) in links {
            let mut entries = Vec::new();
            let mut last = -1;
            while offset != -1 {
                let index = (offset / HISTORY_SIZE as i32) as usize;
                if offset < 0 || offset % HISTORY_SIZE as i32 != 0 || index >= count || seen[index]
                {
                    return Ok(None);
                }
                seen[index] = true;
                entries.push(index as u32);
                last = offset;
                offset = i32_at(&rows[index], 43);
            }
            // The game can clear the cached tail or leave it inside a longer chain.
            let editable = tail == -1 || last == tail;
            if !editable
                && (tail < 0
                    || tail % HISTORY_SIZE as i32 != 0
                    || !entries.contains(&((tail / HISTORY_SIZE as i32) as u32)))
            {
                return Ok(None);
            }
            players.push(HistoryChain { entries, editable });
        }
        Ok(Some(Self {
            archive,
            rows,
            players,
        }))
    }

    pub fn entries(&self, player: i32) -> &[u32] {
        self.players
            .get(player as usize)
            .map(|chain| chain.entries.as_slice())
            .unwrap_or_default()
    }

    pub fn row(&self, id: u32) -> (u16, i32, u8, CareerStats) {
        let row = &self.rows[id as usize];
        (
            u16::from_le_bytes([row[0], row[1]]),
            i32_at(row, 2),
            (row[42] >> 3) & 7,
            CareerStats::from_record(STAT_OFFSETS.map(|offset| row[offset])),
        )
    }

    pub fn possible(&self, player: i32, id: u32) -> bool {
        if !self.can_append(player) {
            return false;
        }
        let (year, _, category, _) = self.row(id);
        if !(1800..=9999).contains(&year) || !matches!(category, 1..=5) {
            return false;
        }
        let valid_appearances = |id: u32| {
            let row = &self.rows[id as usize];
            row[6] >= row[7]
        };
        valid_appearances(id)
            && (!(2..=4).contains(&category)
                || self
                    .senior_record(player, id)
                    .is_some_and(valid_appearances))
    }

    fn senior_record(&self, player: i32, id: u32) -> Option<u32> {
        let row = &self.rows[id as usize];
        let mut totals = self.entries(player).iter().copied().filter(|&other| {
            let candidate = &self.rows[other as usize];
            row[..6] == candidate[..6]
                && (row[42] & 7) == (candidate[42] & 7)
                && (candidate[42] >> 3) & 7 == SENIOR
        });
        let total = totals.next()?;
        totals.next().is_none().then_some(total)
    }

    pub fn prepare(
        &self,
        player: i32,
        changes: &[(u32, CareerStats)],
        mut edits: BTreeMap<u32, CareerStats>,
    ) -> Result<BTreeMap<u32, CareerStats>> {
        // Recompute senior totals from the editable categories after every submission.
        edits.retain(|&id, _| self.row(id).2 != SENIOR);
        let owned = self.entries(player);
        for &(id, stats) in changes {
            if !owned.contains(&id) || !self.possible(player, id) {
                return Err(invalid(
                    "O registro de histórico está indisponível para edição.",
                ));
            }
            stats.record_bytes()?;
            if self.row(id).3 == stats {
                edits.remove(&id);
            } else {
                edits.insert(id, stats);
            }
        }
        let mut groups: BTreeMap<u32, [i16; 6]> = BTreeMap::new();
        for (&id, &after) in &edits {
            let (_, _, category, before) = self.row(id);
            if (2..=4).contains(&category) {
                let total = self.senior_record(player, id).unwrap();
                for ((delta, after), before) in groups
                    .entry(total)
                    .or_default()
                    .iter_mut()
                    .zip(after.bytes())
                    .zip(before.bytes())
                {
                    *delta = delta
                        .checked_add(i16::from(after) - i16::from(before))
                        .ok_or_else(|| {
                            invalid("O total da temporada excede os limites do jogo.")
                        })?;
                }
            }
        }
        for (id, diff) in groups {
            let before = self.row(id).3.bytes();
            let mut bytes = [0; 6];
            for (index, (&old, delta)) in before.iter().zip(diff).enumerate() {
                bytes[index] = i16::from(old)
                    .checked_add(delta)
                    .and_then(|value| u8::try_from(value).ok())
                    .ok_or_else(|| {
                        invalid("O total da temporada deve ficar entre 0 e 255 em cada campo.")
                    })?;
            }
            if bytes != before {
                let stats = CareerStats::from_bytes(bytes);
                stats.record_bytes()?;
                edits.insert(id, stats);
            }
        }
        Ok(edits)
    }

    pub fn patches(
        &self,
        id: u32,
        stats: CareerStats,
    ) -> Result<impl Iterator<Item = (u64, u8, u8)>> {
        let before = STAT_OFFSETS.map(|field| self.rows[id as usize][field]);
        let offset = self.archive.offset + u64::from(id) * HISTORY_SIZE as u64;
        Ok(STAT_OFFSETS
            .into_iter()
            .zip(before)
            .zip(stats.record_bytes()?)
            .filter_map(move |((field, old), new)| {
                (old != new).then_some((offset + field as u64, old, new))
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn archive(links: [(i32, i32); 2]) -> Option<History> {
        let stats_size = 12 + PLAYER_STATS_SIZE as usize * links.len();
        let mut bytes = vec![0; stats_size];
        bytes[8..12].copy_from_slice(&2u32.to_le_bytes());
        for (i, (head, tail)) in links.into_iter().enumerate() {
            let offset = 12 + i * PLAYER_STATS_SIZE as usize;
            bytes[offset + 24..offset + 28].copy_from_slice(&head.to_le_bytes());
            bytes[offset + 28..offset + 32].copy_from_slice(&tail.to_le_bytes());
        }
        for (category, goals, next) in [(2, 4, 47i32), (3, 2, 94), (SENIOR, 6, -1)] {
            let mut row = [0xA5; HISTORY_SIZE];
            row[0..2].copy_from_slice(&2000u16.to_le_bytes());
            row[2..6].copy_from_slice(&514i32.to_le_bytes());
            row[8] = goals;
            row[42] = category << 3;
            row[43..47].copy_from_slice(&next.to_le_bytes());
            bytes.extend_from_slice(&row);
        }
        let stats = Block {
            offset: 0,
            size: stats_size as u64,
        };
        let archive = Block {
            offset: stats_size as u64,
            size: (bytes.len() - stats_size) as u64,
        };
        History::read(&mut Cursor::new(bytes), stats, archive, 2).unwrap()
    }

    #[test]
    fn rejects_shared_unaligned_and_incorrect_tail_links() {
        assert!(archive([(0, 94), (47, 94)]).is_none());
        assert!(archive([(1, 94), (-1, -1)]).is_none());
        assert!(archive([(0, 141), (-1, -1)]).is_none());
        assert!(archive([(-1, 94), (-1, -1)]).is_none());
    }

    #[test]
    fn accepts_an_absent_tail_for_a_valid_history_chain() {
        let history = archive([(0, -1), (-1, -1)]).unwrap();
        assert_eq!(history.entries(0), [0, 1, 2]);
        assert!(history.possible(0, 0));
        assert!(archive([(0, -1), (47, -1)]).is_none());
    }

    #[test]
    fn keeps_histories_with_an_interior_tail_available_for_reading() {
        let history = archive([(0, 47), (-1, -1)]).unwrap();
        assert_eq!(history.entries(0), [0, 1, 2]);
        assert!(!history.possible(0, 0));
    }

    #[test]
    fn recomputes_official_totals_and_patches_only_changed_counters() {
        let history = archive([(0, 94), (-1, -1)]).unwrap();
        let league = history.row(0).3;
        let cup = history.row(1).3;
        let pending = history
            .prepare(
                0,
                &[
                    (0, CareerStats { goals: 7, ..league }),
                    (1, CareerStats { goals: 1, ..cup }),
                ],
                BTreeMap::new(),
            )
            .unwrap();
        assert_eq!(pending[&2].goals, 8);
        assert_eq!(
            history.patches(0, pending[&0]).unwrap().collect::<Vec<_>>(),
            [(history.archive.offset + 8, 4, 7)]
        );
        assert!(history.prepare(1, &[(0, league)], BTreeMap::new()).is_err());
        assert!(
            history
                .prepare(0, &[(2, pending[&2])], pending.clone())
                .is_err()
        );
        assert!(
            history
                .prepare(
                    0,
                    &[(
                        0,
                        CareerStats {
                            goals: 255,
                            ..league
                        }
                    )],
                    pending.clone()
                )
                .is_err()
        );
        let pending = history.prepare(0, &[(0, league)], pending).unwrap();
        assert!(!pending.contains_key(&0));
        assert_eq!(pending[&2].goals, 5);
        assert!(history.prepare(0, &[(1, cup)], pending).unwrap().is_empty());
    }
}
