use crate::{Block, Result, date::Date, i32_at, invalid, u32_at};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
};

const RECORD_SIZE: u64 = 9;
const MAX_COUNT: usize = i16::MAX as usize;
const OFFER_SIZE: usize = 65;
const STAFF_INFO_SIZE: u64 = 8;
const CLUB_INFO_SIZE: usize = 16;
const DATED_OFFER_SIZE: usize = 12;
const WORK_PERMIT_SIZE: usize = 14;

pub struct TransferRequest<'a> {
    pub club_id: i32,
    pub date: &'a str,
    pub fee: i32,
    pub wage: i32,
    pub contract_end: &'a str,
}

#[derive(Clone, Copy)]
pub(crate) struct PlannedTransfer {
    pub owner: i32,
    pub destination: i32,
    pub booked_on: Date,
    pub date: Date,
    pub fee: i32,
    pub wage: i32,
    pub contract_end: Date,
}

pub(crate) struct TransferBatch<'a> {
    pub deals: &'a [PlannedTransfer],
    pub releases: &'a BTreeMap<i32, i32>,
}

pub(crate) struct FutureDeal {
    pub destination: i32,
    pub date: Date,
    pub fee: i32,
    pub slot: u32,
}

struct TransferOffer {
    owner: i32,
    destination: i32,
    fee: i32,
    status: u8,
}

#[derive(Default)]
struct StaffTransferFlags {
    agreed: HashSet<i32>,
    work_permits: HashSet<i32>,
}

impl StaffTransferFlags {
    fn read_row(&mut self, id: i32, flags: u8) {
        if flags & 0x50 != 0 {
            self.agreed.insert(id);
        }
        if flags & 0x20 != 0 {
            self.work_permits.insert(id);
        }
    }
}

pub(crate) struct ReleaseQueue {
    pub block: Block,
    pub entry_offset: u64,
    count_position: u64,
    after_records: u64,
    owners: HashSet<i32>,
    future: HashMap<i32, FutureDeal>,
    agreed: HashSet<i32>,
    work_permits: HashMap<i32, i32>,
    offer_capacity: u32,
    offer_count: u32,
    offer_end: u64,
    offer_owners: HashSet<i32>,
    future_count_position: u64,
    future_rows: Vec<(Date, [u8; DATED_OFFER_SIZE])>,
    staff_position: u64,
    pub club_info_position: u64,
    loan_counts: Vec<u8>,
}

#[derive(Clone, Copy)]
pub(crate) struct TransferLayout {
    pub clubs: u64,
    pub staff: u64,
}

impl ReleaseQueue {
    pub fn contains(&self, id: i32) -> bool {
        self.owners.contains(&id)
    }

    pub fn has_room(&self, staged: usize) -> bool {
        self.owners.len().saturating_add(staged) < MAX_COUNT
    }

    pub fn future_deal(&self, id: i32) -> Option<&FutureDeal> {
        self.future.get(&id)
    }

    pub fn has_agreed_deal(&self, id: i32) -> bool {
        self.agreed.contains(&id) || self.future.contains_key(&id)
    }

    pub fn has_work_permit(&self, id: i32, nation: i32) -> bool {
        self.work_permits.get(&id) == Some(&nation)
    }

    pub fn loan_count_change(&self, club: i32, added: usize) -> Result<(u64, u8, u8)> {
        let index = usize::try_from(club).ok();
        let Some((index, &before)) =
            index.and_then(|index| self.loan_counts.get(index).map(|count| (index, count)))
        else {
            return Err(
                invalid("O contador de empréstimos do clube está indisponível.")
                    .at("new-loan-club"),
            );
        };
        let after = usize::from(before)
            .checked_add(added)
            .and_then(|value| i8::try_from(value).ok())
            .ok_or_else(|| {
                invalid("O contador de empréstimos do clube atingiu o limite do formato.")
                    .at("new-loan-club")
            })?;
        Ok((index as u64 * CLUB_INFO_SIZE as u64, before, after as u8))
    }

    pub fn has_existing_offer(&self, id: i32) -> bool {
        self.offer_owners.contains(&id)
    }

    pub fn first_new_slot(&self) -> u32 {
        self.offer_capacity
    }

