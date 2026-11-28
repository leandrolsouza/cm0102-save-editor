use crate::{Block, CareerStats, Index, Result, i32_at, invalid, session::Patch, u32_at};
use std::{
    collections::BTreeMap,
    io::{self, Read, Seek, SeekFrom, Write},
};

pub(crate) const ACTIVE_FIRST: u32 = 1 << 31;
pub(crate) const ACTIVE_LEAGUE: u32 = ACTIVE_FIRST + 1;
pub(crate) const CATEGORY_COUNT: usize = 6;
pub(crate) const RECORD_SIZE: usize = 32;
const PLAYER_SIZE: usize = 39;
const OFFSETS: [usize; 6] = [0, 1, 2, 6, 10, 11];
const EMPTY: CareerStats = CareerStats {
    starts: 0,
    substitute_apps: 0,
    goals: 0,
    assists: 0,
    yellow_cards: 0,
    red_cards: 0,
};

struct Links {
    categories: [i32; CATEGORY_COUNT],
    league: [i16; 2],
}

pub(crate) struct ActiveStats {
    block: Block,
    entry_offset: u64,
    capacity: u32,
    values: Vec<CareerStats>,
    players: Vec<Links>,
}

impl ActiveStats {
    pub fn has_linked_records(&self, player: i32) -> bool {
        self.players[player as usize]
            .categories
            .iter()
            .any(|&slot| slot >= 0)
    }

    pub fn record_offsets(&self, player: i32) -> [Option<u64>; CATEGORY_COUNT] {
        self.players[player as usize].categories.map(|slot| {
            (slot >= 0).then(|| self.block.offset + 8 + slot as u64 * RECORD_SIZE as u64)
        })
    }

    pub fn player_offset(&self, player: i32) -> u64 {
        self.block.offset
            + 12
            + self.values.len() as u64 * RECORD_SIZE as u64
            + player as u64 * PLAYER_SIZE as u64
    }

    pub fn player_count(&self) -> u64 {
        self.players.len() as u64
    }

    pub fn read(
        input: &mut (impl Read + Seek),
        block: Block,
        entry_offset: u64,
        player_count: u64,
    ) -> Result<Option<Self>> {
        if block.size < 12 {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(block.offset))?;
        let mut header = [0; 8];
        input.read_exact(&mut header)?;
        let capacity = u32_at(&header, 0);
        let count = u32_at(&header, 4);
        let prefix = 8 + u64::from(count) * RECORD_SIZE as u64;
        let Some(end) = player_count
            .checked_mul(PLAYER_SIZE as u64)
            .and_then(|len| len.checked_add(prefix + 4))
        else {
            return Ok(None);
        };
        if count > capacity || end > block.size {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(block.offset + prefix))?;
        let mut declared = [0; 4];
        input.read_exact(&mut declared)?;
        if u64::from(u32::from_le_bytes(declared)) != player_count {
            return Ok(None);
        }
        let mut players = Vec::new();
        let mut seen = Vec::new();
        players
            .try_reserve_exact(player_count as usize)
            .map_err(|_| invalid("Índice de estatísticas grande demais."))?;
        seen.try_reserve_exact(count as usize)
            .map_err(|_| invalid("Tabela de estatísticas grande demais."))?;
        seen.resize(count as usize, false);
        for _ in 0..player_count {
            let mut row = [0; PLAYER_SIZE];
            input.read_exact(&mut row)?;
            let categories = std::array::from_fn(|field| i32_at(&row, field * 4));
            for slot in categories {
                if slot == -1 {
                    continue;
                }
                let Some(owned) = seen.get_mut(slot as usize) else {
                    return Ok(None);
                };
                if std::mem::replace(owned, true) {
                    return Ok(None);
                }
            }
            players.push(Links {
                categories,
                league: [32, 34].map(|i| i16::from_le_bytes([row[i], row[i + 1]])),
            });
        }
        input.seek(SeekFrom::Start(block.offset + 8))?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(count as usize)
            .map_err(|_| invalid("Tabela de estatísticas grande demais."))?;
        for owned in seen {
            let mut row = [0; RECORD_SIZE];
            input.read_exact(&mut row)?;
            if owned && (row[14..16] == [255, 255] || row[0] < row[1]) {
                return Ok(None);
            }
            values.push(CareerStats::from_record(OFFSETS.map(|i| row[i])));
        }
        Ok(Some(Self {
            block,
            entry_offset,
            capacity,
            values,
            players,
        }))
    }

