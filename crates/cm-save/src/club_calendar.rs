use crate::{Block, Index, Result, date::Date, i32_at, latin1, session::Patch, u32_at};
use std::{
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
    io::{Read, Seek, SeekFrom},
};

const CLUB_COMP_SIZE: u64 = 107;
const CLUB_COMP_NATION_OFFSET: usize = 93;
const LEAGUE_NAME_SIZE: usize = 80;
const LEAGUE_YEAR_OFFSET: usize = 49;
const LEAGUE_ID_OFFSET: usize = 55;
const LEAGUE_ROUNDS_OFFSET: usize = 59;
const LEAGUE_CLUB_COUNT_OFFSET: usize = 47;
const CLUB_STATS_OFFSET: u64 = 92;
const CLUB_STATS_SIZE: u64 = 118;
const LEAGUE_CLUB_STATE_SIZE: u64 = 59;
const FIXTURE_SIZE: u64 = 79;
const POSTPONED_FIXTURE: [u8; 4] = [254, 255, 255, 255];
const CHILEAN_LEAGUE_CUP: i32 = 417;
const BRAZILIAN_SECOND_TIER: &str = "Campeonato Brasileiro Série B_79.tmp";
const BRAZILIAN_THIRD_TIER: &str = "Campeonato Brasileiro Série C_80.tmp";
const BRAZILIAN_THIRD_TIER_REGULAR: u16 = 1074;

pub(super) fn is_brazilian_third_tier(id: i32, name: &str) -> bool {
    id == 80 && name == BRAZILIAN_THIRD_TIER
}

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
    let Some(offset) = league_state_offset(input, block, name)? else {
        return Ok(None);
    };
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

pub(super) struct GroupedLeagueCalendar {
    pub(super) year: u16,
    pub(super) clubs_per_group: usize,
    pub(super) groups_per_phase: usize,
    pub(super) phases: Vec<(usize, usize)>,
    pub(super) regular_phase: Option<(usize, usize)>,
    pub(super) campaign: Option<ClubCampaign>,
    tables: Vec<(u64, BTreeSet<i32>)>,
    opening: Option<Date>,
    complete: bool,
}

#[derive(Default, Clone)]
struct LeagueGroup {
    clubs: BTreeSet<i32>,
    pairs: BTreeSet<(i32, i32)>,
    played: usize,
    home: ClubStanding,
    away: ClubStanding,
}

pub(super) fn grouped_league_calendar(
    input: &mut (impl Read + Seek),
    calendars: &[(u16, Block)],
    league: (&str, Block),
    id: i32,
    club: i32,
    members: &BTreeSet<i32>,
) -> Result<Option<GroupedLeagueCalendar>> {
    let (group_size, rounds, tags): (_, _, &[_]) = match (id, league.0) {
        (63, "Primera División Argentina_63.tmp") => (
            15,
            RoundRobin::Single,
            &[
                (1085, 255, 1071),
                (1086, 1, 11250),
                (1093, 0, 6165),
                (1094, 2, 16335),
            ],
        ),
        (64, "Primera Nacional Argentina_64.tmp") => (
            18,
            RoundRobin::Double,
            &[(1055, 255, 2306), (1056, 0, 10558)],
        ),
        (106, "Liga 3_106.tmp") => (
            10,
            RoundRobin::Double,
            &[(1055, 255, 1266), (1056, 0, 4550)],
        ),
        (366, "Liga AUF Uruguaia_366.tmp") => (
            16,
            RoundRobin::Single,
            &[(1076, 255, 1071), (1077, 0, 6674)],
        ),
        (367, "Segunda División Uruguaia_367.tmp") => {
            (7, RoundRobin::Single, &[(1085, 255, 551), (1086, 0, 2133)])
        }
        _ => return Ok(None),
    };
    let groups_per_phase = if id == 366 { 1 } else { 2 };
    if members.len() != groups_per_phase * group_size || !members.contains(&club) {
        return Ok(None);
    }
    let Some(year) =
        league_year(input, league.1, league.0, id)?.filter(|year| (1..=9999).contains(year))
    else {
        return Ok(None);
    };
    let total = rounds.total_games(group_size).unwrap();
    let regular_total = (id == 367).then(|| RoundRobin::Double.total_games(members.len()).unwrap());
    let mut regular = LeagueGroup::default();
    let mut groups = vec![LeagueGroup::default(); tags.len()];
    let mut opening = None;
    let mut complete = true;
    for &(calendar_year, block) in calendars {
        let Some(header) = read_field::<4>(input, block, 0)? else {
            return Ok(None);
        };
        let count = u64::from(u32_at(&header, 0));
        if block.size != 4 + FIXTURE_SIZE * count {
            return Ok(None);
        }
        for _ in 0..count {
            let mut row = [0; FIXTURE_SIZE as usize];
            input.read_exact(&mut row)?;
            if i32_at(&row, 0) != id || u16::from_le_bytes([row[44], row[45]]) != year {
                continue;
            }
            if row[67..71] == POSTPONED_FIXTURE {
                complete = false;
                continue;
            }
            let key = (u16::from_le_bytes([row[50], row[51]]), row[66]);
            let index = tags
                .iter()
                .position(|&(code, marker, _)| (code, marker) == key);
            let (group, fixture_rounds, fixture_total) = if let Some(index) = index {
                (&mut groups[index], rounds, total)
            } else if let Some(regular_total) = regular_total
                && key == (0, 2)
            {
                (&mut regular, RoundRobin::Double, regular_total)
            } else {
                complete = false;
                continue;
            };
            let home = i32_at(&row, 12);
            let away = i32_at(&row, 16);
            let fixture_year = i16::from_le_bytes([row[40], row[41]]);
            let fixture_day = i16::from_le_bytes([row[42], row[43]]);
            let Some(date) = Date::from_ordinal(fixture_year, fixture_day) else {
                return Ok(None);
            };
            if home == away
                || !members.contains(&home)
                || !members.contains(&away)
                || u16::try_from(fixture_year) != Ok(calendar_year)
                || group.pairs.len() >= fixture_total
                || !group.pairs.insert(fixture_rounds.pair(home, away))
            {
                return Ok(None);
            }
            group.clubs.extend([home, away]);
            opening = Some(opening.map_or(date, |previous: Date| previous.min(date)));
            if row[67..71] != [255; 4] {
                group.played += 1;
                if home == club {
                    group.home.add_result(row[67], row[68]);
                } else if away == club {
                    group.away.add_result(row[68], row[67]);
                }
            }
        }
    }
    if let Some(regular_total) = regular_total
        && (&regular.clubs != members || regular.pairs.len() != regular_total)
    {
        return Ok(None);
    }
    let mut phases = Vec::new();
    let mut active = None;
    for (phase, groups) in groups.chunks_exact(groups_per_phase).enumerate() {
        let mut phase_members = BTreeSet::new();
        let mut selected = None;
        for (slot, group) in groups.iter().enumerate() {
            if group.clubs.len() != group_size
                || group.pairs.len() != total
                || group.clubs.iter().any(|&club| !phase_members.insert(club))
            {
                return Ok(None);
            }
            if group.clubs.contains(&club) {
                selected = Some((group, tags[groups_per_phase * phase + slot].2));
            }
        }
        let Some((group, standing_offset)) = selected else {
            return Ok(None);
        };
        phases.push((group.played, total));
        if group.played > 0 {
            active = Some((group, standing_offset));
        }
    }
    let mut campaign = None;
    let mut game_limit = rounds.games_per_club(group_size as u64);
    if regular.played > 0 {
        let Some((first_phase, _)) =
            active.filter(|_| groups.iter().all(|group| group.played == total))
        else {
            return Ok(None);
        };
        regular.home.add_results(first_phase.home);
        regular.away.add_results(first_phase.away);
        game_limit += RoundRobin::Double.games_per_club(members.len() as u64);
        active = Some((&regular, 5149));
    }
    if let Some((group, standing_offset)) = active
        && let Some(state) = league_state_offset(input, league.1, league.0)?
        && let Some(offset) = state.checked_add(standing_offset)
    {
        let table = LeagueTable {
            block: league.1,
            offset,
            count: group.clubs.len() as u64,
            year,
            rounds,
        };
        campaign = group_standing(input, table, group, club, game_limit)?;
    }
    if groups.iter().any(|group| group.played != 0) {
        opening = None;
    }
    Ok(Some(GroupedLeagueCalendar {
        year,
        clubs_per_group: group_size,
        groups_per_phase,
        phases,
        regular_phase: regular_total.map(|total| (regular.played, total)),
        campaign,
        tables: tags
            .iter()
            .zip(groups)
            .map(|(tag, group)| (tag.2, group.clubs))
            .collect(),
        opening,
        complete,
    }))
}

fn group_standing(
    input: &mut (impl Read + Seek),
    table: LeagueTable,
    group: &LeagueGroup,
    club: i32,
    game_limit: u64,
) -> Result<Option<ClubCampaign>> {
    let mut members = BTreeSet::new();
    for row in 0..table.count {
        let Some(entry) = read_field::<5>(
            input,
            table.block,
            table.offset + row * LEAGUE_CLUB_STATE_SIZE,
        )?
        else {
            return Ok(None);
        };
        if u64::from(entry[4]) != row || !members.insert(i32_at(&entry, 0)) {
            return Ok(None);
        }
    }
    if members != group.clubs {
        return Ok(None);
    }
    Ok(table
        .club_standing_with_limit(input, club, game_limit)?
        .filter(|standing| {
            ClubStanding {
                points: 0,
                ..standing.home
            } == group.home
                && ClubStanding {
                    points: 0,
                    ..standing.away
                } == group.away
        }))
}

pub(super) fn closed_state_championships(
    input: &mut (impl Read + Seek),
    competitions: [(i32, &str, Block, i32); 2],
    calendars: &[(u16, Block)],
    today: Date,
) -> Result<Option<[BTreeSet<i32>; 2]>> {
    let year = today.year() as u16;
    let mut members = [BTreeSet::new(), BTreeSet::new()];
    for ((id, name, block, champion), clubs) in competitions.into_iter().zip(&mut members) {
        if league_year(input, block, name, id)? != Some(year)
            || read_field::<4>(input, block, CLUB_STATS_OFFSET - 4)? != Some(12_u32.to_le_bytes())
        {
            return Ok(None);
        }
        for row in 0..12 {
            let Some(bytes) =
                read_field::<4>(input, block, CLUB_STATS_OFFSET + row * CLUB_STATS_SIZE)?
            else {
                return Ok(None);
            };
            let club = i32_at(&bytes, 0);
            if club < 0 || !clubs.insert(club) {
                return Ok(None);
            }
        }
        if !clubs.contains(&champion) {
            return Ok(None);
        }
    }
    let mut seen = [BTreeSet::new(), BTreeSet::new()];
    let mut already_scheduled = BTreeSet::new();
    for &(calendar_year, block) in calendars.iter().filter(|(y, _)| *y >= year) {
        let Some(header) = read_field::<4>(input, block, 0)? else {
            return Ok(None);
        };
        let count = u64::from(u32_at(&header, 0));
        if block.size != 4 + FIXTURE_SIZE * count {
            return Ok(None);
        }
        for _ in 0..count {
            let mut row = [0; FIXTURE_SIZE as usize];
            input.read_exact(&mut row)?;
            let [home, away] = [i32_at(&row, 12), i32_at(&row, 16)];
            let fixture_year = u16::from_le_bytes([row[40], row[41]]);
            if calendar_year > year || fixture_year > year {
                already_scheduled.extend([home, away]);
            }
            let league = i32_at(&row, 0);
            let Some(side) = competitions.iter().position(|(id, ..)| *id == league) else {
                continue;
            };
            let season = u16::from_le_bytes([row[44], row[45]]);
            if season < year {
                continue;
            }
            let day = i16::from_le_bytes([row[42], row[43]]);
            if season != year
                || fixture_year != year
                || Date::from_ordinal(today.year(), day).is_none_or(|date| date > today)
                || row[67..71] == [255; 4]
                || home == away
            {
                return Ok(None);
            }
            seen[side].extend([home, away]);
        }
    }
    if seen != members {
        return Ok(None);
    }
    for clubs in &mut members {
        clubs.retain(|id| !already_scheduled.contains(id));
    }
    Ok(Some(members))
}

pub(crate) fn ranking_header(
    input: &mut (impl Read + Seek),
    block: Block,
    name: &str,
    id: i32,
    count: usize,
) -> Result<Option<(u64, Vec<u8>)>> {
    let Some(state) = league_state_offset(input, block, name)? else {
        return Ok(None);
    };
    let Some(header) = read_field::<68>(input, block, state)? else {
        return Ok(None);
    };
    let word = |i: usize| u16::from_le_bytes([header[i], header[i + 1]]);
    // Only the active double round-robin table already verified by competition_standings.
    if count < 2
        || usize::from(word(47)) != count
        || word(45) != 2
        || usize::from(word(59)) != 2 * (count - 1)
        || header[51..53] != [2, 1]
        || i32_at(&header, 55) != id
        || header[61..64] != [3, 1, 2]
    {
        return Ok(None);
    }
    let mut keys = [header[64], header[65], header[66]];
    keys.sort_unstable();
    // Never skip an unrecognised criterion or move it behind a known one.
    let len = match (keys, header[66], header[67]) {
        ([1, 2, 3], _, 0 | 4 | 5) => 3,
        ([1, 2, 4], 4, 0 | 5) => 2,
        _ => return Ok(None),
    };
    let Some(offset) = block
        .offset
        .checked_add(state)
        .and_then(|v| v.checked_add(64))
    else {
        return Ok(None);
    };
    Ok(Some((offset, header[64..64 + len].to_vec())))
}

pub(crate) fn movement_header(
    input: &mut (impl Read + Seek),
    block: Block,
    name: &str,
    id: i32,
    count: u8,
    year: u16,
    format: DivisionSwapFormat,
) -> Result<Option<(u64, [u8; 4])>> {
    let Some(state) = league_state_offset(input, block, name)? else {
        return Ok(None);
    };
    let Some(header) = read_field::<73>(input, block, state)? else {
        return Ok(None);
    };
    let mut ranking = [header[64], header[65], header[66]];
    ranking.sort_unstable();
    let signature = match format {
        DivisionSwapFormat::English => [1, 2, 3],
        DivisionSwapFormat::EnglishRestructures if header[66] == 4 => [1, 2, 4],
        _ => return Ok(None),
    };
    let word = |i: usize| u16::from_le_bytes([header[i], header[i + 1]]);
    if count < 2
        || word(45) != 2
        || word(47) != u16::from(count)
        || word(49) != year
        || header[51..53] != [2, 1]
        || i32_at(&header, 55) != id
        || word(59) != 2 * (u16::from(count) - 1)
        || ranking != signature
        || header[67] != 0
        || header[70] != 0
        || header[72] != 3
    {
        return Ok(None);
    }
    let Some(offset) = block
        .offset
        .checked_add(state)
        .and_then(|v| v.checked_add(68))
    else {
        return Ok(None);
    };
    Ok(Some((
        offset,
        [header[68], header[69], header[70], header[71]],
    )))
}

