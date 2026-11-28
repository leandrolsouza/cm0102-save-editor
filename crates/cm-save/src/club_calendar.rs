use crate::{Block, Index, Result, i32_at, latin1, u32_at};
use std::io::{Read, Seek, SeekFrom};

const CLUB_COMP_SIZE: u64 = 107;
const CLUB_COMP_NATION_OFFSET: usize = 93;
const LEAGUE_NAME_SIZE: usize = 80;
const LEAGUE_YEAR_OFFSET: usize = 49;
const LEAGUE_ID_OFFSET: usize = 55;

pub(crate) fn english_premier_division(
    input: &mut (impl Read + Seek),
    index: &Index,
) -> Result<Option<i32>> {
    let Ok(block) = index.block("club_comp.dat") else {
        return Ok(None);
    };
    if !block.size.is_multiple_of(CLUB_COMP_SIZE) {
        return Ok(None);
    }
    let mut found = None;
    for ordinal in 0..block.size / CLUB_COMP_SIZE {
        let Some(row) =
            read_field::<{ CLUB_COMP_SIZE as usize }>(input, block, ordinal * CLUB_COMP_SIZE)?
        else {
            return Ok(None);
        };
        let id = i32_at(&row, 0);
        if u64::try_from(id) == Ok(ordinal) && latin1(&row[4..55]) == "English Premier Division" {
            if found.is_some() {
                return Ok(None);
            }
            found = Some(id);
        }
    }
    Ok(found)
}