    pub fn entries(&self, player: i32) -> std::ops::Range<u32> {
        let count = if self.players.get(player as usize).is_some() {
            CATEGORY_COUNT as u32
        } else {
            0
        };
        ACTIVE_FIRST..ACTIVE_FIRST + count
    }

    pub fn original(&self, player: i32, id: u32) -> CareerStats {
        let row = self.players[player as usize].categories[(id - ACTIVE_FIRST) as usize];
        self.values.get(row as usize).copied().unwrap_or(EMPTY)
    }

    pub fn prepare(
        &self,
        player: i32,
        changes: &[(u32, CareerStats)],
        mut edits: BTreeMap<u32, CareerStats>,
    ) -> Result<BTreeMap<u32, CareerStats>> {
        let total = ACTIVE_FIRST + 5;
        edits.remove(&total);
        for &(id, stats) in changes {
            if id == total || !self.entries(player).any(|entry| entry == id) {
                return Err(invalid(
                    "A categoria da temporada atual está indisponível para edição.",
                ));
            }
            stats.record_bytes()?;
            if self.original(player, id) == stats {
                edits.remove(&id);
            } else {
                edits.insert(id, stats);
            }
        }
        let mut result = self.original(player, total).bytes().map(i16::from);
        for (&id, &after) in edits.range(ACTIVE_FIRST + 1..=ACTIVE_FIRST + 3) {
            for ((value, before), after) in result
                .iter_mut()
                .zip(self.original(player, id).bytes())
                .zip(after.bytes())
            {
                *value += i16::from(after) - i16::from(before);
            }
        }
        let mut stats = [0; 6];
        for (value, slot) in result.into_iter().zip(&mut stats) {
            *slot = u8::try_from(value).map_err(|_| {
                invalid("O total da temporada deve ficar entre 0 e 255 em cada campo.")
            })?;
        }
        let stats = CareerStats::from_bytes(stats);
        stats.record_bytes()?;
        if self.original(player, total) != stats {
            edits.insert(total, stats);
        }
        Ok(edits)
    }

    pub fn league_after(&self, player: i32, differences: [i64; 2]) -> Result<[i16; 2]> {
        let mut league = self.players[player as usize].league;
        for (old, delta) in league.iter_mut().zip(differences) {
            if delta == 0 {
                continue;
            }
            *old = i16::try_from(i64::from(*old) + delta)
                .ok()
                .filter(|&value| value >= 0)
                .ok_or_else(|| {
                    invalid("O acumulado de liga pelo clube excede o limite do jogo.")
                })?;
        }
        Ok(league)
    }

    pub fn verify(
        &self,
        output: &mut (impl Read + Seek),
        index: &Index,
        edits: &BTreeMap<i32, BTreeMap<u32, CareerStats>>,
        league_totals: &BTreeMap<i32, [i16; 2]>,
    ) -> Result<()> {
        if league_totals.is_empty()
            && !edits
                .values()
                .any(|rows| rows.range(ACTIVE_FIRST..).next().is_some())
        {
            return Ok(());
        }
        let invalid_copy = || invalid("A verificação das estatísticas da temporada falhou.");
        let verified = Self::read(
            output,
            index.block("player stats.dat")?,
            self.entry_offset,
            self.players.len() as u64,
        )?
        .ok_or_else(invalid_copy)?;
        for (&player, rows) in edits {
            for (&id, &after) in rows.range(ACTIVE_FIRST..) {
                if verified.original(player, id) != after {
                    return Err(invalid_copy());
                }
            }
        }
        for (&player, &total) in league_totals {
            if verified.players[player as usize].league != total {
                return Err(invalid_copy());
            }
        }
        Ok(())
    }