    pub fn read(
        input: &mut (impl Read + Seek),
        block: Block,
        entry_offset: u64,
        layout: TransferLayout,
    ) -> Result<Option<Self>> {
        let Some(mut cursor) = TransferCursor::new(input, block) else {
            return Ok(None);
        };
        let parsed = (|| -> Option<Self> {
            let mut offers = HashMap::new();
            let mut offer_capacity = 0;
            let mut offer_count = 0;
            let mut offer_end = 0;
            for primary in [true, false] {
                let capacity = cursor.count32()?;
                let count = cursor.count32()?;
                if count > capacity || count > cursor.remaining() / (OFFER_SIZE as u64 + 4) {
                    return None;
                }
                for _ in 0..count {
                    if primary {
                        let row = cursor.bytes::<OFFER_SIZE>()?;
                        let slot = u32_at(&row, 32);
                        if u64::from(slot) >= capacity
                            || offers
                                .insert(
                                    slot,
                                    TransferOffer {
                                        owner: i32_at(&row, 12),
                                        destination: i32_at(&row, 8),
                                        fee: i32_at(&row, 27),
                                        status: row[44],
                                    },
                                )
                                .is_some()
                        {
                            return None;
                        }
                    } else {
                        cursor.skip(OFFER_SIZE as u64)?;
                    }
                    cursor.list16(4)?;
                    cursor.list16(7)?;
                }
                if primary {
                    offer_capacity = capacity as u32;
                    offer_count = count as u32;
                    offer_end = cursor.position;
                }
            }
            for _ in 0..150 {
                cursor.list16(4)?;
            }
            cursor.skip(10)?;

            // The scouting archive stores two arrays for each of its 16 counts.
            cursor.list32(8)?;
            let mut entries: u64 = 0;
            for _ in 0..16 {
                entries = entries.checked_add(cursor.count32()?)?;
            }
            cursor.skip(4)?;
            cursor.records(entries, 24)?;
            if layout.clubs > cursor.remaining() / 9 {
                return None;
            }
            let mut club_histories = 0;
            for _ in 0..layout.clubs {
                // A nonzero serialized pointer marks a club with 40 records.
                club_histories += u64::from(cursor.word32()? != 0);
                cursor.skip(5)?;
            }
            cursor.records(club_histories, 40 * 37)?;

            cursor.skip(4)?;
            cursor.list32(37)?;
            let future_count_position = cursor.position;
            let future_count = cursor.count32()?;
            if future_count > cursor.remaining() / DATED_OFFER_SIZE as u64 {
                return None;
            }
            let mut future = HashMap::new();
            let mut future_rows = Vec::new();
            for _ in 0..future_count {
                let row = cursor.bytes::<DATED_OFFER_SIZE>()?;
                let slot = u32_at(&row, 8);
                let offer = offers.get(&slot)?;
                let date = Date::decode(row[..8].try_into().unwrap())?;
                if offer.status != 19
                    || !u64::try_from(offer.owner).is_ok_and(|id| id < layout.staff)
                    || !u64::try_from(offer.destination).is_ok_and(|id| id < layout.clubs)
                    || future
                        .insert(
                            offer.owner,
                            FutureDeal {
                                destination: offer.destination,
                                date,
                                fee: offer.fee,
                                slot,
                            },
                        )
                        .is_some()
                {
                    return None;
                }
                future_rows.push((date, row));
            }
            let staff_position = cursor.position;
            let staff_flags = cursor.staff_flags(layout.staff)?;
            cursor.list16(13)?;
            for _ in 0..3 {
                cursor.list32(13)?;
            }
            let club_info_position = cursor.position;
            let loan_counts = cursor.club_loan_counts(layout.clubs)?;

            let count_position = cursor.position;
            let count = cursor.count16()?;
            if count > MAX_COUNT as u64 || count > cursor.remaining() / RECORD_SIZE {
                return None;
            }
            let mut owners = HashSet::new();
            for _ in 0..count {
                let owner = cursor.word32()?;
                if u64::from(owner) >= layout.staff || !owners.insert(i32::try_from(owner).ok()?) {
                    return None;
                }
                cursor.skip(RECORD_SIZE - 4)?;
            }
            let after_records = cursor.position;
            let work_permits = cursor.work_permits(&staff_flags.work_permits)?;
            cursor.list16(80)?;
            (cursor.remaining() == 0).then_some(Self {
                block,
                entry_offset,
                count_position,
                after_records,
                owners,
                future,
                agreed: staff_flags.agreed,
                work_permits,
                offer_capacity,
                offer_count,
                offer_end,
                offer_owners: offers.values().map(|offer| offer.owner).collect(),
                future_count_position,
                future_rows,
                staff_position,
                club_info_position,
                loan_counts,
            })
        })();
        if let Some(error) = cursor.error {
            return Err(error.into());
        }
        Ok(parsed)
    }

