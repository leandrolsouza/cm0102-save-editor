use crate::{
    Index, Result, i32_at, invalid, latin1,
    session::{Patch, visit_rows},
    u32_at,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom, Write},
};

const SIZE: usize = 26;
const BLOCK: &str = "club_comp_history.dat";
const DESCRIPTOR: u64 = 812;
const COUNT: usize = 55;
pub(crate) const EMPTY: i32 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ResultFields {
    pub year: i16,
    pub clubs: [i32; 3],
}

pub(crate) struct HonourRecord {
    offset: u64,
    raw: [u8; SIZE],
}

impl HonourRecord {
    pub fn competition(&self) -> i32 {
        i32_at(&self.raw, 4)
    }

    pub fn fields(&self) -> ResultFields {
        ResultFields {
            year: i16::from_le_bytes([self.raw[8], self.raw[9]]),
            clubs: [10, 14, 18].map(|offset| i32_at(&self.raw, offset)),
        }
    }

    fn encode(&self, fields: ResultFields) -> [u8; SIZE] {
        let mut raw = self.raw;
        raw[8..10].copy_from_slice(&fields.year.to_le_bytes());
        for (bytes, id) in raw[10..22]
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(fields.clubs)
        {
            *bytes = id.to_le_bytes();
        }
        raw
    }
}

pub(crate) struct HonourEdit {
    pub owner: i32,
    pub fields: ResultFields,
}

#[derive(Default)]
pub(crate) struct ClubHonours {
    pub records: Vec<HonourRecord>,
    pub edits: BTreeMap<usize, HonourEdit>,
    pub additions: BTreeMap<usize, (i32, HonourRecord)>,
    pub removals: BTreeMap<usize, i32>,
    next_key: usize,
    growth: Option<(crate::Block, u64, u64)>,
    order_recognized: bool,
}

impl ClubHonours {
    pub fn read(input: &mut BufReader<File>, index: &Index) -> Result<Self> {
        let mut table = Self::default();
        let Ok(block) = index.block(BLOCK) else {
            return Ok(table);
        };
        if !block.size.is_multiple_of(SIZE as u64) {
            return Ok(table);
        }
        visit_rows::<SIZE>(input, block, |offset, row| {
            table.records.push(HonourRecord { offset, raw: *row });
            Ok(())
        })?;
        table.order_recognized = table.records.windows(2).all(|pair| {
            let (a, b) = (&pair[0], &pair[1]);
            a.competition() < b.competition()
                || (a.competition() == b.competition() && a.fields().year >= b.fields().year)
        });
        table.next_key = table.records.len();
        if table.order_recognized
            && let Ok(database) = index.block("index.dat")
            && DESCRIPTOR + 67 <= database.size
        {
            let offset = database.offset + DESCRIPTOR;
            input.seek(SeekFrom::Start(offset))?;
            let mut descriptor = [0; 67];
            input.read_exact(&mut descriptor)?;
            let count = u32_at(&descriptor, COUNT) as usize;
            let ids: BTreeSet<_> = table
                .records
                .iter()
                .map(|row| i32_at(&row.raw, 0))
                .collect();
            if latin1(&descriptor[..51]) == BLOCK
                && count == table.records.len()
                && ids.len() == count
                && ids.first().is_none_or(|&id| id >= 0)
            {
                table.growth = Some((block, index.entry_offset(BLOCK), offset + COUNT as u64));
            }
        }
        Ok(table)
    }

    pub fn can_add(&self) -> bool {
        self.growth.is_some() && !self.records.is_empty()
    }

    pub fn can_remove(&self, id: usize) -> bool {
        self.growth.is_some() && id < self.records.len() && !self.removals.contains_key(&id)
    }

    fn is_resized(&self) -> bool {
        !self.additions.is_empty() || !self.removals.is_empty()
    }

    pub fn record(&self, id: usize) -> Option<&HonourRecord> {
        self.records
            .get(id)
            .or_else(|| self.additions.get(&id).map(|(_, row)| row))
    }

    pub fn fields(&self, index: usize) -> ResultFields {
        self.edits
            .get(&index)
            .map_or_else(|| self.record(index).unwrap().fields(), |edit| edit.fields)
    }

    pub fn year_editable(&self) -> bool {
        self.order_recognized
    }

    pub fn stage(&mut self, index: usize, owner: i32, fields: ResultFields) -> Result<()> {
        let record = self.record(index).unwrap();
        let current = self.fields(index);
        if self.removals.contains_key(&index) {
            return Err(invalid("Desfaça a remoção antes de editar este pódio."));
        }
        if fields.year != current.year {
            if !self.year_editable() || !(1..=9999).contains(&fields.year) {
                return Err(invalid(
                    "O ano está fora da faixa de edição ou da estrutura reconhecida.",
                )
                .at("honour-year"));
            }
            if self
                .records
                .iter()
                .enumerate()
                .chain(self.additions.iter().map(|(&id, (_, row))| (id, row)))
                .any(|(id, other)| {
                    id != index
                        && other.competition() == record.competition()
                        && self.fields(id).year == fields.year
                        && (record.fields().year != fields.year
                            || other.fields().year != fields.year)
                })
            {
                return Err(invalid(
                    "Já existe um registro desta competição para o ano informado.",
                )
                .at("honour-year"));
            }
        }
        if fields == record.fields() {
            self.edits.remove(&index);
        } else {
            let owner = self.edits.get(&index).map_or(owner, |edit| edit.owner);
            self.edits.insert(index, HonourEdit { owner, fields });
        }
        Ok(())
    }