    pub fn export(
        &self,
        input: &mut (impl Read + Seek),
        output: &mut (impl Write + Seek),
        length: u64,
        edits: &BTreeMap<i32, BTreeMap<u32, CareerStats>>,
        league_totals: &BTreeMap<i32, [i16; 2]>,
        patches: &mut Vec<Patch>,
    ) -> Result<u64> {
        let entries = || {
            edits.iter().flat_map(|(&player, rows)| {
                rows.range(ACTIVE_FIRST..)
                    .map(move |(&id, &stats)| (player, (id - ACTIVE_FIRST) as usize, stats))
            })
        };
        let count = self.values.len() as u64;
        let prefix = 8 + count * RECORD_SIZE as u64;
        let extra = entries()
            .filter(|&(player, category, _)| {
                self.players[player as usize].categories[category] == -1
            })
            .count() as u64;
        let inserted = extra * RECORD_SIZE as u64;
        let base = if extra == 0 {
            self.block.offset
        } else {
            length
        };
        if extra != 0 {
            let too_large = || invalid("A tabela de estatísticas excede o limite do save.");
            let new_count = u32::try_from(count + extra).map_err(|_| too_large())?;
            let new_size = u32::try_from(self.block.size + inserted).map_err(|_| too_large())?;
            let new_offset = u32::try_from(base).map_err(|_| too_large())?;
            let old_offset = u32::try_from(self.block.offset).map_err(|_| too_large())?;
            let old_size = u32::try_from(self.block.size).map_err(|_| too_large())?;
            let capacity = self
                .capacity
                .checked_add(
                    new_count
                        .saturating_sub(self.capacity)
                        .div_ceil(100)
                        .checked_mul(100)
                        .ok_or_else(too_large)?,
                )
                .ok_or_else(too_large)?;
            input.seek(SeekFrom::Start(self.block.offset + 8))?;
            output.seek(SeekFrom::Start(base))?;
            output.write_all(&capacity.to_le_bytes())?;
            output.write_all(&new_count.to_le_bytes())?;
            copy_exact(input, output, prefix - 8)?;
            for (player, category, stats) in entries() {
                if self.players[player as usize].categories[category] != -1 {
                    continue;
                }
                let mut row = [0; RECORD_SIZE];
                for (offset, value) in OFFSETS.into_iter().zip(stats.record_bytes()?) {
                    row[offset] = value;
                }
                output.write_all(&row)?;
            }
            copy_exact(input, output, self.block.size - prefix)?;
            patches.extend([
                Patch::number(self.entry_offset, old_offset, new_offset),
                Patch::number(self.entry_offset + 4, old_size, new_size),
            ]);
        }
        let mut next = count as u32;
        for (player, category, after) in entries() {
            let player_row = base + prefix + inserted + 4 + (PLAYER_SIZE as u64 * player as u64);
            let links = &self.players[player as usize];
            let row = links.categories[category];
            if row == -1 {
                patches.push(Patch::number(
                    player_row + (4 * category) as u64,
                    u32::MAX,
                    next,
                ));
                next += 1;
            } else {
                let offset = base + 8 + row as u64 * RECORD_SIZE as u64;
                for ((field, before), after) in OFFSETS
                    .into_iter()
                    .zip(self.values[row as usize].record_bytes()?)
                    .zip(after.record_bytes()?)
                {
                    if before != after {
                        patches.push(Patch::bytes(offset + field as u64, [before], [after]));
                    }
                }
            }
        }
        for (&player, &after) in league_totals {
            let player_row = base + prefix + inserted + 4 + (PLAYER_SIZE as u64 * player as u64);
            let before = self.players[player as usize].league;
            for (field, (before, after)) in before.into_iter().zip(after).enumerate() {
                if before != after {
                    patches.push(Patch::bytes(
                        player_row + 32 + (field as u64 * 2),
                        before.to_le_bytes(),
                        after.to_le_bytes(),
                    ));
                }
            }
        }
        Ok(if extra == 0 {
            length
        } else {
            base + self.block.size + inserted
        })
    }
}

fn copy_exact(input: &mut impl Read, output: &mut impl Write, bytes: u64) -> Result<()> {
    if io::copy(&mut input.take(bytes), output)? != bytes {
        return Err(invalid(
            "A tabela de estatísticas mudou durante a exportação.",
        ));
    }
    Ok(())
}