    pub fn rewrite(
        &self,
        source: &mut (impl Read + Seek),
        output: &mut File,
        layout: TransferLayout,
        offset: u64,
        batch: TransferBatch<'_>,
    ) -> Result<(Block, u64)> {
        let TransferBatch { deals, releases } = batch;
        let count = self.owners.len() + releases.len();
        if count > MAX_COUNT {
            return Err(invalid("A fila de dispensas atingiu o limite do jogo."));
        }
        let transfer_count = deals.len() as u64;
        let size = self.block.size
            + releases.len() as u64 * RECORD_SIZE
            + transfer_count * (OFFER_SIZE + 4 + DATED_OFFER_SIZE) as u64;
        if u32::try_from(size).is_err() || u32::try_from(offset).is_err() {
            return Err(invalid(
                "O bloco de transferências ficaria fora dos limites do índice.",
            ));
        }
        output.seek(SeekFrom::Start(offset))?;
        source.seek(SeekFrom::Start(self.block.offset))?;
        if !deals.is_empty() {
            self.write_future(source, output, deals)?;
        }
        copy_until(source, output, self.count_position)?;
        output.write_all(&(count as u16).to_le_bytes())?;
        source.seek(SeekFrom::Start(self.count_position + 2))?;
        copy_bytes(source, output, self.after_records - self.count_position - 2)?;
        let records_start = output.stream_position()?;
        for (&id, &compensation) in releases {
            output.write_all(&release_record(id, compensation))?;
        }
        copy_bytes(
            source,
            output,
            self.block.offset + self.block.size - self.after_records,
        )?;

        let block = Block { offset, size };
        let verified = Self::read(output, block, self.entry_offset, layout)?
            .filter(|queue| queue.owners.len() == count && self.owners.is_subset(&queue.owners));
        let verified =
            verified.ok_or_else(|| invalid("A verificação da fila de dispensas falhou."))?;
        for deal in deals {
            if !verified.future_deal(deal.owner).is_some_and(|saved| {
                saved.destination == deal.destination
                    && saved.date == deal.date
                    && saved.fee == deal.fee
            }) || !verified.agreed.contains(&deal.owner)
            {
                return Err(invalid(
                    "A verificação das transferências agendadas falhou.",
                ));
            }
        }
        output.seek(SeekFrom::Start(records_start))?;
        for (&id, &compensation) in releases {
            let mut row = [0; RECORD_SIZE as usize];
            output.read_exact(&mut row)?;
            if row != release_record(id, compensation) {
                return Err(invalid("A verificação dos registros de dispensa falhou."));
            }
        }
        Ok((block, verified.club_info_position))
    }

    fn write_future(
        &self,
        source: &mut (impl Read + Seek),
        output: &mut File,
        deals: &[PlannedTransfer],
    ) -> Result<()> {
        let count = deals.len() as u32;
        let capacity = self
            .offer_capacity
            .checked_add(count)
            .filter(|&n| n <= i32::MAX as u32)
            .ok_or_else(|| invalid("O catálogo de propostas atingiu o limite do jogo."))?;
        if self
            .future_rows
            .windows(2)
            .any(|rows| rows[0].0 > rows[1].0)
        {
            return Err(invalid(
                "A lista de transferências deste save está fora da ordem esperada.",
            ));
        }
        output.write_all(&capacity.to_le_bytes())?;
        output.write_all(&(self.offer_count + count).to_le_bytes())?;
        source.seek(SeekFrom::Start(self.block.offset + 8))?;
        copy_until(source, output, self.offer_end)?;
        for (index, deal) in deals.iter().enumerate() {
            output.write_all(&offer_record(deal, self.offer_capacity + index as u32))?;
        }
        copy_until(source, output, self.future_count_position)?;
        let future_count = u32::try_from(self.future_rows.len() + deals.len())
            .ok()
            .filter(|&n| n <= i32::MAX as u32)
            .ok_or_else(|| {
                invalid("A lista de transferências agendadas atingiu o limite do jogo.")
            })?;
        output.write_all(&future_count.to_le_bytes())?;
        let mut dates: Vec<_> = deals
            .iter()
            .enumerate()
            .map(|(index, deal)| (deal.date, self.offer_capacity + index as u32))
            .collect();
        dates.sort_unstable();
        let mut dates = dates.into_iter().peekable();
        for (date, row) in &self.future_rows {
            while dates.peek().is_some_and(|(next, _)| next < date) {
                let (next, slot) = dates.next().unwrap();
                output.write_all(&dated_offer(next, slot))?;
            }
            output.write_all(row)?;
        }
        for (date, slot) in dates {
            output.write_all(&dated_offer(date, slot))?;
        }
        source.seek(SeekFrom::Start(self.staff_position))?;
        for deal in deals {
            let position = self.staff_position + deal.owner as u64 * STAFF_INFO_SIZE;
            copy_until(source, output, position)?;
            let mut status = [0; 2];
            source.read_exact(&mut status)?;
            if status[0] & 0x51 != 0 || status[1] != 0 {
                return Err(invalid(
                    "O jogador já tem uma negociação no save de origem.",
                ));
            }
            status[0] |= 0x11;
            status[1] = 1;
            output.write_all(&status)?;
        }
        Ok(())
    }
}