fn ordinal(month: u8, day: u8) -> u16 {
    const STARTS: [u16; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    STARTS[usize::from(month - 1)] + u16::from(day - 1)
}

pub(crate) fn archive_cutoff(nation: &[u8; 290]) -> Option<u16> {
    let (month, day) = if nation[284] == 0 {
        // Inactive leagues follow the continental calendar in 3.9.68.
        match crate::i32_at(nation, 113) {
            0 | 2 => (6, 21),
            1 | 3 => (2, 21),
            4 => (7, 21),
            5 => (12, 21),
            _ => return None,
        }
    } else {
        match &nation[83..86] {
            b"AUS" => (8, 1),
            b"BRA" | b"FIN" | b"NOR" | b"RUS" | b"SUE" | b"SWE" | b"EUA" | b"USA" => (1, 1),
            b"JAP" | b"JPN" => (1, 25),
            b"SCR" | b"KOR" => (1, 20),
            b"BEL" | b"CRO" | b"DEN" | b"DIN" | b"ENG" | b"ING" | b"FRA" | b"GER" | b"ALE"
            | b"GRE" | b"HOL" | b"NED" | b"IRL" | b"ITA" | b"NIR" | b"POL" | b"POR" | b"SCO"
            | b"ESC" | b"ESP" | b"TUR" | b"WAL" | b"PGA" => (6, 20),
            b"IRN" if crate::i32_at(nation, 113) == 2 => (6, 20),
            _ => return None,
        }
    };
    Some(ordinal(month, day))
}

pub(crate) fn argentine_archive_year(
    input: &mut (impl Read + Seek),
    index: &Index,
    nation: i32,
    current_year: u16,
) -> Result<Option<u16>> {
    let Ok(competitions) = index.block("club_comp.dat") else {
        return Ok(None);
    };
    if !competitions.size.is_multiple_of(CLUB_COMP_SIZE) {
        return Ok(None);
    }
    let mut season = None;
    for (id, suffix) in [(63, "_63.tmp"), (64, "_64.tmp")] {
        let Some(record) = read_field::<{ CLUB_COMP_SIZE as usize }>(
            input,
            competitions,
            id as u64 * CLUB_COMP_SIZE,
        )?
        else {
            return Ok(None);
        };
        if i32_at(&record, 0) != id || i32_at(&record, CLUB_COMP_NATION_OFFSET) != nation {
            return Ok(None);
        }
        let mut matches = index.blocks().filter(|(name, _)| name.ends_with(suffix));
        let Some((name, &block)) = matches.next() else {
            return Ok(None);
        };
        if matches.next().is_some() {
            return Ok(None);
        }
        let Some(year) = league_year(input, block, name, id)? else {
            return Ok(None);
        };
        if !(current_year.saturating_sub(1)..=current_year).contains(&year)
            || season.is_some_and(|previous| previous != year)
        {
            return Ok(None);
        }
        season = Some(year);
    }
    Ok(season)
}

fn league_year(
    input: &mut (impl Read + Seek),
    block: Block,
    name: &str,
    id: i32,
) -> Result<Option<u16>> {
    let Some(header) = read_field::<{ LEAGUE_NAME_SIZE + 4 }>(input, block, 0)? else {
        return Ok(None);
    };
    if latin1(&header[..LEAGUE_NAME_SIZE]) != name || u32_at(&header, LEAGUE_NAME_SIZE) != 1 {
        return Ok(None);
    }
    let mut offset = header.len() as u64;
    // The competition statistics precede the league state. Each table has a capacity
    // and a live row count. The final table writes all allocated rows.
    for (row_size, fixed_bytes, stored_count_offset) in [(118, 0, 4), (45, 1440, 4), (28, 0, 0)] {
        let Some(counts) = read_field::<8>(input, block, offset)? else {
            return Ok(None);
        };
        let capacity = u32_at(&counts, 0);
        let count = u32_at(&counts, 4);
        if count > capacity {
            return Ok(None);
        }
        let stored_count = u64::from(u32_at(&counts, stored_count_offset));
        let Some(next) = offset.checked_add(8 + stored_count * row_size + fixed_bytes) else {
            return Ok(None);
        };
        offset = next;
    }
    let Some(state) = read_field::<{ LEAGUE_ID_OFFSET + 4 }>(input, block, offset)? else {
        return Ok(None);
    };
    let year = u16::from_le_bytes(
        state[LEAGUE_YEAR_OFFSET..LEAGUE_YEAR_OFFSET + 2]
            .try_into()
            .unwrap(),
    );
    Ok((i32_at(&state, LEAGUE_ID_OFFSET) == id).then_some(year))
}

fn read_field<const SIZE: usize>(
    input: &mut (impl Read + Seek),
    block: Block,
    offset: u64,
) -> Result<Option<[u8; SIZE]>> {
    if offset
        .checked_add(SIZE as u64)
        .is_none_or(|end| end > block.size)
    {
        return Ok(None);
    }
    let Some(position) = block.offset.checked_add(offset) else {
        return Ok(None);
    };
    let mut bytes = [0; SIZE];
    input.seek(SeekFrom::Start(position))?;
    input.read_exact(&mut bytes)?;
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::Date;

    #[test]
    fn derives_the_year_from_the_origin_calendar() {
        let mut nation = [0; 290];
        nation[113] = 2;
        for (code, selected, date, expected) in [
            (b"ING", 2, "2002-06-19", Some(2001)),
            (b"ING", 2, "2002-06-20", Some(2002)),
            (b"ING", 0, "2002-06-20", Some(2001)),
            (b"AUS", 2, "2002-07-31", Some(2001)),
            (b"AUS", 2, "2002-08-01", Some(2002)),
            (b"BRA", 2, "2002-01-01", Some(2002)),
            (b"IRN", 2, "2002-01-01", Some(2001)),
            (b"XYZ", 2, "2002-01-01", None),
        ] {
            nation[83..86].copy_from_slice(code);
            nation[284] = selected;
            let date = Date::parse(date).unwrap();
            assert_eq!(
                archive_cutoff(&nation).map(|cutoff| date.season_year(cutoff)),
                expected
            );
        }
        nation[113] = 1;
        nation[83..86].copy_from_slice(b"IRN");
        assert_eq!(archive_cutoff(&nation), None);
    }

    #[test]
    fn reads_the_saved_league_year_and_rejects_unbounded_tables() {
        use std::io::Cursor;

        let name = "Argentine Second Division_64.tmp";
        let players = 92 + 118;
        let records = players + 8 + 2 * 45 + 1440;
        let state = records + 8 + 2 * 28;
        let mut bytes = vec![0; state + LEAGUE_ID_OFFSET + 4];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        for (offset, value) in [
            (80, 1_u32),
            (84, 1),
            (88, 1),
            (players, 3),
            (players + 4, 2),
            (records, 2),
            (records + 4, 1),
            (state + LEAGUE_ID_OFFSET, 64),
        ] {
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes[state + LEAGUE_YEAR_OFFSET..state + LEAGUE_YEAR_OFFSET + 2]
            .copy_from_slice(&2001_u16.to_le_bytes());
        let block = Block {
            offset: 0,
            size: bytes.len() as u64,
        };
        assert_eq!(
            league_year(&mut Cursor::new(&bytes), block, name, 64).unwrap(),
            Some(2001)
        );
        assert_eq!(
            league_year(&mut Cursor::new(&bytes), block, name, 63).unwrap(),
            None
        );
        let truncated = Block {
            size: block.size - 1,
            ..block
        };
        assert_eq!(
            league_year(&mut Cursor::new(&bytes), truncated, name, 64).unwrap(),
            None
        );
        bytes[84..92].fill(0xff);
        assert_eq!(
            league_year(&mut Cursor::new(&bytes), block, name, 64).unwrap(),
            None
        );
    }
}