fn league_state_offset(
    input: &mut (impl Read + Seek),
    block: Block,
    name: &str,
) -> Result<Option<u64>> {
    let Some(header) = read_field::<{ LEAGUE_NAME_SIZE + 4 }>(input, block, 0)? else {
        return Ok(None);
    };
    if latin1(&header[..LEAGUE_NAME_SIZE]) != name || u32_at(&header, LEAGUE_NAME_SIZE) != 1 {
        return Ok(None);
    }
    let mut offset = header.len() as u64;
    // The competition statistics precede the league state. Each table has a capacity
    // and a live row count. The final table writes all allocated rows.
    for (row_size, fixed_bytes, stored_count_offset) in
        [(CLUB_STATS_SIZE, 0, 4), (45, 1440, 4), (28, 0, 0)]
    {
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
    Ok(Some(offset))
}

fn interest_competition_block<'a>(
    index: &'a Index,
    competition: i32,
    competition_name: &[u8],
) -> Option<(&'a str, Block)> {
    let suffix = format!("_{competition}.tmp");
    let mut matches = index.blocks().filter(|(name, _)| name.ends_with(&suffix));
    let first = matches.next()?;
    if let Some(second) = matches.next() {
        // A career reopened in another language can contain both table names.
        let current = format!("{}{suffix}", crate::latin1(competition_name));
        return [first, second]
            .into_iter()
            .chain(matches)
            .find(|(name, _)| *name == current)
            .map(|(name, &block)| (name, block));
    }
    Some((first.0, *first.1))
}

pub(crate) fn read_competition_form(
    input: &mut (impl Read + Seek),
    index: &Index,
    competition: i32,
    competition_name: &[u8],
    club: i32,
) -> Result<Option<Option<(u8, u8)>>> {
    let Some((_, block)) = interest_competition_block(index, competition, competition_name) else {
        return Ok(None);
    };
    let Some(count) = read_field::<4>(input, block, CLUB_STATS_OFFSET - 4)? else {
        return Ok(None);
    };
    let count = u64::from(u32::from_le_bytes(count));
    if count > (block.size - CLUB_STATS_OFFSET) / CLUB_STATS_SIZE {
        return Ok(None);
    }
    let mut standings = None;
    for row in 0..count {
        let Some(stats) = read_field::<{ CLUB_STATS_SIZE as usize }>(
            input,
            block,
            CLUB_STATS_OFFSET + row * CLUB_STATS_SIZE,
        )?
        else {
            return Ok(None);
        };
        if i32_at(&stats, 0) == club && standings.replace((stats[4], stats[114])).is_some() {
            return Ok(None);
        }
    }
    Ok(Some(standings))
}

pub(crate) struct LeagueInterestState {
    pub(crate) rows: [[u8; CLUB_STATS_SIZE as usize]; 2],
    pub(crate) club_count: i16,
    pub(crate) direct_promotion: i8,
    pub(crate) playoff_promotion: i8,
    pub(crate) automatic_promotion: bool,
    pub(crate) ordinary_league: bool,
    pub(crate) name: String,
}

pub(crate) fn read_league_interest(
    input: &mut (impl Read + Seek),
    index: &Index,
    division: i32,
    division_name: &[u8],
    clubs: [i32; 2],
) -> Result<Option<LeagueInterestState>> {
    let Some((name, block)) = interest_competition_block(index, division, division_name) else {
        return Ok(None);
    };
    let Some(state) = league_state_offset(input, block, name)? else {
        return Ok(None);
    };
    let Some(header) = read_field::<90>(input, block, state)? else {
        return Ok(None);
    };
    let word = |offset| i16::from_le_bytes([header[offset], header[offset + 1]]);
    let club_count = word(LEAGUE_CLUB_COUNT_OFFSET);
    let match_rounds = word(LEAGUE_ROUNDS_OFFSET);
    let (Ok(count @ 2..), Ok(rounds)) = (u64::try_from(club_count), u64::try_from(match_rounds))
    else {
        return Ok(None);
    };
    if i32_at(&header, LEAGUE_ID_OFFSET) != division
        || read_field::<4>(input, block, CLUB_STATS_OFFSET - 4)?
            .is_none_or(|bytes| u64::from(u32_at(&bytes, 0)) != count)
    {
        return Ok(None);
    }
    let mut offset = state + 90 + rounds * 65;
    let Some(extra_fixtures) = read_field::<6>(input, block, offset)? else {
        return Ok(None);
    };
    let extra_count = i16::from_le_bytes([extra_fixtures[4], extra_fixtures[5]]);
    offset += 6;
    if i32_at(&extra_fixtures, 0) != 0 {
        let Ok(extra_count) = u64::try_from(extra_count) else {
            return Ok(None);
        };
        offset += extra_count * 19;
    }
    offset += count * LEAGUE_CLUB_STATE_SIZE;
    let Some(opponents) = read_field::<4>(input, block, offset)? else {
        return Ok(None);
    };
    offset += 4;
    match i32::from_le_bytes(opponents) {
        0 => {}
        1 => offset += count * (count - 1) * 14,
        _ => return Ok(None),
    }
    let Some(form) = read_field::<4>(input, block, offset)? else {
        return Ok(None);
    };
    offset += 4;
    match i32::from_le_bytes(form) {
        0 => {}
        1 => {
            let form_width = match word(21) {
                -1 => {
                    let Ok(rounds) = u64::try_from(word(45)) else {
                        return Ok(None);
                    };
                    (count - 1) * rounds
                }
                width => {
                    let Ok(width) = u64::try_from(width) else {
                        return Ok(None);
                    };
                    width
                }
            };
            offset += count * form_width;
        }
        _ => return Ok(None),
    }
    let Some(group) = read_field::<4>(input, block, offset + 4)? else {
        return Ok(None);
    };
    let ordinary_league = i32::from_le_bytes(group) == -1 && header[51] == 2;
    let mut rows = [None; 2];
    for row in 0..count {
        let Some(stats) = read_field::<{ CLUB_STATS_SIZE as usize }>(
            input,
            block,
            CLUB_STATS_OFFSET + row * CLUB_STATS_SIZE,
        )?
        else {
            return Ok(None);
        };
        let club = i32_at(&stats, 0);
        if let Some(index) = clubs.iter().position(|&candidate| candidate == club)
            && rows[index].replace(stats).is_some()
        {
            return Ok(None);
        }
    }
    let [Some(first), Some(second)] = rows else {
        return Ok(None);
    };
    let direct_promotion = header[68] as i8;
    Ok(Some(LeagueInterestState {
        rows: [first, second],
        club_count,
        direct_promotion,
        playoff_promotion: header[69] as i8,
        automatic_promotion: direct_promotion != 0 && header[72] & 2 != 0,
        ordinary_league,
        name: name
            .rsplit_once('_')
            .map_or(name, |(prefix, _)| prefix)
            .to_owned(),
    }))
}

pub(crate) struct LeagueTable {
    block: Block,
    offset: u64,
    count: u64,
    pub(crate) year: u16,
    rounds: RoundRobin,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoundRobin {
    Single,
    Double,
    BrazilianSecondTier,
}

impl RoundRobin {
    fn games_per_club(self, clubs: u64) -> u64 {
        (clubs - 1) * if self == Self::Single { 1 } else { 2 }
    }

    fn total_games(self, clubs: usize) -> Option<usize> {
        let total = clubs.checked_sub(1)?.checked_mul(clubs)?;
        Some(if self == Self::Single {
            total / 2
        } else {
            total
        })
    }

    fn pair(self, home: i32, away: i32) -> (i32, i32) {
        if self == Self::Single && home > away {
            (away, home)
        } else {
            (home, away)
        }
    }