fn offer_record(deal: &PlannedTransfer, slot: u32) -> [u8; OFFER_SIZE + 4] {
    let mut row = [0; OFFER_SIZE + 4];
    row[8..12].copy_from_slice(&deal.destination.to_le_bytes());
    row[12..16].copy_from_slice(&deal.owner.to_le_bytes());
    row[17] = 11;
    row[18..26].copy_from_slice(&deal.booked_on.encode());
    row[26] = 2;
    row[27..31].copy_from_slice(&deal.fee.to_le_bytes());
    row[32..36].copy_from_slice(&slot.to_le_bytes());
    row[36..40].copy_from_slice(&slot.to_le_bytes());
    row[40..44].fill(0xff);
    row[44] = 19;
    row[45] = 1;
    row[47] = u8::from(deal.fee == 0);
    row[48] = 3;
    row[57] = 10;
    row[62] = 10;
    row
}

fn dated_offer(date: Date, slot: u32) -> [u8; DATED_OFFER_SIZE] {
    let mut row = [0; DATED_OFFER_SIZE];
    row[..8].copy_from_slice(&date.encode());
    row[8..].copy_from_slice(&slot.to_le_bytes());
    row
}

fn release_record(id: i32, compensation: i32) -> [u8; RECORD_SIZE as usize] {
    let mut row = [0; RECORD_SIZE as usize];
    row[..4].copy_from_slice(&id.to_le_bytes());
    row[5..].copy_from_slice(&compensation.to_le_bytes());
    row
}

pub(crate) fn copy_bytes(input: &mut impl Read, output: &mut File, length: u64) -> Result<()> {
    if io::copy(&mut input.take(length), output)? != length {
        return Err(invalid("O bloco de transferências de origem mudou."));
    }
    Ok(())
}

fn copy_until(input: &mut (impl Read + Seek), output: &mut File, position: u64) -> Result<()> {
    let length = position
        .checked_sub(input.stream_position()?)
        .ok_or_else(|| invalid("Os registros de movimentação estão fora de ordem."))?;
    copy_bytes(input, output, length)
}

struct TransferCursor<'a, R> {
    input: &'a mut R,
    position: u64,
    end: u64,
    error: Option<io::Error>,
}

impl<'a, R: Read + Seek> TransferCursor<'a, R> {
    fn new(input: &'a mut R, block: Block) -> Option<Self> {
        Some(Self {
            input,
            position: block.offset,
            end: block.offset.checked_add(block.size)?,
            error: None,
        })
    }

    fn remaining(&self) -> u64 {
        self.end - self.position
    }

