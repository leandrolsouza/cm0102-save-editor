use crate::{Block, Index, Result, date::Date, i32_at};
use std::{
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
};

pub(crate) const RECORD_SIZE: usize = 907;
pub(crate) const FIXTURE_OPPONENT: usize = 21;
const CLUB_LINK_SIZE: u64 = 106;
const TAIL_ROW_SIZE: u64 = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordPeriod {
    Overall = 0,
    Season = 1,
}

#[derive(Default)]
pub(crate) struct ClubRecords {
    offsets: Vec<[Option<u64>; 2]>,
    links: u64,
}

pub(crate) struct SeasonAttendance {
    pub total_offset: u64,
    pub games: i32,
    pub total: i32,
}

impl SeasonAttendance {
    pub fn max_average(&self) -> i32 {
        (i32::MAX - self.total % self.games) / self.games
    }

    pub fn total_for(&self, average: i32) -> Option<i32> {
        average
            .checked_mul(self.games)?
            .checked_add(self.total % self.games)
    }
}

fn read_at<const N: usize>(input: &mut BufReader<File>, pos: u64) -> Result<[u8; N]> {
    let mut bytes = [0; N];
    input.seek(SeekFrom::Start(pos))?;
    input.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn bounded_end(start: u64, count: u64, width: u64, end: u64) -> Option<u64> {
    start
        .checked_add(count.checked_mul(width)?)
        .filter(|&pos| pos <= end)
}

fn table(
    input: &mut BufReader<File>,
    start: u64,
    end: u64,
    width: u64,
) -> Result<Option<(u64, usize, u64)>> {
    let Some(rows) = bounded_end(start, 1, 8, end) else {
        return Ok(None);
    };
    let header = read_at::<8>(input, start)?;
    let capacity = i32_at(&header, 0);
    let count = i32_at(&header, 4);
    if count < 0 || count > capacity {
        return Ok(None);
    }
    Ok(bounded_end(rows, count as u64, width, end).map(|next| (rows, count as usize, next)))
}

impl ClubRecords {
    pub fn read(input: &mut BufReader<File>, index: &Index, club_count: u64) -> Result<Self> {
        let Ok(block) = index.block("club records.dat") else {
            return Ok(Self::default());
        };
        Ok(Self::parse(input, block, club_count)?.unwrap_or_default())
    }

    fn parse(input: &mut BufReader<File>, block: Block, club_count: u64) -> Result<Option<Self>> {
        let Some(end) = block.offset.checked_add(block.size) else {
            return Ok(None);
        };
        let Some((overall, overall_count, next)) =
            table(input, block.offset, end, RECORD_SIZE as u64)?
        else {
            return Ok(None);
        };
        let Some((season, season_count, link_count_pos)) =
            table(input, next, end, RECORD_SIZE as u64)?
        else {
            return Ok(None);
        };
        let Some(links) = bounded_end(link_count_pos, 1, 4, end) else {
            return Ok(None);
        };
        let count = i32_at(&read_at::<4>(input, link_count_pos)?, 0);
        if u64::try_from(count) != Ok(club_count)
            || overall_count as u64 > club_count
            || season_count as u64 > club_count
        {
            return Ok(None);
        }
        let Some(tail) = bounded_end(links, club_count, CLUB_LINK_SIZE, end) else {
            return Ok(None);
        };
        if !table(input, tail, end, TAIL_ROW_SIZE)?.is_some_and(|(_, _, next)| next == end) {
            return Ok(None);
        }

        let mut offsets = Vec::with_capacity(count as usize);
        let mut used = [vec![false; overall_count], vec![false; season_count]];
        let starts = [overall, season];
        input.seek(SeekFrom::Start(links))?;
        for _ in 0..count {
            let mut link = [0; CLUB_LINK_SIZE as usize];
            input.read_exact(&mut link)?;
            let mut rows = [None; 2];
            for slot in 0..2 {
                let row = i32_at(&link, slot * 4);
                if row == -1 {
                    continue;
                }
                let Some(row) = usize::try_from(row).ok() else {
                    return Ok(None);
                };
                let Some(seen) = used[slot].get_mut(row) else {
                    return Ok(None);
                };
                if std::mem::replace(seen, true) {
                    return Ok(None);
                }
                rows[slot] = bounded_end(starts[slot], row as u64, RECORD_SIZE as u64, end);
            }
            offsets.push(rows);
        }
        Ok(Some(Self { offsets, links }))
    }

    pub fn offset(&self, club: i32, period: RecordPeriod) -> Option<u64> {
        self.offsets.get(usize::try_from(club).ok()?)?[period as usize]
    }

    pub fn season_attendance(
        &self,
        input: &mut BufReader<File>,
        club: i32,
        average: i32,
    ) -> Result<Option<SeasonAttendance>> {
        let Some(link) = self.offset(club, RecordPeriod::Season).and_then(|_| {
            self.links
                .checked_add(u64::try_from(club).ok()?.checked_mul(CLUB_LINK_SIZE)?)
        }) else {
            return Ok(None);
        };
        let bytes = read_at::<7>(input, link + 17)?;
        let games = i32::from(bytes[0] as i8);
        let total = i32_at(&bytes, 3);
        Ok(
            (games > 0 && total >= 0 && total / games == average).then_some(SeasonAttendance {
                total_offset: link + 20,
                games,
                total,
            }),
        )
    }

    pub fn record_match(
        &self,
        row: &[u8; RECORD_SIZE],
        club: i32,
        fixture: usize,
    ) -> Option<(Date, i32)> {
        let opponent = i32_at(row, fixture + FIXTURE_OPPONENT);
        let date = Date::decode(row[fixture..fixture + 8].try_into().unwrap())?;
        (i32_at(row, fixture + 17) == club
            && opponent != club
            && usize::try_from(opponent).is_ok_and(|index| index < self.offsets.len()))
        .then_some((date, opponent))
    }
}