    pub fn add(&mut self, owner: i32, competition: i32, fields: ResultFields) -> Result<()> {
        if !self.can_add() {
            return Err(invalid(
                "A inclusão de pódios está indisponível neste save.",
            ));
        }
        if self
            .records
            .iter()
            .enumerate()
            .chain(self.additions.iter().map(|(&id, (_, row))| (id, row)))
            .any(|(id, row)| {
                row.competition() == competition && self.fields(id).year == fields.year
            })
        {
            return Err(
                invalid("Já existe um registro desta competição para o ano informado.")
                    .at("honour-year"),
            );
        }
        let record_id = self
            .records
            .iter()
            .chain(self.additions.values().map(|(_, row)| row))
            .map(|row| i32_at(&row.raw, 0))
            .max()
            .unwrap_or(-1)
            .checked_add(1)
            .ok_or_else(|| invalid("O histórico atingiu o limite de registros."))?;
        let mut raw = [0; SIZE];
        raw[..4].copy_from_slice(&record_id.to_le_bytes());
        raw[4..8].copy_from_slice(&competition.to_le_bytes());
        raw[22..26].copy_from_slice(&EMPTY.to_le_bytes());
        let mut row = HonourRecord { offset: 0, raw };
        row.raw = row.encode(fields);
        let key = self.next_key;
        self.next_key = key
            .checked_add(1)
            .ok_or_else(|| invalid("O histórico atingiu o limite de registros."))?;
        self.additions.insert(key, (owner, row));
        Ok(())
    }

    pub fn patches(&self) -> Vec<Patch> {
        if self.is_resized() {
            return Vec::new();
        }
        let mut patches = Vec::new();
        let mut reordered: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
        for (&id, edit) in &self.edits {
            let row = &self.records[id];
            if row.fields().year != edit.fields.year {
                reordered.entry(row.competition()).or_default();
            }
        }
        for (index, row) in self.records.iter().enumerate() {
            if let Some(group) = reordered.get_mut(&row.competition()) {
                group.push(index);
            } else if let Some(edit) = self.edits.get(&index) {
                let raw = row.encode(edit.fields);
                for offset in [10, 14, 18] {
                    if row.raw[offset..offset + 4] != raw[offset..offset + 4] {
                        patches.push(Patch::number(
                            row.offset + offset as u64,
                            i32_at(&row.raw, offset) as u32,
                            i32_at(&raw, offset) as u32,
                        ));
                    }
                }
            }
        }
        for group in reordered.values() {
            let mut order = group.clone();
            order.sort_by_key(|&id| std::cmp::Reverse(self.fields(id).year));
            for (&slot, id) in group.iter().zip(order) {
                let row = &self.records[slot];
                let after = self.records[id].encode(self.fields(id));
                if row.raw != after {
                    patches.push(Patch::bytes(row.offset, row.raw, after));
                }
            }
        }
        patches
    }

    fn resized_rows(&self) -> Vec<[u8; SIZE]> {
        let mut rows: Vec<_> = self
            .records
            .iter()
            .enumerate()
            .chain(self.additions.iter().map(|(&id, (_, row))| (id, row)))
            .filter(|(id, _)| !self.removals.contains_key(id))
            .map(|(id, row)| row.encode(self.fields(id)))
            .collect();
        rows.sort_by_key(|row| {
            (
                i32_at(row, 4),
                std::cmp::Reverse(i16::from_le_bytes([row[8], row[9]])),
            )
        });
        rows
    }

    pub fn write_resized(
        &self,
        output: &mut File,
        length: u64,
        patches: &mut Vec<Patch>,
    ) -> Result<u64> {
        if !self.is_resized() {
            return Ok(length);
        }
        let unavailable = || invalid("A tabela de histórico excede os limites do save.");
        let (block, entry, count_offset) = self.growth.ok_or_else(unavailable)?;
        let count = self
            .records
            .len()
            .checked_add(self.additions.len())
            .and_then(|count| count.checked_sub(self.removals.len()))
            .and_then(|count| u32::try_from(count).ok())
            .ok_or_else(unavailable)?;
        let size = count.checked_mul(SIZE as u32).ok_or_else(unavailable)?;
        let start = u32::try_from(length).map_err(|_| unavailable())?;
        let end = start.checked_add(size).ok_or_else(unavailable)?;
        let rows = self.resized_rows();
        output.seek(SeekFrom::Start(block.offset))?;
        for original in &self.records {
            let mut raw = [0; SIZE];
            output.read_exact(&mut raw)?;
            if raw != original.raw {
                return Err(invalid(
                    "Os dados de origem mudaram. Abra o save novamente.",
                ));
            }
        }
        output.seek(SeekFrom::Start(length))?;
        for row in rows {
            output.write_all(&row)?;
        }
        patches.extend([
            Patch::number(entry, block.offset as u32, start),
            Patch::number(entry + 4, block.size as u32, size),
            Patch::number(count_offset, self.records.len() as u32, count),
        ]);
        Ok(u64::from(end))
    }

    pub fn verify_resized(&self, output: &mut File, index: &Index) -> Result<()> {
        if self.is_resized() {
            let copy = Self::read(&mut BufReader::new(output.try_clone()?), index)?;
            if copy.growth.is_none()
                || !copy
                    .records
                    .iter()
                    .map(|row| row.raw)
                    .eq(self.resized_rows())
            {
                return Err(invalid(
                    "O histórico de competições exportado não confere com a revisão.",
                ));
            }
        }
        Ok(())
    }
}