    fn skip(&mut self, count: u64) -> Option<()> {
        self.position = self
            .position
            .checked_add(count)
            .filter(|&p| p <= self.end)?;
        Some(())
    }

    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let start = self.position;
        self.skip(N as u64)?;
        let mut raw = [0; N];
        if let Err(error) = self
            .input
            .seek(SeekFrom::Start(start))
            .and_then(|_| self.input.read_exact(&mut raw))
        {
            self.error = Some(error);
            return None;
        }
        Some(raw)
    }

    fn word32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.bytes()?))
    }

    fn staff_flags(&mut self, staff_count: u64) -> Option<StaffTransferFlags> {
        let length = staff_count.checked_mul(STAFF_INFO_SIZE)?;
        if length > self.remaining() {
            return None;
        }
        // Read the flags a page at a time to avoid seeking for each member of staff.
        let mut flags = StaffTransferFlags::default();
        let mut start = 0;
        const ROWS: usize = 256;
        while staff_count - start >= ROWS as u64 {
            let chunk = self.bytes::<{ ROWS * STAFF_INFO_SIZE as usize }>()?;
            for (index, row) in chunk
                .as_chunks::<{ STAFF_INFO_SIZE as usize }>()
                .0
                .iter()
                .enumerate()
            {
                flags.read_row(i32::try_from(start + index as u64).ok()?, row[0]);
            }
            start += ROWS as u64;
        }
        for id in start..staff_count {
            flags.read_row(
                i32::try_from(id).ok()?,
                self.bytes::<{ STAFF_INFO_SIZE as usize }>()?[0],
            );
        }
        Some(flags)
    }

    fn club_loan_counts(&mut self, clubs: u64) -> Option<Vec<u8>> {
        let start = self.position;
        self.records(clubs, CLUB_INFO_SIZE as u64)?;
        let mut counts = Vec::with_capacity(usize::try_from(clubs).ok()?);
        let read = (|| -> io::Result<()> {
            self.input.seek(SeekFrom::Start(start))?;
            let mut row = [0; CLUB_INFO_SIZE];
            for _ in 0..clubs {
                self.input.read_exact(&mut row)?;
                counts.push(row[0]);
            }
            Ok(())
        })();
        if let Err(error) = read {
            self.error = Some(error);
            return None;
        }
        Some(counts)
    }

    fn work_permits(&mut self, flagged: &HashSet<i32>) -> Option<HashMap<i32, i32>> {
        let count = self.count32()?;
        if count > self.remaining() / WORK_PERMIT_SIZE as u64 {
            return None;
        }
        let mut records = HashMap::new();
        let mut previous = None;
        let mut sorted = true;
        for _ in 0..count {
            let row = self.bytes::<WORK_PERMIT_SIZE>()?;
            let owner = i32_at(&row, 0);
            sorted &= previous.is_none_or(|prior| prior < owner);
            previous = Some(owner);
            if flagged.contains(&owner) {
                records.insert(owner, i32_at(&row, 10));
            }
        }
        // The game uses a binary search on the persisted array.
        if !sorted {
            records.clear();
        }
        Some(records)
    }

    fn count32(&mut self) -> Option<u64> {
        u64::try_from(i32::from_le_bytes(self.bytes()?)).ok()
    }

    fn count16(&mut self) -> Option<u64> {
        u64::try_from(i16::from_le_bytes(self.bytes()?)).ok()
    }

    fn records(&mut self, count: u64, width: u64) -> Option<()> {
        self.skip(count.checked_mul(width)?)
    }

    fn list16(&mut self, width: u64) -> Option<()> {
        let count = self.count16()?;
        self.records(count, width)
    }

    fn list32(&mut self, width: u64) -> Option<()> {
        let count = self.count32()?;
        self.records(count, width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn resolves_sparse_offer_slots_and_recognizes_agreed_staff() {
        let mut bytes = Vec::new();
        bytes.extend(4_u32.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        let mut offer = [0; OFFER_SIZE];
        offer[8..12].copy_from_slice(&1_i32.to_le_bytes());
        offer[12..16].copy_from_slice(&2_i32.to_le_bytes());
        offer[27..31].copy_from_slice(&150_000_i32.to_le_bytes());
        offer[32..36].copy_from_slice(&3_u32.to_le_bytes());
        offer[44] = 19;
        bytes.extend(offer);
        // Empty offer lists and scouting archive with two clubs.
        bytes.extend([0; 4 + 8 + 300 + 10 + 72 + 18 + 8]);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(Date::parse("2001-08-02").unwrap().encode());
        bytes.extend(3_u32.to_le_bytes());
        let staff_info = bytes.len();
        bytes.extend([0; 24 + 2 + 12 + 32 + 2 + 4 + 2]);
        bytes[staff_info + 8] = 0x40;
        bytes[staff_info + 24 + 2 + 12 + CLUB_INFO_SIZE] = 125;

        let layout = TransferLayout { clubs: 2, staff: 3 };
        let block = Block {
            offset: 0,
            size: bytes.len() as u64,
        };
        let transfer = ReleaseQueue::read(&mut Cursor::new(&bytes), block, 0, layout)
            .unwrap()
            .unwrap();
        let future = transfer.future_deal(2).unwrap();
        assert_eq!(future.destination, 1);
        assert_eq!(future.date.iso(), "2001-08-02");
        assert_eq!(future.fee, 150_000);
        assert!(transfer.has_agreed_deal(1));
        assert!(transfer.has_agreed_deal(2));
        assert!(!transfer.has_agreed_deal(0));
        assert_eq!(transfer.loan_count_change(1, 2).unwrap(), (16, 125, 127));
        assert!(transfer.loan_count_change(1, 3).is_err());
        assert!(transfer.loan_count_change(2, 1).is_err());
        assert!(
            ReleaseQueue::read(
                &mut Cursor::new(&bytes),
                Block {
                    size: block.size - 1,
                    ..block
                },
                0,
                layout
            )
            .unwrap()
            .is_none()
        );
    }
}