    fn regular_fixture(self, row: &[u8; FIXTURE_SIZE as usize]) -> bool {
        match self {
            Self::Double => true,
            Self::BrazilianSecondTier => row[50..52] == [0, 0] && row[66] == 255,
            Self::Single => {
                u16::from_le_bytes([row[50], row[51]]) == BRAZILIAN_THIRD_TIER_REGULAR
                    && row[52] < 19
                    && row[66] == 255
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ClubStanding {
    pub(crate) played: u8,
    pub(crate) won: u8,
    pub(crate) drawn: u8,
    pub(crate) lost: u8,
    pub(crate) goals_for: u16,
    pub(crate) goals_against: u16,
    pub(crate) points: i16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ClubCampaign {
    pub(crate) total: ClubStanding,
    pub(crate) home: ClubStanding,
    pub(crate) away: ClubStanding,
    pub(crate) position: Option<u16>,
}

impl ClubStanding {
    fn add_results(&mut self, other: Self) {
        self.played += other.played;
        self.won += other.won;
        self.drawn += other.drawn;
        self.lost += other.lost;
        self.goals_for += other.goals_for;
        self.goals_against += other.goals_against;
    }

    fn add_result(&mut self, scored: u8, conceded: u8) {
        self.played += 1;
        self.won += u8::from(scored > conceded);
        self.drawn += u8::from(scored == conceded);
        self.lost += u8::from(scored < conceded);
        self.goals_for += u16::from(scored);
        self.goals_against += u16::from(conceded);
    }

    fn read(row: &[u8]) -> Self {
        Self {
            played: row[0],
            won: row[1],
            drawn: row[2],
            lost: row[3],
            goals_for: u16::from_le_bytes([row[4], row[5]]),
            goals_against: u16::from_le_bytes([row[6], row[7]]),
            points: i16::from_le_bytes([row[8], row[9]]),
        }
    }
}

impl LeagueTable {
    pub(crate) fn standing_offset(&self, position: u16) -> Option<u64> {
        let index = u64::from(position.checked_sub(1)?);
        if index >= self.count {
            return None;
        }
        let relative = self
            .offset
            .checked_add(index.checked_mul(LEAGUE_CLUB_STATE_SIZE)?)?;
        if relative.checked_add(LEAGUE_CLUB_STATE_SIZE)? > self.block.size {
            return None;
        }
        self.block.offset.checked_add(relative)
    }

    pub(super) fn eligible_swap_members(
        &self,
        input: &mut (impl Read + Seek),
        format: DivisionSwapFormat,
    ) -> Result<Option<BTreeSet<i32>>> {
        let opponents = self.offset + self.count * LEAGUE_CLUB_STATE_SIZE;
        if read_field::<4>(input, self.block, opponents)?
            != Some(i32::from(format.has_opponents()).to_le_bytes())
        {
            return Ok(None);
        }
        let mut eligible = BTreeSet::new();
        for row in 0..self.count {
            let stats = CLUB_STATS_OFFSET + row * CLUB_STATS_SIZE;
            let standing = self.offset + row * LEAGUE_CLUB_STATE_SIZE;
            let Some(stats) = read_field::<114>(input, self.block, stats)? else {
                return Ok(None);
            };
            if read_field::<42>(input, self.block, standing + 13)?
                .is_none_or(|bytes| bytes.iter().any(|&byte| byte != 0))
            {
                return Ok(None);
            }
            if stats[4..].iter().all(|&byte| byte == 0) {
                eligible.insert(i32_at(&stats, 0));
            } else if format != DivisionSwapFormat::ChileanRestructures {
                return Ok(None);
            }
        }
        Ok(Some(eligible))
    }

    pub(crate) fn club_standing(
        &self,
        input: &mut (impl Read + Seek),
        club: i32,
    ) -> Result<Option<ClubCampaign>> {
        self.club_standing_with_limit(input, club, self.rounds.games_per_club(self.count))
    }

    fn club_standing_with_limit(
        &self,
        input: &mut (impl Read + Seek),
        club: i32,
        game_limit: u64,
    ) -> Result<Option<ClubCampaign>> {
        for row in 0..self.count {
            let Some(data) = read_field::<{ LEAGUE_CLUB_STATE_SIZE as usize }>(
                input,
                self.block,
                self.offset + row * LEAGUE_CLUB_STATE_SIZE,
            )?
            else {
                return Ok(None);
            };
            if i32_at(&data, 0) != club {
                continue;
            }
            let [total, home, away] =
                [17, 31, 45].map(|offset| ClubStanding::read(&data[offset..]));
            let counters = |standing: ClubStanding| {
                [
                    u16::from(standing.played),
                    u16::from(standing.won),
                    u16::from(standing.drawn),
                    u16::from(standing.lost),
                    standing.goals_for,
                    standing.goals_against,
                ]
            };
            let [played, won, drawn, lost, ..] = counters(total);
            let position =
                (u64::from(data[4]) == row && self.count <= 128).then_some(u16::from(data[4]) + 1);
            return Ok((played == won + drawn + lost
                && u64::from(played) <= game_limit
                && home.points.checked_add(away.points) == Some(total.points)
                && counters(total)
                    .into_iter()
                    .zip(counters(home).into_iter().zip(counters(away)))
                    .all(|(total, (home, away))| home.checked_add(away) == Some(total)))
            .then_some(ClubCampaign {
                total,
                home,
                away,
                position,
            }));
        }
        Ok(None)
    }

    pub(crate) fn schedule(
        &self,
        input: &mut (impl Read + Seek),
        calendars: &[(u16, Block)],
        league: i32,
        members: &BTreeSet<i32>,
    ) -> Result<Option<LeagueSchedule>> {
        league_schedule(
            input,
            calendars,
            league,
            self.year,
            members,
            self.rounds,
            None,
        )
    }

    pub(crate) fn regular_results(
        &self,
        input: &mut (impl Read + Seek),
        calendars: &[(u16, Block)],
        league: i32,
        members: &BTreeSet<i32>,
        finished: bool,
    ) -> Result<Option<BTreeMap<i32, [ClubStanding; 2]>>> {
        let mut results = BTreeMap::new();
        let schedule = league_schedule(
            input,
            calendars,
            league,
            self.year,
            members,
            self.rounds,
            Some(&mut results),
        )?;
        Ok(schedule
            .filter(|s| {
                (s.played == s.total) == finished
                    && (!finished
                        || match league {
                            7 => s.promotion.is_none(),
                            8..=10 => matches!(
                                s.promotion,
                                Some(PromotionSchedule::EnglishPlayoff { played: 5 })
                            ),
                            _ => false,
                        })
            })
            .map(|_| results))
    }
}

pub(crate) fn single_table_league(
    input: &mut (impl Read + Seek),
    block: Block,
    name: &str,
    id: i32,
    expected: &BTreeSet<i32>,
) -> Result<Option<LeagueTable>> {
    let Some(state_offset) = league_state_offset(input, block, name)? else {
        return Ok(None);
    };
    let rounds = if id == 79 && name == BRAZILIAN_SECOND_TIER {
        RoundRobin::BrazilianSecondTier
    } else if is_brazilian_third_tier(id, name) {
        RoundRobin::Single
    } else {
        RoundRobin::Double
    };
    Ok(
        league_tables(input, block, state_offset, id, expected, rounds)?.map(
            |(year, offset, count)| LeagueTable {
                block,
                offset,
                count,
                year,
                rounds,
            },
        ),
    )
}

fn league_tables(
    input: &mut (impl Read + Seek),
    block: Block,
    state_offset: u64,
    id: i32,
    expected: &BTreeSet<i32>,
    rounds: RoundRobin,
) -> Result<Option<(u16, u64, u64)>> {
    let Some(state) = read_field::<{ LEAGUE_ID_OFFSET + 4 }>(input, block, state_offset)? else {
        return Ok(None);
    };
    let count = u64::from(u16::from_le_bytes([
        state[LEAGUE_CLUB_COUNT_OFFSET],
        state[LEAGUE_CLUB_COUNT_OFFSET + 1],
    ]));
    let year = u16::from_le_bytes([state[LEAGUE_YEAR_OFFSET], state[LEAGUE_YEAR_OFFSET + 1]]);
    if i32_at(&state, LEAGUE_ID_OFFSET) != id
        || !(1..=9999).contains(&year)
        || count < 2
        || count != expected.len() as u64
        || read_field::<4>(input, block, CLUB_STATS_OFFSET - 4)?
            .is_none_or(|bytes| u64::from(u32_at(&bytes, 0)) != count)
    {
        return Ok(None);
    }
    let standings_offset = if rounds == RoundRobin::Single {
        let Some(stored) =
            read_field::<2>(input, block, state_offset + LEAGUE_ROUNDS_OFFSET as u64)?
        else {
            return Ok(None);
        };
        if count != 20 || u64::from(u16::from_le_bytes(stored)) != rounds.games_per_club(count) {
            return Ok(None);
        }
        65 * count + 31
    } else {
        130 * count - 34
    };
    let Some(first) = state_offset.checked_add(standings_offset) else {
        return Ok(None);
    };
    if first
        .checked_add(LEAGUE_CLUB_STATE_SIZE * count)
        .is_none_or(|end| end > block.size)
    {
        return Ok(None);
    }
    let mut standings = BTreeSet::new();
    let mut statistics = BTreeSet::new();
    for row in 0..count {
        let Some(standing) = read_field::<4>(input, block, first + row * LEAGUE_CLUB_STATE_SIZE)?
        else {
            return Ok(None);
        };
        let Some(stats) = read_field::<4>(input, block, CLUB_STATS_OFFSET + row * CLUB_STATS_SIZE)?
        else {
            return Ok(None);
        };
        standings.insert(i32_at(&standing, 0));
        statistics.insert(i32_at(&stats, 0));
    }
    Ok((&standings == expected && &statistics == expected).then_some((year, first, count)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LeagueSchedule {
    pub(crate) played: usize,
    pub(crate) total: usize,
    pub(crate) promotion: Option<PromotionSchedule>,
    first: Date,
    postponed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PromotionSchedule {
    Groups {
        group_played: usize,
        final_played: Option<usize>,
    },
    Playoff {
        played: usize,
    },
    EnglishPlayoff {
        played: usize,
    },
}

#[derive(Default)]
struct PromotionPlayoff {
    legs: [BTreeSet<(i32, i32)>; 2],
    played: usize,
}

impl PromotionPlayoff {
    fn add(&mut self, row: &[u8; FIXTURE_SIZE as usize], clubs: (i32, i32), played: bool) -> bool {
        if u16::from_le_bytes([row[50], row[51]]) != 1112 || row[66] != 0 {
            return false;
        }
        let leg = match u16::from_le_bytes([row[48], row[49]]) {
            3 => 0,
            4 => 1,
            _ => return false,
        };
        self.played += usize::from(played);
        self.legs[leg].insert(clubs)
    }

    fn verified(&self) -> Option<PromotionSchedule> {
        let [first, second] = &self.legs;
        let clubs: BTreeSet<_> = first
            .iter()
            .flat_map(|&(home, away)| [home, away])
            .collect();
        (first.len() == 2
            && second.len() == 2
            && clubs.len() == 4
            && first
                .iter()
                .all(|&(home, away)| second.contains(&(away, home))))
        .then_some(PromotionSchedule::Playoff {
            played: self.played,
        })
    }
}

// English divisions 8–10 have two home-and-away semifinals and one final.
// The playoff fixture IDs are independent of the direct promotion cutoff.
#[derive(Default)]
struct EnglishPlayoff {
    semifinals: PromotionPlayoff,
    final_game: Option<((i32, i32), bool)>,
}

impl EnglishPlayoff {
    fn add(&mut self, row: &[u8; FIXTURE_SIZE as usize], pair: (i32, i32), played: bool) -> bool {
        if row[66] != 0 || (played && (row[67] >= 254 || row[68] >= 254)) {
            return false;
        }
        let stage = u16::from_le_bytes([row[48], row[49]]);
        match (stage, row[52]) {
            (133 | 134, 0) => {
                self.semifinals.played += usize::from(played);
                self.semifinals.legs[usize::from(stage - 133)].insert(pair)
            }
            (150, 1) if self.final_game.is_none() => {
                self.final_game = Some((pair, played));
                true
            }
            _ => false,
        }
    }

    fn verified(&self) -> Option<PromotionSchedule> {
        self.semifinals.verified()?;
        let mut played = self.semifinals.played;
        if let Some(((home, away), done)) = self.final_game {
            if played != 4
                || !self.semifinals.legs[0]
                    .iter()
                    .all(|&(a, b)| (a == home || b == home) != (a == away || b == away))
            {
                return None;
            }
            played += usize::from(done);
        }
        Some(PromotionSchedule::EnglishPlayoff { played })
    }
}

#[derive(Default)]
struct PromotionFixtures {
    groups: [BTreeSet<(i32, i32)>; 2],
    finals: BTreeMap<u16, (i32, i32)>,
    group_played: usize,
    final_played: usize,
}

impl PromotionFixtures {
    fn add(&mut self, row: &[u8; FIXTURE_SIZE as usize], clubs: (i32, i32), played: bool) -> bool {
        let table = u16::from_le_bytes([row[50], row[51]]);
        match table {
            1101 | 1102 if row[52] < 6 && row[66] == (table - 1101) as u8 => {
                self.group_played += usize::from(played);
                self.groups[usize::from(table - 1101)].insert(clubs)
            }
            0 if row[66] == 2 => {
                let leg = u16::from_le_bytes([row[48], row[49]]);
                self.final_played += usize::from(played);
                matches!(leg, 153 | 154) && self.finals.insert(leg, clubs).is_none()
            }
            _ => false,
        }
    }

    fn verified(&self) -> Option<PromotionSchedule> {
        let members = self.groups.each_ref().map(|group| {
            group
                .iter()
                .flat_map(|&(home, away)| [home, away])
                .collect::<BTreeSet<_>>()
        });
        if self.groups.iter().any(|group| group.len() != 12)
            || members.iter().any(|group| group.len() != 4)
            || !members[0].is_disjoint(&members[1])
        {
            return None;
        }
        if !self.finals.is_empty() {
            let &(home, away) = self.finals.get(&153)?;
            if self.group_played != 24
                || self.finals.get(&154) != Some(&(away, home))
                || !((members[0].contains(&home) && members[1].contains(&away))
                    || (members[1].contains(&home) && members[0].contains(&away)))
            {
                return None;
            }
        }
        Some(PromotionSchedule::Groups {
            group_played: self.group_played,
            final_played: (!self.finals.is_empty()).then_some(self.final_played),
        })
    }
}

impl LeagueSchedule {
    pub(crate) fn before_opening(self, today: Date) -> bool {
        self.played == 0 && !self.postponed && today < self.first
    }
}

fn league_schedule(
    input: &mut (impl Read + Seek),
    calendars: &[(u16, Block)],
    league: i32,
    season: u16,
    members: &BTreeSet<i32>,
    rounds: RoundRobin,
    mut results: Option<&mut BTreeMap<i32, [ClubStanding; 2]>>,
) -> Result<Option<LeagueSchedule>> {
    let count = members.len();
    if count < 2 {
        return Ok(None);
    }
    let Some(total) = rounds.total_games(count) else {
        return Ok(None);
    };
    let mut pairs = BTreeSet::new();
    let mut played = 0;
    let mut first = None::<Date>;
    let mut postponed = false;
    let mut promotion = None::<PromotionFixtures>;
    let mut playoff = None::<PromotionPlayoff>;
    let mut english = None::<EnglishPlayoff>;
    for &(year, block) in calendars {
        let Some(header) = read_field::<4>(input, block, 0)? else {
            return Ok(None);
        };
        let count = u64::from(u32_at(&header, 0));
        if block.size != 4 + FIXTURE_SIZE * count {
            return Ok(None);
        }
        for _ in 0..count {
            let mut row = [0; FIXTURE_SIZE as usize];
            input.read_exact(&mut row)?;
            if i32_at(&row, 0) != league || u16::from_le_bytes([row[44], row[45]]) != season {
                continue;
            }
            if row[67..71] == POSTPONED_FIXTURE {
                postponed = true;
                continue;
            }
            let home = i32_at(&row, 12);
            let away = i32_at(&row, 16);
            let fixture_year = i16::from_le_bytes([row[40], row[41]]);
            let fixture_day = i16::from_le_bytes([row[42], row[43]]);
            let Some(date) = Date::from_ordinal(fixture_year, fixture_day) else {
                return Ok(None);
            };
            if home == away
                || !members.contains(&home)
                || !members.contains(&away)
                || u16::try_from(fixture_year) != Ok(year)
            {
                return Ok(None);
            }
            let has_result = row[67..71] != [255; 4];
            if matches!(league, 8..=10) && rounds == RoundRobin::Double && row[50..52] == [160, 0] {
                if !english
                    .get_or_insert_default()
                    .add(&row, (home, away), has_result)
                {
                    return Ok(None);
                }
                continue;
            }
            if !rounds.regular_fixture(&row) {
                let valid = if rounds == RoundRobin::BrazilianSecondTier {
                    playoff
                        .get_or_insert_default()
                        .add(&row, (home, away), has_result)
                } else {
                    promotion
                        .get_or_insert_default()
                        .add(&row, (home, away), has_result)
                };
                if !valid {
                    return Ok(None);
                }
                continue;
            }
            if !pairs.insert(rounds.pair(home, away)) {
                return Ok(None);
            }
            if has_result && let Some(results) = results.as_deref_mut() {
                if row[67] >= 254 || row[68] >= 254 {
                    return Ok(None);
                }
                for (club, side, scored, conceded) in
                    [(home, 0, row[67], row[68]), (away, 1, row[68], row[67])]
                {
                    let stats = &mut results.entry(club).or_default()[side];
                    if stats.played == u8::MAX {
                        return Ok(None);
                    }
                    stats.add_result(scored, conceded);
                }
            }
            played += usize::from(has_result);
            first = Some(first.map_or(date, |previous| previous.min(date)));
        }
    }
    let promotion = match (promotion, playoff, english) {
        (Some(fixtures), _, _) => Some(fixtures.verified()),
        (_, Some(fixtures), _) => Some(fixtures.verified()),
        (_, _, Some(fixtures)) => Some(fixtures.verified()),
        _ => None,
    };
    let promotion = if let Some(schedule) = promotion {
        let Some(schedule) = schedule.filter(|_| played == total) else {
            return Ok(None);
        };
        Some(schedule)
    } else {
        None
    };
    Ok(first
        .filter(|_| pairs.len() == total)
        .map(|first| LeagueSchedule {
            played,
            total,
            promotion,
            first,
            postponed,
        }))
}

#[derive(Default)]
struct SwapClubCalendar {
    league: BTreeSet<Date>,
    other: BTreeSet<Date>,
    unavailable: bool,
    league_fixtures: BTreeMap<Date, LeagueFixture>,
    league_cup: BTreeSet<Date>,
}

#[derive(Clone, Copy)]
struct LeagueFixture {
    date_offset: u64,
    opponent: i32,
}

#[derive(Clone, Copy)]
pub(super) struct RescheduledLeagueFixture {
    date_offset: u64,
    pub(super) club: i32,
    pub(super) opponent: i32,
    pub(super) before: Date,
    pub(super) after: Date,
}

fn match_swap_calendars(
    sides: [(i32, &SwapClubCalendar); 2],
    sunday_fixtures: &BTreeSet<(i32, Date)>,
) -> Option<Option<RescheduledLeagueFixture>> {
    let [(from_id, from), (to_id, to)] = sides;
    if from.unavailable || to.unavailable || from.league.is_empty() || to.league.is_empty() {
        return None;
    }
    let mut conflicts = [((to_id, to), from), ((from_id, from), to)]
        .into_iter()
        .flat_map(|((id, receiving), original)| {
            original
                .league
                .intersection(&receiving.other)
                .map(move |&date| (id, receiving, original, date))
        });
    let Some((club, receiving, original, before)) = conflicts.next() else {
        return Some(None);
    };
    if conflicts.next().is_some() || !receiving.league_cup.contains(&before) {
        return None;
    }
    let fixture = original.league_fixtures.get(&before)?;
    let saturday = Date::from_ordinal(2000, 0)?;
    let after = before.next_day()?;
    if before.days_since(saturday).rem_euclid(7) != 0
        || after.year() != before.year()
        || original.league.contains(&after)
        || receiving.other.contains(&after)
        || sunday_fixtures.contains(&(fixture.opponent, after))
    {
        return None;
    }
    Some(Some(RescheduledLeagueFixture {
        date_offset: fixture.date_offset,
        club,
        opponent: fixture.opponent,
        before,
        after,
    }))
}

pub(super) fn compatible_swap_calendars(
    input: &mut (impl Read + Seek),
    calendars: &[(u16, Block)],
    today: Date,
    season: u16,
    club: i32,
    divisions: &BTreeMap<i32, i32>,
    format: DivisionSwapFormat,
) -> Result<BTreeMap<i32, Option<RescheduledLeagueFixture>>> {
    let chilean = format == DivisionSwapFormat::ChileanRestructures;
    let saturday = Date::from_ordinal(2000, 0).unwrap();
    let mut sunday_fixtures = BTreeSet::new();
    let mut dates: BTreeMap<_, SwapClubCalendar> = divisions
        .keys()
        .map(|&id| (id, Default::default()))
        .collect();
    for &(year, block) in calendars {
        let Some(header) = read_field::<4>(input, block, 0)? else {
            return Ok(BTreeMap::new());
        };
        let count = u64::from(u32_at(&header, 0));
        if block.size != 4 + FIXTURE_SIZE * count {
            return Ok(BTreeMap::new());
        }
        for fixture in 0..count {
            let mut row = [0; FIXTURE_SIZE as usize];
            input.read_exact(&mut row)?;
            let clubs = [i32_at(&row, 12), i32_at(&row, 16)];
            if !chilean && !clubs.iter().any(|id| dates.contains_key(id)) {
                continue;
            }
            let fixture_year = i16::from_le_bytes([row[40], row[41]]);
            let day = i16::from_le_bytes([row[42], row[43]]);
            let date = Date::from_ordinal(fixture_year, day);
            if chilean
                && let Some(date) = date
                && u16::try_from(fixture_year) == Ok(season)
                && date >= today
                && date.days_since(saturday).rem_euclid(7) == 1
            {
                sunday_fixtures.extend(clubs.map(|id| (id, date)));
            }
            let competition = i32_at(&row, 0);
            let current_season = u16::from_le_bytes([row[44], row[45]]) == season;
            for (id, opponent) in [(clubs[0], clubs[1]), (clubs[1], clubs[0])] {
                let Some(calendar) = dates.get_mut(&id) else {
                    continue;
                };
                let Some(date) = date.filter(|_| u16::try_from(fixture_year) == Ok(year)) else {
                    calendar.unavailable = true;
                    continue;
                };
                if date < today {
                    continue;
                }
                if competition == divisions[&id] && current_season {
                    calendar.unavailable |= i32_at(&row, 8) != -1 || !calendar.league.insert(date);
                    if chilean && date > today && row[67..71] == [255; 4] {
                        calendar.league_fixtures.insert(
                            date,
                            LeagueFixture {
                                date_offset: block.offset + 4 + FIXTURE_SIZE * fixture + 42,
                                opponent,
                            },
                        );
                    }
                } else {
                    if !calendar.other.insert(date) {
                        calendar.league_cup.remove(&date);
                    } else if chilean
                        && competition == CHILEAN_LEAGUE_CUP
                        && current_season
                        && date > today
                        && row[67..71] == [255; 4]
                    {
                        calendar.league_cup.insert(date);
                    }
                }
            }
        }
    }
    let Some(origin) = dates.get(&club) else {
        return Ok(BTreeMap::new());
    };
    Ok(dates
        .iter()
        .filter(|(id, _)| **id != club)
        .filter_map(|(&id, calendar)| {
            match_swap_calendars([(club, origin), (id, calendar)], &sunday_fixtures)
                .map(|reschedule| (id, reschedule))
        })
        .collect())
}

pub(super) fn swap_fixture_years(
    input: &mut (impl Read + Seek),
    block: Block,
    club: i32,
) -> Result<Option<[u8; 2]>> {
    let Ok(club) = u64::try_from(club) else {
        return Ok(None);
    };
    read_field(input, block, 2 * club)
}

pub(super) struct DivisionSwapSide<'a> {
    pub(super) division: i32,
    pub(super) club: i32,
    pub(super) stadiums: [i32; 2],
    pub(super) block: Block,
    pub(super) name: &'a str,
    pub(super) members: BTreeSet<i32>,
}

#[derive(Clone, Copy)]
pub(super) struct DivisionSwapVenue {
    offset: u64,
    original: i32,
    pub(super) destination: usize,
    role: usize,
}

impl DivisionSwapVenue {
    pub(super) fn new(offset: u64, original: i32, destination: usize, role: usize) -> Self {
        Self {
            offset,
            original,
            destination,
            role,
        }
    }

    pub(super) fn patch(self, stadiums: [i32; 2]) -> Option<Patch> {
        let stadium = stadiums[self.role];
        let stadium = if stadium >= 0 { stadium } else { stadiums[0] };
        (stadium != self.original).then(|| {
            Patch::bytes(
                self.offset,
                self.original.to_le_bytes(),
                stadium.to_le_bytes(),
            )
        })
    }
}

pub(super) struct DivisionSwapCalendar {
    pub(super) patches: Vec<Patch>,
    pub(super) venues: Vec<DivisionSwapVenue>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DivisionSwapFormat {
    English,
    ArgentineRestructures,
    Brazilian,
    ChileanRestructures,
    EnglishRestructures,
    FrenchRestructures,
    GermanRestructures,
    PortugueseRestructures,
    UruguayanRestructures,
}

impl DivisionSwapFormat {
    pub(super) fn has_opponents(self) -> bool {
        !matches!(self, Self::English | Self::ChileanRestructures)
    }

    pub(super) fn divisions(self) -> &'static [(i32, &'static str, usize)] {
        match self {
            Self::English => &[
                (7, "English Premier Division_7.tmp", 20),
                (8, "English First Division_8.tmp", 24),
                (9, "English Second Division_9.tmp", 24),
                (10, "English Third Division_10.tmp", 24),
            ],
            Self::ArgentineRestructures => &[
                (63, "Primera División Argentina_63.tmp", 30),
                (64, "Primera Nacional Argentina_64.tmp", 36),
            ],
            Self::Brazilian => &[
                (65, "Campeonato Brasileiro Série A_65.tmp", 20),
                (79, BRAZILIAN_SECOND_TIER, 20),
                (80, BRAZILIAN_THIRD_TIER, 20),
            ],
            Self::ChileanRestructures => &[
                (385, "Liga de Primera Chilena_385.tmp", 16),
                (247, "Liga de Ascenso Chilena_247.tmp", 16),
            ],
            Self::EnglishRestructures => &[
                (7, "Premier League Inglesa_7.tmp", 20),
                (8, "Football League Championship Inglês_8.tmp", 24),
                (9, "Football League One Inglesa_9.tmp", 24),
                (10, "Football League Two Inglesa_10.tmp", 24),
                (93, "National League Inglesa_93.tmp", 24),
                (360, "National League Norte Inglesa_360.tmp", 24),
                (359, "National League Sul Inglesa_359.tmp", 24),
            ],
            Self::FrenchRestructures => &[
                (11, "Ligue 1 Francesa_11.tmp", 18),
                (12, "Ligue 2 Francesa_12.tmp", 18),
                (13, "Ligue 3 Francesa_13.tmp", 18),
            ],
            Self::GermanRestructures => &[
                (16, "Bundesliga Alemã_16.tmp", 18),
                (17, "2_ Bundesliga Alemã_17.tmp", 18),
                (105, "3_ Liga Alemã_105.tmp", 20),
            ],
            Self::PortugueseRestructures => &[
                (46, "Liga Portugal 1_46.tmp", 18),
                (47, "Liga Portugal 2_47.tmp", 18),
                (106, "Liga 3_106.tmp", 20),
            ],
            Self::UruguayanRestructures => &[
                (366, "Liga AUF Uruguaia_366.tmp", 16),
                (367, "Segunda División Uruguaia_367.tmp", 14),
            ],
        }
    }

    pub(super) fn uses_groups(self, division: i32) -> bool {
        matches!(
            (self, division),
            (Self::ArgentineRestructures, 63 | 64)
                | (Self::PortugueseRestructures, 106)
                | (Self::UruguayanRestructures, 366 | 367)
        )
    }

    pub(super) fn localized_name(self, division: i32) -> Option<&'static str> {
        match (self, division) {
            (Self::English, 7) => Some("Primeira Liga Inglesa_7.tmp"),
            (Self::English, 8) => Some("1ª Divisão Inglesa_8.tmp"),
            (Self::English, 9) => Some("2ª Divisão Inglesa_9.tmp"),
            (Self::English, 10) => Some("3ª Divisão Inglesa_10.tmp"),
            _ => None,
        }
    }

    pub(super) fn season_year(self, today: Date) -> u16 {
        today.season_year(match self {
            Self::English
            | Self::EnglishRestructures
            | Self::FrenchRestructures
            | Self::GermanRestructures
            | Self::PortugueseRestructures => ordinal(6, 20),
            Self::ArgentineRestructures
            | Self::Brazilian
            | Self::ChileanRestructures
            | Self::UruguayanRestructures => ordinal(1, 1),
        })
    }

    // The two regional divisions feed into the same national tier.
    pub(super) fn adjacent(self, first: usize, second: usize) -> bool {
        let divisions = self.divisions();
        match (divisions[first].0, divisions[second].0) {
            (359 | 360, other) | (other, 359 | 360) => other == 93,
            _ => first.abs_diff(second) == 1,
        }
    }
}

pub(super) struct GroupedPreseason {
    pub(super) groups: Vec<BTreeSet<i32>>,
    pub(super) eligible: BTreeSet<i32>,
    patches: Vec<Patch>,
}

impl GroupedPreseason {
    // Both Argentine top-flight phases must preserve the same partition.
    // The aggregate table is updated separately by grouped_preseason.
    pub(super) fn swap_groups(&self, division: i32) -> Option<[&BTreeSet<i32>; 2]> {
        match (division, self.groups.as_slice()) {
            (63, [a, b, c, d]) if a == c && b == d => Some([a, b]),
            (64 | 106, [a, b]) => Some([a, b]),
            _ => None,
        }
    }
}

pub(super) fn grouped_preseason(
    input: &mut (impl Read + Seek),
    calendars: &[(u16, Block)],
    today: Date,
    format: DivisionSwapFormat,
    side: &DivisionSwapSide<'_>,
    replacement: Option<i32>,
) -> Result<Option<GroupedPreseason>> {
    let Some(mut calendar) = grouped_league_calendar(
        input,
        calendars,
        (side.name, side.block),
        side.division,
        side.club,
        &side.members,
    )?
    else {
        return Ok(None);
    };
    if !format.uses_groups(side.division)
        || calendar.year != format.season_year(today)
        || calendar.opening.is_none_or(|opening| today >= opening)
        || !calendar.complete
    {
        return Ok(None);
    }
    let Some(state) = league_state_offset(input, side.block, side.name)? else {
        return Ok(None);
    };
    let Some(count) =
        read_field::<4>(input, side.block, CLUB_STATS_OFFSET - 4)?.map(u32::from_le_bytes)
    else {
        return Ok(None);
    };
    let stats_members = if count as usize == side.members.len() {
        &side.members
    } else if side.division == 367 && count == 7 {
        // The initial save can store statistics only for the first group.
        &calendar.tables[0].1
    } else {
        return Ok(None);
    };
    let change = replacement.map(|id| (side.club, id));
    let mut patches = Vec::new();
    let mut stats = BTreeSet::new();
    let mut eligible = side.members.clone();
    for row in 0..u64::from(count) {
        let offset = CLUB_STATS_OFFSET + row * CLUB_STATS_SIZE;
        let Some(data) = read_field::<{ CLUB_STATS_SIZE as usize }>(input, side.block, offset)?
        else {
            return Ok(None);
        };
        let club = i32_at(&data, 0);
        if !stats_members.contains(&club) || !stats.insert(club) {
            return Ok(None);
        }
        if data[4..114].iter().any(|&byte| byte != 0) {
            if format != DivisionSwapFormat::UruguayanRestructures {
                return Ok(None);
            }
            // The Uruguay calendar can open with previous results in other clubs' rows.
            eligible.remove(&club);
            continue;
        }
        if let Some(new) = replacement.filter(|_| club == side.club) {
            patches.push(Patch::bytes(
                side.block.offset + offset,
                club.to_le_bytes(),
                new.to_le_bytes(),
            ));
        }
    }
    if replacement.is_some() && !eligible.contains(&side.club) {
        return Ok(None);
    }
    let groups = calendar
        .tables
        .iter()
        .map(|(_, clubs)| clubs.clone())
        .collect();
    let aggregate = match side.division {
        63 => Some(23214),
        366 => Some(11982),
        367 => Some(5149),
        _ => None,
    };
    if let Some(offset) = aggregate {
        calendar.tables.push((offset, side.members.clone()));
    }
    for (relative, members) in calendar.tables {
        let Some(standing) = state.checked_add(relative) else {
            return Ok(None);
        };
        let count = members.len() as u64;
        let opponents = standing + count * LEAGUE_CLUB_STATE_SIZE;
        if read_field::<4>(input, side.block, opponents)? != Some(1_i32.to_le_bytes()) {
            return Ok(None);
        }
        let mut seen = BTreeSet::new();
        for row in 0..count {
            let offset = standing + row * LEAGUE_CLUB_STATE_SIZE;
            let Some(data) =
                read_field::<{ LEAGUE_CLUB_STATE_SIZE as usize }>(input, side.block, offset)?
            else {
                return Ok(None);
            };
            let owner = i32_at(&data, 0);
            if u64::from(data[4]) != row
                || !members.contains(&owner)
                || !seen.insert(owner)
                || data[13..55].iter().any(|&byte| byte != 0)
                || !swap_opponents(
                    input,
                    side.block,
                    &members,
                    owner,
                    opponents + 4 + 14 * row * (count - 1),
                    change,
                    &mut patches,
                )?
            {
                return Ok(None);
            }
            if let Some(new) = replacement.filter(|_| owner == side.club) {
                patches.push(Patch::bytes(
                    side.block.offset + offset,
                    owner.to_le_bytes(),
                    new.to_le_bytes(),
                ));
            }
        }
    }
    Ok(Some(GroupedPreseason {
        groups,
        eligible,
        patches,
    }))
}

pub(super) fn preseason_division_swap(
    input: &mut (impl Read + Seek),
    calendars: &[(u16, Block)],
    today: Date,
    sides: &[DivisionSwapSide<'_>; 2],
    format: DivisionSwapFormat,
    reschedule: Option<RescheduledLeagueFixture>,
) -> Result<Option<DivisionSwapCalendar>> {
    let mut patches = Vec::new();
    let mut venues = Vec::new();
    let season = format.season_year(today);
    let with_opponents = format.has_opponents();
    let grouped = sides
        .each_ref()
        .map(|side| format.uses_groups(side.division));
    let same_division = sides[0].division == sides[1].division;
    if same_division
        && (!matches!(sides[0].division, 63 | 64 | 106)
            || sides[0].club == sides[1].club
            || !grouped[0]
            || reschedule.is_some())
    {
        return Ok(None);
    }
    let mut rounds = [RoundRobin::Double; 2];
    for (i, side) in sides.iter().enumerate() {
        if grouped[i] {
            let Some(preseason) = grouped_preseason(
                input,
                calendars,
                today,
                format,
                side,
                Some(sides[1 - i].club),
            )?
            else {
                return Ok(None);
            };
            if same_division
                && preseason.swap_groups(side.division).is_none_or(|groups| {
                    groups.iter().any(|members| {
                        members.contains(&side.club) == members.contains(&sides[1 - i].club)
                    })
                })
            {
                return Ok(None);
            }
            patches.extend(preseason.patches);
            continue;
        }
        let Some(table) =
            single_table_league(input, side.block, side.name, side.division, &side.members)?
        else {
            return Ok(None);
        };
        if table.year != season
            || !side.members.contains(&side.club)
            || !table
                .eligible_swap_members(input, format)?
                .is_some_and(|eligible| eligible.contains(&side.club))
        {
            return Ok(None);
        }
        rounds[i] = table.rounds;
        let count = table.count;
        let opponents = table.offset + count * LEAGUE_CLUB_STATE_SIZE;
        for row in 0..count {
            let stats = CLUB_STATS_OFFSET + row * CLUB_STATS_SIZE;
            let standing = table.offset + row * LEAGUE_CLUB_STATE_SIZE;
            let Some(stats_club) = read_field::<4>(input, side.block, stats)? else {
                return Ok(None);
            };
            let Some(standing_club) = read_field::<4>(input, side.block, standing)? else {
                return Ok(None);
            };
            let standing_club = i32::from_le_bytes(standing_club);
            for (offset, club) in [
                (stats, i32::from_le_bytes(stats_club)),
                (standing, standing_club),
            ] {
                if club == side.club {
                    patches.push(Patch::bytes(
                        side.block.offset + offset,
                        club.to_le_bytes(),
                        sides[1 - i].club.to_le_bytes(),
                    ));
                }
            }
            if with_opponents
                && !swap_opponents(
                    input,
                    side.block,
                    &side.members,
                    standing_club,
                    opponents + 4 + 14 * row * (count - 1),
                    Some((side.club, sides[1 - i].club)),
                    &mut patches,
                )?
            {
                return Ok(None);
            }
        }
    }
    let mut pairs = [BTreeSet::new(), BTreeSet::new()];
    let mut dates = BTreeMap::<(i32, Date), bool>::new();
    for &(year, block) in calendars {
        let Some(header) = read_field::<4>(input, block, 0)? else {
            return Ok(None);
        };
        let count = u64::from(u32_at(&header, 0));
        if block.size != 4 + FIXTURE_SIZE * count {
            return Ok(None);
        }
        for fixture in 0..count {
            let mut row = [0; FIXTURE_SIZE as usize];
            input.read_exact(&mut row)?;
            let competition = i32_at(&row, 0);
            let fixture_season = u16::from_le_bytes([row[44], row[45]]);
            let index = sides.iter().position(|side| side.division == competition);
            let league = index.filter(|_| fixture_season == season);
            let mut clubs = [i32_at(&row, 12), i32_at(&row, 16)];
            if league.is_none() && !sides.iter().any(|side| clubs.contains(&side.club)) {
                continue;
            }
            let fixture_year = i16::from_le_bytes([row[40], row[41]]);
            let fixture_day = i16::from_le_bytes([row[42], row[43]]);
            let Some(mut date) = Date::from_ordinal(fixture_year, fixture_day) else {
                return Ok(None);
            };
            if u16::try_from(fixture_year) != Ok(year) {
                return Ok(None);
            }
            if let Some(i) = league {
                let i = if same_division && clubs.contains(&sides[1].club) {
                    1
                } else {
                    i
                };
                let side = &sides[i];
                if clubs[0] == clubs[1]
                    || !clubs.iter().all(|club| side.members.contains(club))
                    || !rounds[i].regular_fixture(&row)
                    || (!grouped[i] && !pairs[i].insert(rounds[i].pair(clubs[0], clubs[1])))
                    || date <= today
                    || row[67..71] != [255; 4]
                {
                    return Ok(None);
                }
                if let Some(position) = clubs.iter().position(|&club| club == side.club) {
                    if i32_at(&row, 8) != -1 {
                        return Ok(None);
                    }
                    let destination = &sides[1 - i];
                    let replacement = destination.club;
                    let fixture_offset = block.offset + 4 + FIXTURE_SIZE * fixture;
                    patches.push(Patch::bytes(
                        fixture_offset + 12 + 4 * position as u64,
                        side.club.to_le_bytes(),
                        replacement.to_le_bytes(),
                    ));
                    let venue = i32_at(&row, 4);
                    if position == 0
                        && venue >= 0
                        && let Some(role) =
                            side.stadiums.iter().position(|&stadium| stadium == venue)
                    {
                        venues.push(DivisionSwapVenue::new(
                            fixture_offset + 4,
                            venue,
                            1 - i,
                            role,
                        ));
                    }
                    clubs[position] = replacement;
                    let offset = fixture_offset + 42;
                    if let Some(change) = reschedule.filter(|change| change.date_offset == offset) {
                        if change.before != date
                            || change.club != replacement
                            || !clubs.contains(&change.opponent)
                        {
                            return Ok(None);
                        }
                        date = change.after;
                        let ordinal = date.encode();
                        patches.push(Patch::bytes(
                            offset,
                            fixture_day.to_le_bytes(),
                            [ordinal[0], ordinal[1]],
                        ));
                    }
                }
            }
            if date >= today {
                for side in sides.iter().filter(|side| clubs.contains(&side.club)) {
                    let changes = league.is_some();
                    match dates.entry((side.club, date)) {
                        Entry::Vacant(entry) => {
                            entry.insert(changes);
                        }
                        Entry::Occupied(entry) if changes || *entry.get() => return Ok(None),
                        Entry::Occupied(_) => {}
                    }
                }
            }
        }
    }
    if sides.iter().enumerate().any(|(i, side)| {
        !grouped[i] && rounds[i].total_games(side.members.len()) != Some(pairs[i].len())
    }) {
        return Ok(None);
    }
    Ok(Some(DivisionSwapCalendar { patches, venues }))
}

fn swap_opponents(
    input: &mut (impl Read + Seek),
    block: Block,
    members: &BTreeSet<i32>,
    owner: i32,
    first: u64,
    replacement: Option<(i32, i32)>,
    patches: &mut Vec<Patch>,
) -> Result<bool> {
    let mut seen = BTreeSet::new();
    for opponent in 0..members.len() as u64 - 1 {
        let offset = first + 14 * opponent;
        let Some(data) = read_field::<14>(input, block, offset)? else {
            return Ok(false);
        };
        let id = i32_at(&data, 0);
        if id == owner
            || !members.contains(&id)
            || !seen.insert(id)
            || data[4..].iter().any(|&byte| byte != 0)
        {
            return Ok(false);
        }
        if let Some((_, new)) = replacement.filter(|&(before, _)| id == before) {
            patches.push(Patch::bytes(
                block.offset + offset,
                id.to_le_bytes(),
                new.to_le_bytes(),
            ));
        }
    }
    Ok(true)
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

    #[test]
    fn argentine_group_swaps_require_both_phases_to_agree() {
        let mut draw = GroupedPreseason {
            groups: vec![BTreeSet::from([1, 2]), BTreeSet::from([3, 4])],
            eligible: BTreeSet::new(),
            patches: vec![],
        };
        assert!(draw.swap_groups(63).is_none());
        assert!(draw.swap_groups(64).is_some());
        assert!(draw.swap_groups(367).is_none());
        draw.groups.extend_from_within(..);
        assert!(draw.swap_groups(63).is_some());
        assert!(draw.swap_groups(106).is_none());
        draw.groups[2] = BTreeSet::from([1, 4]);
        draw.groups[3] = BTreeSet::from([2, 3]);
        assert!(draw.swap_groups(63).is_none());
    }
    use crate::date::Date;

    #[test]
    fn english_regional_divisions_are_adjacent_only_to_the_national_tier() {
        let format = DivisionSwapFormat::EnglishRestructures;
        let tier = |id| {
            format
                .divisions()
                .iter()
                .position(|&(division, _, _)| division == id)
                .unwrap()
        };
        for regional in [359, 360] {
            assert!(format.adjacent(tier(93), tier(regional)));
            assert!(format.adjacent(tier(regional), tier(93)));
            assert!(!format.adjacent(tier(regional), tier(10)));
        }
        assert!(!format.adjacent(tier(359), tier(360)));
        assert!(format.adjacent(tier(10), tier(93)));
    }

    #[test]
    fn division_swap_checks_the_unplayed_head_to_head_rows() {
        use std::io::Cursor;

        let mut bytes = [0; 28];
        bytes[..4].copy_from_slice(&10_i32.to_le_bytes());
        bytes[14..18].copy_from_slice(&30_i32.to_le_bytes());
        let side = DivisionSwapSide {
            division: 65,
            club: 10,
            stadiums: [-1; 2],
            block: Block {
                offset: 0,
                size: bytes.len() as u64,
            },
            name: "League_65.tmp",
            members: BTreeSet::from([10, 20, 30]),
        };
        let mut patches = Vec::new();
        assert!(
            swap_opponents(
                &mut Cursor::new(bytes),
                side.block,
                &side.members,
                20,
                0,
                Some((side.club, 40)),
                &mut patches
            )
            .unwrap()
        );
        assert_eq!(patches.len(), 1);
        bytes[18] = 1;
        assert!(
            !swap_opponents(
                &mut Cursor::new(bytes),
                side.block,
                &side.members,
                20,
                0,
                Some((side.club, 40)),
                &mut patches
            )
            .unwrap()
        );
        bytes[18] = 0;
        bytes[14..18].copy_from_slice(&10_i32.to_le_bytes());
        assert!(
            !swap_opponents(
                &mut Cursor::new(bytes),
                side.block,
                &side.members,
                20,
                0,
                Some((side.club, 40)),
                &mut patches
            )
            .unwrap()
        );
    }

    #[test]
    fn division_swap_rejects_results_and_dates_that_conflict_after_the_exchange() {
        use std::io::Cursor;

        let mut save = Vec::new();
        let mut write_league = |name: &str, division: i32, clubs: [i32; 2]| {
            let state = 92 + 118 * 2 + 1456;
            let standing = state + 130 * 2 - 34;
            let mut bytes = vec![0; standing + 59 * 2 + 4];
            bytes[..name.len()].copy_from_slice(name.as_bytes());
            for (offset, value) in [
                (80, 1),
                (84, 2),
                (88, 2),
                (92, clubs[0]),
                (92 + 118, clubs[1]),
                (state + 55, division),
                (standing, clubs[0]),
                (standing + 59, clubs[1]),
            ] {
                bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
            }
            bytes[state + 47] = 2;
            bytes[state + 49..state + 51].copy_from_slice(&2001_u16.to_le_bytes());
            let block = Block {
                offset: save.len() as u64,
                size: bytes.len() as u64,
            };
            save.extend(bytes);
            block
        };
        let first = "League_7.tmp";
        let second = "League_8.tmp";
        let sides = [
            DivisionSwapSide {
                division: 7,
                club: 10,
                stadiums: [101, 102],
                block: write_league(first, 7, [10, 11]),
                name: first,
                members: BTreeSet::from([10, 11]),
            },
            DivisionSwapSide {
                division: 8,
                club: 20,
                stadiums: [201, -1],
                block: write_league(second, 8, [20, 21]),
                name: second,
                members: BTreeSet::from([20, 21]),
            },
        ];
        let fixtures = save.len();
        save.extend(5_u32.to_le_bytes());
        for (division, venue, home, away, day) in [
            (7_i32, 102_i32, 10_i32, 11_i32, 220_i16),
            (7, 101, 11, 10, 221),
            (8, 999, 20, 21, 220),
            (8, -1, 21, 20, 221),
            (9, 101, 10, 22, 222),
        ] {
            let mut row = [0; 79];
            row[0..4].copy_from_slice(&division.to_le_bytes());
            row[4..8].copy_from_slice(&venue.to_le_bytes());
            row[8..12].fill(255);
            row[12..16].copy_from_slice(&home.to_le_bytes());
            row[16..20].copy_from_slice(&away.to_le_bytes());
            row[40..42].copy_from_slice(&2001_i16.to_le_bytes());
            row[42..44].copy_from_slice(&day.to_le_bytes());
            row[44..46].copy_from_slice(&2001_u16.to_le_bytes());
            row[67..71].fill(255);
            save.extend(row);
        }
        let calendars = [(
            2001,
            Block {
                offset: fixtures as u64,
                size: (save.len() - fixtures) as u64,
            },
        )];
        let today = Date::parse("2001-07-14").unwrap();
        let preview = |save: &[u8]| {
            preseason_division_swap(
                &mut Cursor::new(save),
                &calendars,
                today,
                &sides,
                DivisionSwapFormat::English,
                None,
            )
            .unwrap()
        };
        let calendar = preview(&save).unwrap();
        assert_eq!(calendar.patches.len(), 8);
        let [venue] = calendar.venues.as_slice() else {
            panic!("expected one home fixture with a linked venue");
        };
        assert_eq!(venue.destination, 1);
        for (stadiums, expected) in [(sides[1].stadiums, 201_i32), ([301, -1], 301)] {
            assert!(
                venue.patch(stadiums)
                    == Some(Patch::bytes(
                        (fixtures + 8) as u64,
                        102_i32.to_le_bytes(),
                        expected.to_le_bytes(),
                    ))
            );
        }
        let result = fixtures + 4 + 67;
        save[result] = 0;
        assert!(preview(&save).is_none());
        save[result] = 255;
        let friendly_date = fixtures + 4 + 4 * 79 + 42;
        save[friendly_date..friendly_date + 2].copy_from_slice(&220_i16.to_le_bytes());
        assert!(preview(&save).is_none());
    }

    #[test]
    fn brazilian_swap_requires_full_calendars_with_the_correct_number_of_legs() {
        use std::io::Cursor;

        let mut save = Vec::new();
        let sides: [_; 2] = std::array::from_fn(|side| {
            let &(division, name, _) = &DivisionSwapFormat::Brazilian.divisions()[side + 1];
            let first = 10 + side as i32 * 20;
            let clubs = first..first + 20;
            let state = 92 + 118 * 20 + 1456;
            let standing = state
                + if division == 80 {
                    65 * 20 + 31
                } else {
                    130 * 20 - 34
                };
            let opponents = standing + 59 * 20;
            let mut league = vec![0; opponents + 4 + 14 * 20 * 19];
            let encoded_name: Vec<_> = name.chars().map(|char| char as u8).collect();
            league[..encoded_name.len()].copy_from_slice(&encoded_name);
            for (offset, value) in [
                (80, 1),
                (84, 20),
                (88, 20),
                (state + LEAGUE_ID_OFFSET, division),
                (opponents, 1),
            ] {
                league[offset..][..4].copy_from_slice(&value.to_le_bytes());
            }
            league[state + LEAGUE_CLUB_COUNT_OFFSET] = 20;
            league[state + LEAGUE_YEAR_OFFSET..][..2].copy_from_slice(&2027_u16.to_le_bytes());
            league[state + LEAGUE_ROUNDS_OFFSET] = if division == 80 { 19 } else { 38 };
            for (index, club) in clubs.clone().enumerate() {
                league[92 + 118 * index..][..4].copy_from_slice(&club.to_le_bytes());
                league[standing + 59 * index..][..4].copy_from_slice(&club.to_le_bytes());
                for (i, opponent) in clubs.clone().filter(|&id| id != club).enumerate() {
                    let row = opponents + 4 + 14 * (index * 19 + i);
                    league[row..][..4].copy_from_slice(&opponent.to_le_bytes());
                }
            }
            let block = Block {
                offset: save.len() as u64,
                size: league.len() as u64,
            };
            save.extend(league);
            DivisionSwapSide {
                division,
                club: first,
                stadiums: [-1; 2],
                name,
                block,
                members: clubs.collect(),
            }
        });
        let start = save.len();
        save.extend(570_u32.to_le_bytes());
        for (side, rounds) in sides.iter().zip([RoundRobin::Double, RoundRobin::Single]) {
            for &home in &side.members {
                for &away in &side.members {
                    if home == away || (rounds == RoundRobin::Single && home > away) {
                        continue;
                    }
                    let day = 100 + home + away + if home > away { 50 } else { 0 };
                    let mut row = [0; FIXTURE_SIZE as usize];
                    row[..4].copy_from_slice(&side.division.to_le_bytes());
                    row[8..12].fill(255);
                    row[12..16].copy_from_slice(&home.to_le_bytes());
                    row[16..20].copy_from_slice(&away.to_le_bytes());
                    row[40..42].copy_from_slice(&2027_u16.to_le_bytes());
                    row[42..44].copy_from_slice(&(day as u16).to_le_bytes());
                    row[44..46].copy_from_slice(&2027_u16.to_le_bytes());
                    if rounds == RoundRobin::Single {
                        row[50..52].copy_from_slice(&BRAZILIAN_THIRD_TIER_REGULAR.to_le_bytes());
                    }
                    row[66..71].fill(255);
                    save.extend(row);
                }
            }
        }
        let calendars = [(
            2027,
            Block {
                offset: start as u64,
                size: (save.len() - start) as u64,
            },
        )];
        let today = Date::parse("2027-01-03").unwrap();
        let verify = |bytes: &[u8]| {
            preseason_division_swap(
                &mut Cursor::new(bytes),
                &calendars,
                today,
                &sides,
                DivisionSwapFormat::Brazilian,
                None,
            )
            .unwrap()
        };
        assert_eq!(verify(&save).unwrap().patches.len(), 99);
        let first_in_c = start + 4 + 380 * FIXTURE_SIZE as usize;
        save[first_in_c + 52] = 19;
        assert!(verify(&save).is_none());
        save[first_in_c + 52] = 0;
        let second_in_c = first_in_c + FIXTURE_SIZE as usize;
        save[second_in_c + 12..][..4].copy_from_slice(&31_i32.to_le_bytes());
        save[second_in_c + 16..][..4].copy_from_slice(&30_i32.to_le_bytes());
        assert!(verify(&save).is_none());
    }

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

    #[test]
    fn state_swaps_require_finished_editions_and_exclude_clubs_with_future_fixtures() {
        use std::io::Cursor;

        let year = 2027_u16;
        let today = Date::from_ordinal(year as i16, 340).unwrap();
        let state = (CLUB_STATS_OFFSET + 12 * CLUB_STATS_SIZE + 1456) as usize;
        let size = state + LEAGUE_ID_OFFSET + 4;
        let mut bytes = Vec::new();
        let competitions = [(262_i32, "Mineiro", 100_i32), (266, "Paranaense", 200)].map(
            |(id, name, champion)| {
                let block = Block {
                    offset: bytes.len() as u64,
                    size: size as u64,
                };
                let mut league = vec![0; size];
                league[..name.len()].copy_from_slice(name.as_bytes());
                for (offset, value) in [
                    (80, 1_i32),
                    (84, 12),
                    (88, 12),
                    (state + LEAGUE_ID_OFFSET, id),
                ] {
                    league[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
                }
                league[state + LEAGUE_YEAR_OFFSET..state + LEAGUE_YEAR_OFFSET + 2]
                    .copy_from_slice(&year.to_le_bytes());
                for row in 0..12 {
                    let offset = (CLUB_STATS_OFFSET + row * CLUB_STATS_SIZE) as usize;
                    league[offset..offset + 4]
                        .copy_from_slice(&(champion + row as i32).to_le_bytes());
                }
                bytes.extend(league);
                (id, name, block, champion)
            },
        );
        let calendar = Block {
            offset: bytes.len() as u64,
            size: 4 + 13 * FIXTURE_SIZE,
        };
        bytes.extend(13_u32.to_le_bytes());
        for (id, _, _, champion) in competitions {
            for pair in 0..6 {
                let mut fixture = [0; FIXTURE_SIZE as usize];
                fixture[..4].copy_from_slice(&id.to_le_bytes());
                fixture[12..16].copy_from_slice(&(champion + pair * 2).to_le_bytes());
                fixture[16..20].copy_from_slice(&(champion + pair * 2 + 1).to_le_bytes());
                fixture[40..42].copy_from_slice(&year.to_le_bytes());
                fixture[44..46].copy_from_slice(&year.to_le_bytes());
                bytes.extend(fixture);
            }
        }
        let mut future_fixture = [0; FIXTURE_SIZE as usize];
        future_fixture[12..16].copy_from_slice(&101_i32.to_le_bytes());
        future_fixture[40..42].copy_from_slice(&(year + 1).to_le_bytes());
        bytes.extend(future_fixture);

        let calendars = [(year, calendar)];
        let read = |bytes: &[u8], competitions| {
            closed_state_championships(&mut Cursor::new(bytes), competitions, &calendars, today)
                .unwrap()
        };
        assert_eq!(
            read(&bytes, competitions),
            Some([
                (100..112).filter(|&id| id != 101).collect(),
                (200..212).collect(),
            ])
        );
        let mut invalid_champion = competitions;
        invalid_champion[0].3 = 200;
        assert_eq!(read(&bytes, invalid_champion), None);

        let result = calendar.offset as usize + 4 + 67;
        bytes[result..result + 4].fill(255);
        assert_eq!(read(&bytes, competitions), None);
    }

    #[test]
    fn verifies_the_registered_clubs_across_both_league_tables() {
        use std::io::Cursor;

        let name = "League_7.tmp";
        let stats = CLUB_STATS_OFFSET as usize;
        let state = stats + 2 * CLUB_STATS_SIZE as usize + 16 + 1440;
        let standings = state + 130 * 2 - 34;
        let second_standing = standings + LEAGUE_CLUB_STATE_SIZE as usize;
        let mut bytes = vec![0; second_standing + LEAGUE_CLUB_STATE_SIZE as usize + 4];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        for (offset, value) in [
            (80, 1_i32),
            (84, 2),
            (88, 2),
            (stats, 10),
            (stats + CLUB_STATS_SIZE as usize, 20),
            (state + LEAGUE_ID_OFFSET, 7),
            (standings, 20),
            (second_standing, 10),
        ] {
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes[state + LEAGUE_CLUB_COUNT_OFFSET] = 2;
        bytes[state + LEAGUE_YEAR_OFFSET..state + LEAGUE_YEAR_OFFSET + 2]
            .copy_from_slice(&2027_u16.to_le_bytes());
        let block = Block {
            offset: 0,
            size: bytes.len() as u64,
        };
        let expected = BTreeSet::from([10, 20]);
        let verify = |bytes: &[u8], block| {
            single_table_league(&mut Cursor::new(bytes), block, name, 7, &expected)
                .unwrap()
                .map(|table| table.year)
        };
        assert_eq!(verify(&bytes, block), Some(2027));
        let table = single_table_league(&mut Cursor::new(&bytes), block, name, 7, &expected)
            .unwrap()
            .unwrap();
        let eligible = |bytes: &[u8], format| {
            table
                .eligible_swap_members(&mut Cursor::new(bytes), format)
                .unwrap()
        };
        assert_eq!(
            eligible(&bytes, DivisionSwapFormat::English),
            Some(expected.clone())
        );
        let retained_stat = stats + CLUB_STATS_SIZE as usize + 24;
        bytes[retained_stat] = 2;
        assert_eq!(
            eligible(&bytes, DivisionSwapFormat::ChileanRestructures),
            Some(BTreeSet::from([10]))
        );
        assert!(eligible(&bytes, DivisionSwapFormat::English).is_none());
        bytes[retained_stat] = 0;
        for offset in [25, 53] {
            let start = second_standing + offset;
            bytes[start..start + 2].copy_from_slice(&(-4_i16).to_le_bytes());
        }
        assert!(eligible(&bytes, DivisionSwapFormat::English).is_none());
        assert!(eligible(&bytes, DivisionSwapFormat::ChileanRestructures).is_none());
        bytes[second_standing + 53..second_standing + 55].fill(0);
        for offset in [17, 31] {
            let start = second_standing + offset;
            bytes[start..start + 10].copy_from_slice(&[1, 1, 0, 0, 2, 0, 1, 0, 254, 255]);
        }
        bytes[second_standing + 4] = 1;
        let checked = ClubStanding {
            played: 1,
            won: 1,
            drawn: 0,
            lost: 0,
            goals_for: 2,
            goals_against: 1,
            points: -2,
        };
        let campaign = ClubCampaign {
            total: checked,
            home: checked,
            away: ClubStanding::read(&[0; 10]),
            position: Some(2),
        };
        assert_eq!(
            table.club_standing(&mut Cursor::new(&bytes), 10).unwrap(),
            Some(campaign)
        );
        bytes[second_standing + 4] = 0;
        assert_eq!(
            table.club_standing(&mut Cursor::new(&bytes), 10).unwrap(),
            Some(ClubCampaign {
                position: None,
                ..campaign
            })
        );
        bytes[second_standing + 53..second_standing + 55].copy_from_slice(&(-1_i16).to_le_bytes());
        assert_eq!(
            table.club_standing(&mut Cursor::new(&bytes), 10).unwrap(),
            None
        );
        bytes[second_standing + 53..second_standing + 55].fill(0);
        bytes[second_standing + 35] = 3;
        assert_eq!(
            table.club_standing(&mut Cursor::new(&bytes), 10).unwrap(),
            None
        );
        let truncated = Block {
            size: block.size - 5,
            ..block
        };
        assert_eq!(verify(&bytes, truncated), None);
        bytes[second_standing..second_standing + 4].copy_from_slice(&20_i32.to_le_bytes());
        assert_eq!(verify(&bytes, block), None);
    }

    #[test]
    fn reads_brazilian_third_tier_standings_for_a_single_round_robin() {
        use std::io::Cursor;

        let name = BRAZILIAN_THIRD_TIER;
        let members: BTreeSet<i32> = (100..120).collect();
        let state = 92 + members.len() * CLUB_STATS_SIZE as usize + 16 + 1440;
        let first = state + 65 * members.len() + 31;
        let mut bytes = vec![0; first + members.len() * LEAGUE_CLUB_STATE_SIZE as usize];
        for (offset, value) in [
            (80, 1_i32),
            (84, 20),
            (88, 20),
            (state + LEAGUE_ID_OFFSET, 80),
        ] {
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        let encoded_name = b"Campeonato Brasileiro S\xe9rie C_80.tmp";
        bytes[..encoded_name.len()].copy_from_slice(encoded_name);
        bytes[state + LEAGUE_CLUB_COUNT_OFFSET] = 20;
        bytes[state + LEAGUE_YEAR_OFFSET..][..2].copy_from_slice(&2027_u16.to_le_bytes());
        bytes[state + LEAGUE_ROUNDS_OFFSET] = 19;
        for (row, club) in members.iter().enumerate() {
            let stats = CLUB_STATS_OFFSET as usize + row * CLUB_STATS_SIZE as usize;
            let standings = first + row * LEAGUE_CLUB_STATE_SIZE as usize;
            bytes[stats..][..4].copy_from_slice(&club.to_le_bytes());
            bytes[standings..][..4].copy_from_slice(&club.to_le_bytes());
        }
        let block = Block {
            offset: 0,
            size: bytes.len() as u64,
        };
        let read = |bytes: &[u8]| {
            single_table_league(&mut Cursor::new(bytes), block, name, 80, &members).unwrap()
        };
        assert_eq!(read(&bytes).unwrap().year, 2027);
        bytes[state + LEAGUE_ROUNDS_OFFSET] = 38;
        assert!(read(&bytes).is_none());
    }

    #[test]
    fn validates_disjoint_promotion_groups_and_the_two_final_legs() {
        let mut promotion = PromotionFixtures::default();
        let mut row = [0; FIXTURE_SIZE as usize];
        for group in 0..2_u16 {
            let table = 1101 + group;
            row[50..52].copy_from_slice(&table.to_le_bytes());
            row[66] = group as u8;
            let first = i32::from(group) * 4;
            for home in first..first + 4 {
                for away in (first..first + 4).filter(|away| *away != home) {
                    assert!(promotion.add(&row, (home, away), true));
                }
            }
        }
        assert_eq!(
            promotion.verified(),
            Some(PromotionSchedule::Groups {
                group_played: 24,
                final_played: None
            }),
        );
        row[50..52].fill(0);
        row[66] = 2;
        row[48] = 153;
        assert!(promotion.add(&row, (0, 4), true));
        assert!(promotion.verified().is_none());
        row[48] = 154;
        assert!(promotion.add(&row, (4, 0), false));
        assert_eq!(
            promotion.verified(),
            Some(PromotionSchedule::Groups {
                group_played: 24,
                final_played: Some(1)
            }),
        );
        promotion.finals.insert(154, (0, 4));
        assert!(promotion.verified().is_none());
    }

    #[test]
    fn english_playoffs_preserve_regular_results_and_require_distinct_semifinals() {
        use std::io::Cursor;
        let members = BTreeSet::from([10_i32, 20, 30, 40]);
        let mut calendar = 17_u32.to_le_bytes().to_vec();
        let mut fixture = |home: i32, away: i32, stage: u16| {
            let mut row = [0; FIXTURE_SIZE as usize];
            row[..4].copy_from_slice(&8_i32.to_le_bytes());
            row[12..16].copy_from_slice(&home.to_le_bytes());
            row[16..20].copy_from_slice(&away.to_le_bytes());
            row[40..42].copy_from_slice(&2002_u16.to_le_bytes());
            row[44..46].copy_from_slice(&2001_u16.to_le_bytes());
            row[48..50].copy_from_slice(&stage.to_le_bytes());
            if stage == 0 {
                row[66] = 255;
            } else {
                row[50] = 160;
                row[52] = u8::from(stage == 150);
            }
            row[67] = 1;
            calendar.extend_from_slice(&row);
        };
        for &home in &members {
            for &away in members.iter().filter(|&&away| home != away) {
                fixture(home, away, 0);
            }
        }
        fixture(10, 20, 133);
        fixture(30, 40, 133);
        fixture(20, 10, 134);
        fixture(40, 30, 134);
        fixture(10, 30, 150);
        let read = |data: &[u8]| {
            let block = Block {
                offset: 0,
                size: data.len() as u64,
            };
            let mut results = BTreeMap::new();
            let schedule = league_schedule(
                &mut Cursor::new(data),
                &[(2002, block)],
                8,
                2001,
                &members,
                RoundRobin::Double,
                Some(&mut results),
            )
            .unwrap()?;
            assert_eq!((schedule.played, schedule.total), (12, 12));
            assert_eq!(results[&10][0].won, 3);
            schedule.promotion
        };
        assert_eq!(
            read(&calendar),
            Some(PromotionSchedule::EnglishPlayoff { played: 5 })
        );
        let last = 4 + 16 * FIXTURE_SIZE as usize;
        calendar[last + 67..last + 71].fill(255);
        assert_eq!(
            read(&calendar),
            Some(PromotionSchedule::EnglishPlayoff { played: 4 })
        );
        for (index, value) in [
            (last + 16, 20),
            (last + 48, 133),
            (last + 52, 0),
            (last - 79 + 16, 10),
            (last - 79 + 67, 255),
            (last - 79 + 66, 255),
            (4 + 67, 254),
        ] {
            let mut invalid = calendar.clone();
            invalid[index] = value;
            assert!(read(&invalid).is_none(), "byte {index}");
        }
    }

    #[test]
    fn separates_second_tier_playoffs_from_the_regular_calendar() {
        use std::io::Cursor;

        let members = BTreeSet::from([10_i32, 20, 30, 40]);
        let mut calendar = 16_u32.to_le_bytes().to_vec();
        let mut fixture = |home: i32, away: i32, playoff: u16, played: bool| {
            let mut row = [0; FIXTURE_SIZE as usize];
            row[..4].copy_from_slice(&79_i32.to_le_bytes());
            row[12..16].copy_from_slice(&home.to_le_bytes());
            row[16..20].copy_from_slice(&away.to_le_bytes());
            row[40..42].copy_from_slice(&2027_u16.to_le_bytes());
            row[44..46].copy_from_slice(&2027_u16.to_le_bytes());
            if playoff == 0 {
                row[66] = 255;
            } else {
                row[48..50].copy_from_slice(&playoff.to_le_bytes());
                row[50..52].copy_from_slice(&1112_u16.to_le_bytes());
            }
            if !played {
                row[67..71].fill(255);
            }
            calendar.extend_from_slice(&row);
        };
        for &home in &members {
            for &away in members.iter().filter(|&&away| home != away) {
                fixture(home, away, 0, true);
            }
        }
        fixture(10, 20, 3, true);
        fixture(30, 40, 3, true);
        fixture(20, 10, 4, false);
        fixture(40, 30, 4, false);
        let block = Block {
            offset: 0,
            size: calendar.len() as u64,
        };
        let read = |calendar: &[u8], rounds| {
            league_schedule(
                &mut Cursor::new(calendar),
                &[(2027, block)],
                79,
                2027,
                &members,
                rounds,
                None,
            )
            .unwrap()
        };
        let schedule = read(&calendar, RoundRobin::BrazilianSecondTier).unwrap();
        assert_eq!((schedule.played, schedule.total), (12, 12));
        assert_eq!(
            schedule.promotion,
            Some(PromotionSchedule::Playoff { played: 2 })
        );
        assert!(read(&calendar, RoundRobin::Double).is_none());

        let mut incomplete = calendar.clone();
        incomplete[4 + 67..4 + 71].fill(255);
        assert!(read(&incomplete, RoundRobin::BrazilianSecondTier).is_none());
        let away = 4 + 15 * FIXTURE_SIZE as usize + 16;
        calendar[away..away + 4].copy_from_slice(&10_i32.to_le_bytes());
        assert!(read(&calendar, RoundRobin::BrazilianSecondTier).is_none());
    }

    #[test]
    fn argentine_top_flight_moves_both_phases_and_the_aggregate_together() {
        use std::io::Cursor;
        let name = "Primera División Argentina_63.tmp";
        let state = 92 + 30 * 118 + 16 + 1440;
        let size = state + 23214 + 30 * 59 + 4 + 30 * 29 * 14;
        let mut bytes = vec![0; size];
        let encoded = b"Primera Divisi\xf3n Argentina_63.tmp";
        bytes[..encoded.len()].copy_from_slice(encoded);
        bytes[80] = 1;
        bytes[84] = 30;
        bytes[88] = 30;
        bytes[state + LEAGUE_YEAR_OFFSET..][..2].copy_from_slice(&2027_u16.to_le_bytes());
        bytes[state + LEAGUE_ID_OFFSET] = 63;
        for club in 0..30 {
            bytes[92 + 118 * club] = club as u8;
        }
        bytes.extend(420_u32.to_le_bytes());
        for (start, first, count, tag, marker) in [
            (1071, 0, 15, 1085_u16, 255),
            (11250, 15, 15, 1086, 1),
            (6165, 0, 15, 1093, 0),
            (16335, 15, 15, 1094, 2),
            (23214, 0, 30, 0, 0),
        ] {
            let opponents = state + start + count * 59;
            bytes[opponents] = 1;
            for i in 0..count {
                let row = state + start + i * 59;
                bytes[row] = (first + i) as u8;
                bytes[row + 4] = i as u8;
                for (k, j) in (0..count).filter(|&j| i != j).enumerate() {
                    bytes[opponents + 4 + (i * (count - 1) + k) * 14] = (first + j) as u8;
                    if tag == 0 || i > j {
                        continue;
                    }
                    let mut game = [0; FIXTURE_SIZE as usize];
                    game[0] = 63;
                    game[8..12].fill(255);
                    game[12] = (first + i) as u8;
                    game[16] = (first + j) as u8;
                    game[40..42].copy_from_slice(&2027_u16.to_le_bytes());
                    game[42] = 30 + ((i + j) % 15) as u8 + 100 * u8::from(tag >= 1093);
                    game[44..46].copy_from_slice(&2027_u16.to_le_bytes());
                    game[50..52].copy_from_slice(&tag.to_le_bytes());
                    game[66] = marker;
                    game[67..71].fill(255);
                    bytes.extend(game);
                }
            }
        }
        let swap = |data: &[u8], other| {
            let sides = [0, other].map(|club| DivisionSwapSide {
                division: 63,
                club,
                stadiums: [-1; 2],
                name,
                block: Block {
                    offset: 0,
                    size: size as u64,
                },
                members: (0..30).collect(),
            });
            preseason_division_swap(
                &mut Cursor::new(data),
                &[(
                    2027,
                    Block {
                        offset: size as u64,
                        size: (data.len() - size) as u64,
                    },
                )],
                Date::parse("2027-01-03").unwrap(),
                &sides,
                DivisionSwapFormat::ArgentineRestructures,
                None,
            )
            .unwrap()
        };
        assert!(swap(&bytes, 1).is_none());
        assert_eq!(
            swap(&bytes, 15).unwrap().patches.len(),
            2 * (1 + 15 + 15 + 30 + 28)
        );
        for offset in [state + 23214, state + 6165, size + 4 + 210 * 79 + 67] {
            let mut invalid = bytes.clone();
            invalid[offset] = 1;
            assert!(swap(&invalid, 15).is_none());
        }
    }

    #[test]
    fn argentine_group_calendar_counts_only_the_clubs_group_in_each_phase() {
        use std::io::Cursor;

        let name = "Primera División Argentina_63.tmp";
        let state = 84 + 8 + 8 + 1440 + 8;
        let mut bytes = vec![0; state + 6165 + 15 * LEAGUE_CLUB_STATE_SIZE as usize];
        let encoded = b"Primera Divisi\xf3n Argentina_63.tmp";
        bytes[..encoded.len()].copy_from_slice(encoded);
        bytes[80] = 1;
        bytes[state + LEAGUE_YEAR_OFFSET..][..2].copy_from_slice(&2027_u16.to_le_bytes());
        bytes[state + LEAGUE_ID_OFFSET] = 63;
        for standings in [state + 1071, state + 6165] {
            for rank in 0..15_i32 {
                let offset = standings + rank as usize * LEAGUE_CLUB_STATE_SIZE as usize;
                bytes[offset..][..4].copy_from_slice(&rank.to_le_bytes());
                bytes[offset + 4] = rank as u8;
            }
        }
        for offset in [17, 31] {
            bytes[state + 1071 + offset..][..10]
                .copy_from_slice(&[12, 12, 0, 0, 24, 0, 12, 0, 36, 0]);
            bytes[state + 6165 + offset..][..10].copy_from_slice(&[1, 1, 0, 0, 3, 0, 0, 0, 3, 0]);
        }
        let calendar_start = bytes.len();
        bytes.extend(420_u32.to_le_bytes());
        for (tag, group, marker, results) in [
            (1085_u16, 0_i32, 255, 12),
            (1086, 15, 1, 20),
            (1093, 0, 0, 0),
            (1094, 15, 2, 0),
        ] {
            let fixtures = (group..group + 15)
                .flat_map(|club| (club + 1..group + 15).map(move |other| (club, other)));
            for (index, (home, away)) in fixtures.enumerate() {
                let mut row = [0; FIXTURE_SIZE as usize];
                row[0] = 63;
                row[12..16].copy_from_slice(&home.to_le_bytes());
                row[16..20].copy_from_slice(&away.to_le_bytes());
                row[40..42].copy_from_slice(&2027_u16.to_le_bytes());
                row[44..46].copy_from_slice(&2027_u16.to_le_bytes());
                row[50..52].copy_from_slice(&tag.to_le_bytes());
                row[66] = marker;
                if index >= results {
                    row[67..71].fill(255);
                } else {
                    row[67..69].copy_from_slice(&[2, 1]);
                }
                bytes.extend_from_slice(&row);
            }
        }
        let verify = |bytes: &[u8], club| {
            grouped_league_calendar(
                &mut Cursor::new(bytes),
                &[(
                    2027,
                    Block {
                        offset: calendar_start as u64,
                        size: (bytes.len() - calendar_start) as u64,
                    },
                )],
                (
                    name,
                    Block {
                        offset: 0,
                        size: calendar_start as u64,
                    },
                ),
                63,
                club,
                &(0..30).collect(),
            )
            .unwrap()
        };
        let first_group = verify(&bytes, 0).unwrap();
        assert_eq!(first_group.phases, [(12, 105), (0, 105)]);
        let campaign = first_group.campaign.unwrap();
        assert_eq!(campaign.position, Some(1));
        assert_eq!(campaign.total.points, 36);
        assert_eq!(campaign.home.goals_for, 24);
        assert_eq!(campaign.away.played, 0);
        assert_eq!(verify(&bytes, 15).unwrap().phases, [(20, 105), (0, 105)]);
        let fixture = calendar_start + 4;
        bytes[fixture + 67] = 3;
        assert!(verify(&bytes, 0).unwrap().campaign.is_none());
        let second_phase = fixture + 210 * FIXTURE_SIZE as usize;
        bytes[second_phase + 67..second_phase + 71].copy_from_slice(&[3, 0, 0, 0]);
        let result = verify(&bytes, 0).unwrap();
        assert_eq!(result.phases, [(12, 105), (1, 105)]);
        assert_eq!(result.campaign.unwrap().total.points, 3);
        bytes[fixture + 16] = 15;
        assert!(verify(&bytes, 0).is_none());
    }

    #[test]
    fn uruguayan_second_tier_accumulates_the_initial_group_and_regular_rounds() {
        use std::io::Cursor;

        let name = "Segunda División Uruguaia_367.tmp";
        let state = 84 + 8 + 7 * 118 + 8 + 1440 + 8;
        let table = state + 5149;
        let mut bytes = vec![0; table + 14 * (59 + 13 * 14) + 4];
        let encoded = b"Segunda Divisi\xf3n Uruguaia_367.tmp";
        bytes[..encoded.len()].copy_from_slice(encoded);
        bytes[80] = 1;
        bytes[84] = 8;
        bytes[88] = 7;
        bytes[state + LEAGUE_YEAR_OFFSET..][..2].copy_from_slice(&2027_u16.to_le_bytes());
        bytes[state + LEAGUE_ID_OFFSET..][..4].copy_from_slice(&367_i32.to_le_bytes());
        for club in 0..7_i32 {
            let stats = 92 + club as usize * 118;
            bytes[stats..][..4].copy_from_slice(&club.to_le_bytes());
            bytes[stats + 114] = club as u8 + 1;
        }
        for (position, group) in [
            (state + 551, 0..7_i32),
            (state + 2133, 7..14),
            (table, 0..14),
        ] {
            let count = group.len();
            let opponents = position + count * 59;
            bytes[opponents] = 1;
            for (rank, club) in group.clone().enumerate() {
                let offset = position + rank * 59;
                bytes[offset..][..4].copy_from_slice(&club.to_le_bytes());
                bytes[offset + 4] = rank as u8;
                for (index, other) in group.clone().filter(|&other| other != club).enumerate() {
                    let row = opponents + 4 + 14 * (rank * (count - 1) + index);
                    bytes[row..][..4].copy_from_slice(&other.to_le_bytes());
                }
            }
        }
        for offset in [17, 31] {
            bytes[table + offset..][..10].copy_from_slice(&[7, 7, 0, 0, 14, 0, 7, 0, 21, 0]);
        }
        let calendar_start = bytes.len();
        bytes.extend(225_u32.to_le_bytes());
        let mut fixture = |stage: u16, marker, home: i32, away: i32, played| {
            let mut row = [0; FIXTURE_SIZE as usize];
            row[..4].copy_from_slice(&367_i32.to_le_bytes());
            row[12..16].copy_from_slice(&home.to_le_bytes());
            row[16..20].copy_from_slice(&away.to_le_bytes());
            row[40..42].copy_from_slice(&2027_u16.to_le_bytes());
            row[44..46].copy_from_slice(&2027_u16.to_le_bytes());
            row[50..52].copy_from_slice(&stage.to_le_bytes());
            row[66] = marker;
            row[67..71].copy_from_slice(if played { &[2, 1, 0, 0] } else { &[255; 4] });
            bytes.extend_from_slice(&row);
        };
        for (start, code, marker) in [(0, 1085, 255), (7, 1086, 0)] {
            for home in start..start + 7 {
                for away in home + 1..start + 7 {
                    fixture(code, marker, home, away, true);
                }
            }
        }
        for home in 0..14 {
            for away in (0..14).filter(|&away| home != away) {
                fixture(0, 2, home, away, (home, away) == (0, 1));
            }
        }
        fixture(1076, 1, 0, 7, true);
        let league = (
            name,
            Block {
                offset: 0,
                size: calendar_start as u64,
            },
        );
        let calendar = [(
            2027,
            Block {
                offset: calendar_start as u64,
                size: (bytes.len() - calendar_start) as u64,
            },
        )];
        let result = grouped_league_calendar(
            &mut Cursor::new(&bytes),
            &calendar,
            league,
            367,
            0,
            &(0..14).collect(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(result.phases, [(21, 21)]);
        assert_eq!(result.regular_phase, Some((1, 182)));
        let campaign = result.campaign.unwrap();
        assert_eq!((campaign.total.played, campaign.total.points), (7, 21));
        assert_eq!(campaign.position, Some(1));

        bytes[table + 13..table + 55].fill(0);
        bytes.truncate(bytes.len() - FIXTURE_SIZE as usize);
        bytes[calendar_start..][..4].copy_from_slice(&224_u32.to_le_bytes());
        let (fixtures, _) =
            bytes[calendar_start + 4..].as_chunks_mut::<{ FIXTURE_SIZE as usize }>();
        for row in fixtures {
            row[42] = 35;
            row[67..71].fill(255);
        }
        let patches = |bytes: &[u8], club| {
            grouped_preseason(
                &mut Cursor::new(bytes),
                &[(
                    2027,
                    Block {
                        offset: calendar[0].1.offset,
                        size: calendar[0].1.size - FIXTURE_SIZE,
                    },
                )],
                Date::parse("2027-01-03").unwrap(),
                DivisionSwapFormat::UruguayanRestructures,
                &DivisionSwapSide {
                    division: 367,
                    club,
                    stadiums: [-1; 2],
                    name,
                    block: league.1,
                    members: (0..14).collect(),
                },
                Some(99),
            )
            .unwrap()
            .map(|preseason| preseason.patches)
        };
        assert_eq!(patches(&bytes, 0).unwrap().len(), 22);
        assert_eq!(patches(&bytes, 7).unwrap().len(), 21);
        bytes[92 + 29] = 1;
        assert!(patches(&bytes, 0).is_none());
        assert_eq!(patches(&bytes, 7).unwrap().len(), 21);
        bytes[92..96].copy_from_slice(&7_i32.to_le_bytes());
        assert!(patches(&bytes, 7).is_none());
    }

    #[test]
    fn argentine_swap_validates_both_schedules_and_preserves_the_slot_metadata() {
        use std::io::Cursor;

        let name = "Primera Nacional Argentina_64.tmp";
        let state = 84 + 8 + 36 * 118 + 8 + 1440 + 8;
        let league_size = state + 16528;
        let mut bytes = vec![0; league_size];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        bytes[80] = 1;
        bytes[84..92].copy_from_slice(&[36, 0, 0, 0, 36, 0, 0, 0]);
        bytes[state + LEAGUE_YEAR_OFFSET..][..2].copy_from_slice(&2027_u16.to_le_bytes());
        bytes[state + LEAGUE_ID_OFFSET] = 64;
        for club in 0..36_i32 {
            let offset = CLUB_STATS_OFFSET as usize + club as usize * CLUB_STATS_SIZE as usize;
            bytes[offset..][..4].copy_from_slice(&club.to_le_bytes());
            bytes[offset + 114] = 1 + (club as u8 % 18) * 2;
        }
        bytes.extend(612_u32.to_le_bytes());
        for (start, tag, marker, group) in [(2306, 1055_u16, 255, 0_i32), (10558, 1056, 0, 18)] {
            let opponents = state + start + 18 * 59;
            bytes[opponents] = 1;
            for club in group..group + 18 {
                let rank = (club - group) as usize;
                let standing = state + start + rank * 59;
                bytes[standing..][..4].copy_from_slice(&club.to_le_bytes());
                bytes[standing + 4] = rank as u8;
                for (opponent, other) in (group..group + 18)
                    .filter(|&other| other != club)
                    .enumerate()
                {
                    let row = opponents + 4 + (rank * 17 + opponent) * 14;
                    bytes[row..][..4].copy_from_slice(&other.to_le_bytes());
                    let mut fixture = [0; FIXTURE_SIZE as usize];
                    fixture[0] = 64;
                    fixture[8..12].fill(255);
                    fixture[12..16].copy_from_slice(&club.to_le_bytes());
                    fixture[16..20].copy_from_slice(&other.to_le_bytes());
                    fixture[40..42].copy_from_slice(&2027_u16.to_le_bytes());
                    fixture[42] =
                        35 + ((club + other - 2 * group) % 18) as u8 + 18 * u8::from(club > other);
                    fixture[44..46].copy_from_slice(&2027_u16.to_le_bytes());
                    fixture[50..52].copy_from_slice(&tag.to_le_bytes());
                    fixture[66] = marker;
                    fixture[67..71].fill(255);
                    bytes.extend_from_slice(&fixture);
                }
            }
        }
        let side = DivisionSwapSide {
            division: 64,
            club: 0,
            stadiums: [-1; 2],
            name,
            block: Block {
                offset: 0,
                size: league_size as u64,
            },
            members: (0..36).collect(),
        };
        let verify = |data: &[u8], today| {
            grouped_preseason(
                &mut Cursor::new(data),
                &[(
                    2027,
                    Block {
                        offset: league_size as u64,
                        size: (data.len() - league_size) as u64,
                    },
                )],
                Date::parse(today).unwrap(),
                DivisionSwapFormat::ArgentineRestructures,
                &side,
                Some(99),
            )
            .unwrap()
            .map(|preseason| preseason.patches)
        };
        let patches = verify(&bytes, "2027-01-03").unwrap();
        assert_eq!(patches.len(), 19);
        let exchange = |opponent: i32, data: &[u8]| {
            let sides = [0, opponent].map(|club| DivisionSwapSide {
                division: side.division,
                club,
                stadiums: side.stadiums,
                name,
                block: side.block,
                members: side.members.clone(),
            });
            preseason_division_swap(
                &mut Cursor::new(data),
                &[(
                    2027,
                    Block {
                        offset: league_size as u64,
                        size: (data.len() - league_size) as u64,
                    },
                )],
                Date::parse("2027-01-03").unwrap(),
                &sides,
                DivisionSwapFormat::ArgentineRestructures,
                None,
            )
            .unwrap()
        };
        assert!(exchange(1, &bytes).is_none());
        let swapped = exchange(18, &bytes).unwrap();
        assert_eq!(swapped.patches.len(), 2 * (19 + 34));
        let mut played = bytes.clone();
        played[league_size + 4 + 67] = 2;
        assert!(exchange(18, &played).is_none());
        assert!(verify(&bytes, "2027-02-05").is_none());
        bytes[state + 10558 + 18 * 59 + 4] = 0;
        assert!(verify(&bytes, "2027-01-03").is_none());
    }

    #[test]
    fn groups_fixtures_by_league_and_season_and_rejects_duplicate_pairs() {
        use std::io::Cursor;

        let mut bytes = 3_u32.to_le_bytes().to_vec();
        for (season, home, away, played) in [
            (2001_u16, 10_i32, 20_i32, true),
            (2001, 20, 10, false),
            (2002, 10, 20, false),
        ] {
            let mut row = [0; FIXTURE_SIZE as usize];
            row[..4].copy_from_slice(&7_i32.to_le_bytes());
            row[12..16].copy_from_slice(&home.to_le_bytes());
            row[16..20].copy_from_slice(&away.to_le_bytes());
            row[40..42].copy_from_slice(&2002_u16.to_le_bytes());
            row[44..46].copy_from_slice(&season.to_le_bytes());
            row[50..52].copy_from_slice(&BRAZILIAN_THIRD_TIER_REGULAR.to_le_bytes());
            row[66] = 255;
            if !played {
                row[67..71].fill(255);
            }
            bytes.extend_from_slice(&row);
        }
        let block = Block {
            offset: 0,
            size: bytes.len() as u64,
        };
        let verify = |bytes: &[u8], block| {
            league_schedule(
                &mut Cursor::new(bytes),
                &[(2002, block)],
                7,
                2001,
                &BTreeSet::from([10, 20]),
                RoundRobin::Double,
                None,
            )
            .unwrap()
        };
        let schedule = verify(&bytes, block).unwrap();
        assert_eq!((schedule.played, schedule.total), (1, 2));
        let single_round = |bytes: &[u8]| {
            league_schedule(
                &mut Cursor::new(bytes),
                &[(2002, block)],
                7,
                2001,
                &BTreeSet::from([10, 20]),
                RoundRobin::Single,
                None,
            )
            .unwrap()
        };
        assert!(single_round(&bytes).is_none());
        let mut single = bytes.clone();
        single[4 + FIXTURE_SIZE as usize + 44..][..2].copy_from_slice(&2002_u16.to_le_bytes());
        let schedule = single_round(&single).unwrap();
        assert_eq!((schedule.played, schedule.total), (1, 1));
        let mut unplayed = bytes.clone();
        unplayed[4 + 67..4 + 71].fill(255);
        let schedule = verify(&unplayed, block).unwrap();
        assert!(schedule.before_opening(Date::parse("2001-12-31").unwrap()));
        assert!(!schedule.before_opening(Date::parse("2002-01-01").unwrap()));
        let mut original = unplayed[4..4 + FIXTURE_SIZE as usize].to_vec();
        original[67..71].copy_from_slice(&POSTPONED_FIXTURE);
        unplayed[..4].copy_from_slice(&4_u32.to_le_bytes());
        unplayed.extend(original);
        let rescheduled = Block {
            size: unplayed.len() as u64,
            ..block
        };
        let schedule = verify(&unplayed, rescheduled).unwrap();
        assert_eq!((schedule.played, schedule.total), (0, 2));
        assert!(!schedule.before_opening(Date::parse("2001-12-31").unwrap()));
        assert_eq!(
            verify(
                &bytes,
                Block {
                    size: block.size - 1,
                    ..block
                }
            ),
            None
        );
        let season = 4 + 2 * FIXTURE_SIZE as usize + 44;
        bytes[season..season + 2].copy_from_slice(&2001_u16.to_le_bytes());
        assert_eq!(verify(&bytes, block), None);
    }

    #[test]
    fn lists_only_swap_candidates_whose_future_fixtures_fit() {
        use std::io::Cursor;

        let fixtures = [
            (7_i32, 10_i32, 5_i16, -1_i32, 2002_u16),
            (8, 20, 6, -1, 2002),
            (8, 30, 6, -1, 2002),
            (8, 40, 6, 123, 2002),
            (8, 30, 5, -1, 2001), // This match stays with club 30.
            (9, 20, 0, -1, 2002), // This match has already passed.
        ];
        let mut bytes = (fixtures.len() as u32).to_le_bytes().to_vec();
        for (league, club, day, stadium, season) in fixtures {
            let mut row = [0; FIXTURE_SIZE as usize];
            row[..4].copy_from_slice(&league.to_le_bytes());
            row[8..12].copy_from_slice(&stadium.to_le_bytes());
            row[12..16].copy_from_slice(&club.to_le_bytes());
            row[40..42].copy_from_slice(&2002_i16.to_le_bytes());
            row[42..44].copy_from_slice(&day.to_le_bytes());
            row[44..46].copy_from_slice(&season.to_le_bytes());
            bytes.extend_from_slice(&row);
        }
        let block = Block {
            offset: 0,
            size: bytes.len() as u64,
        };
        let verify = |bytes: &[u8]| {
            compatible_swap_calendars(
                &mut Cursor::new(bytes),
                &[(2002, block)],
                Date::parse("2002-01-02").unwrap(),
                2002,
                10,
                &BTreeMap::from([(10, 7), (20, 8), (30, 8), (40, 8)]),
                DivisionSwapFormat::English,
            )
            .unwrap()
        };
        assert_eq!(verify(&bytes).into_keys().collect::<Vec<_>>(), [20]);
        // The additional match now conflicts with the calendar coming to club 10.
        let row = 4 + 5 * FIXTURE_SIZE as usize;
        bytes[row + 12..row + 16].copy_from_slice(&10_i32.to_le_bytes());
        bytes[row + 42..row + 44].copy_from_slice(&6_i16.to_le_bytes());
        assert!(verify(&bytes).is_empty());
    }

    #[test]
    fn a_single_chilean_league_cup_conflict_can_use_a_free_sunday() {
        use std::io::Cursor;

        let games = [
            (385_i32, 10_i32, 11_i32, 128_i16),
            (247, 20, 21, 120),
            (CHILEAN_LEAGUE_CUP, 12, 10, 120),
            (375, 21, 22, 125),
        ];
        let mut bytes = (games.len() as u32).to_le_bytes().to_vec();
        for (competition, home, away, ordinal) in games {
            let mut row = [0; FIXTURE_SIZE as usize];
            row[..4].copy_from_slice(&competition.to_le_bytes());
            row[8..12].fill(255);
            row[12..16].copy_from_slice(&home.to_le_bytes());
            row[16..20].copy_from_slice(&away.to_le_bytes());
            row[40..42].copy_from_slice(&2027_i16.to_le_bytes());
            row[42..44].copy_from_slice(&ordinal.to_le_bytes());
            row[44..46].copy_from_slice(&2027_u16.to_le_bytes());
            row[67..71].fill(255);
            bytes.extend(row);
        }
        let block = Block {
            offset: 0,
            size: bytes.len() as u64,
        };
        let verify = |bytes: &[u8], club, format| {
            compatible_swap_calendars(
                &mut Cursor::new(bytes),
                &[(2027, block)],
                Date::parse("2027-01-03").unwrap(),
                2027,
                club,
                &BTreeMap::from([(10, 385), (20, 247)]),
                format,
            )
            .unwrap()
        };
        for (club, other) in [(10, 20), (20, 10)] {
            let change =
                verify(&bytes, club, DivisionSwapFormat::ChileanRestructures)[&other].unwrap();
            assert_eq!((change.club, change.opponent), (10, 21));
            assert_eq!(
                (change.before.iso(), change.after.iso()),
                ("2027-05-01".into(), "2027-05-02".into())
            );
        }
        assert!(verify(&bytes, 10, DivisionSwapFormat::Brazilian).is_empty());
        let fourth_date = 4 + 3 * FIXTURE_SIZE as usize + 42;
        bytes[fourth_date..fourth_date + 2].copy_from_slice(&121_i16.to_le_bytes());
        assert!(verify(&bytes, 10, DivisionSwapFormat::ChileanRestructures).is_empty());
    }
}
