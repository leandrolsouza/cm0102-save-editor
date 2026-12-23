use super::{ClubChange, ClubOption, Date, HISTORY, Page, Patch, Session, fold_search, invalid};
use crate::{Block, Result, i32_at};
use std::collections::BTreeSet;
use std::io::{Read, Seek, SeekFrom};

#[path = "qualification.rs"]
mod qualification;
pub use qualification::{QualificationAllocation, QualificationPair};
pub(super) use qualification::{QualificationEdit, QuotaEdit};

const SIZE: usize = 79;
const BAD_CALENDAR: &str = "Calendário de partidas inválido.";
const UNAVAILABLE: &str = "A partida não está disponível para remarcação.";

pub struct CompetitionGame {
    pub key: String,
    pub season: u16,
    pub phase: String,
    pub date: String,
    pub home: ClubOption,
    pub away: ClubOption,
    pub score: Option<[u8; 2]>,
    pub editable: bool,
    pub pending: bool,
}

#[derive(Default)]
struct CheckedStandings {
    rows: Vec<CompetitionStanding>,
    conflict: Option<String>,
}

pub struct CompetitionCalendar {
    pub standings_conflict: Option<String>,
    pub start: usize,
    pub state_entries: Option<[Vec<ClubOption>; 3]>,
    pub state_pending: bool,
    pub allocations: Vec<QualificationAllocation>,
    pub uefa_repair: Option<(ClubOption, bool)>,
    pub qualification_season: Option<i16>,
    pub qualification: Vec<QualificationPair>,
    pub ranking: Vec<u8>,
    pub ranking_pending: bool,
    pub final_standings: bool,
    pub entries: Option<CupEntryOptions>,
    pub movement: Option<MovementRule>,
    pub extra_promotion: Option<[ClubOption; 3]>,
    pub extra_promotion_pending: bool,
    pub standings: Vec<CompetitionStanding>,
    pub group_labels: Option<[&'static str; 2]>,
    pub groups: Option<[Vec<ClubOption>; 2]>,
    pub phases: Vec<String>,
    pub clubs: usize,
    pub total: usize,
    pub games: Vec<CompetitionGame>,
}

pub(super) struct FixtureEdit {
    pub(super) home: i32,
    pub(super) away: i32,
    pub(super) competition: i32,
    pub(super) before: Date,
    pub(super) after: Date,
    pub(super) patches: Vec<Patch>,
}

struct Fixture {
    key: String,
    offset: u64,
    competition: i32,
    home: i32,
    away: i32,
    date: Option<Date>,
    season: u16,
    stage: u16,
    round: u16,
    tiebreak: [u8; 4],
    marker: u8,
    result: [u8; 4],
    report: i32,
}

impl Fixture {
    fn unplayed(&self) -> bool {
        self.result == [255; 4] && self.report == -1
    }

    fn phase(&self) -> String {
        format!("{} · {} / {}", self.season, self.stage, self.marker)
    }
}

fn visit_calendar(
    input: &mut (impl Read + Seek),
    files: &[(u16, Block)],
    mut visit: impl FnMut(Fixture) -> Result<()>,
) -> Result<()> {
    let mut years = BTreeSet::new();
    for &(year, block) in files {
        if block.size < 4 || block.offset.checked_add(block.size).is_none() || !years.insert(year) {
            return Err(invalid(BAD_CALENDAR));
        }
        input.seek(SeekFrom::Start(block.offset))?;
        let mut header = [0; 4];
        input.read_exact(&mut header)?;
        let count = u32::from_le_bytes(header);
        if u64::from(count)
            .checked_mul(SIZE as u64)
            .and_then(|size| size.checked_add(4))
            != Some(block.size)
        {
            return Err(invalid(BAD_CALENDAR));
        }
        for index in 0..count {
            let mut row = [0; SIZE];
            input.read_exact(&mut row)?;
            if row[67..71] == [254, 255, 255, 255] {
                continue;
            }
            let word = |i: usize| u16::from_le_bytes([row[i], row[i + 1]]);
            let date = Date::from_ordinal(word(40) as i16, word(42) as i16)
                .filter(|date| u16::try_from(date.year()) == Ok(year));
            // The validated block length bounds every row offset.
            visit(Fixture {
                key: format!("{year}_{index}"),
                offset: block.offset + 4 + u64::from(index) * SIZE as u64,
                competition: i32_at(&row, 0),
                home: i32_at(&row, 12),
                away: i32_at(&row, 16),
                date,
                season: word(44),
                stage: word(50),
                round: word(48),
                tiebreak: row[71..75].try_into().unwrap(),
                marker: row[66],
                result: row[67..71].try_into().unwrap(),
                report: i32_at(&row, 8),
            })?;
        }
    }
    Ok(())
}

impl Session {
    pub fn find_competitions(&self, query: &str, start: usize) -> Page<ClubOption> {
        let query = fold_search(query);
        let mut items: Vec<_> = self
            .club_profiles
            .divisions
            .values()
            .filter(|entry| fold_search(&entry.label).contains(&query))
            .collect();
        items.sort_by_cached_key(|entry| fold_search(&entry.label));
        Page {
            total: items.len(),
            items: items.into_iter().skip(start).take(20).cloned().collect(),
        }
    }

    pub(super) fn group_labels(id: i32) -> Option<[&'static str; 2]> {
        match id {
            63 => Some(["1085 / 1093", "1086 / 1094"]),
            64 | 106 => Some(["1055", "1056"]),
            _ => None,
        }
    }

    pub(super) fn competition_groups(&mut self, id: i32) -> Result<Option<[Vec<ClubOption>; 2]>> {
        let profiles = &self.club_profiles;
        if Self::group_labels(id).is_none()
            || profiles.division_swap.is_some()
            || profiles.state_swap.is_some()
            || !profiles.fixture_edits.is_empty()
        {
            return Ok(None);
        }
        let Some(today) = self.current_date else {
            return Ok(None);
        };
        let Some((club, format)) = self
            .clubs
            .iter()
            .filter(|c| c.division == id)
            .find_map(|c| {
                profiles
                    .division_swap_tier(c)
                    .map(|(format, _)| (c, format))
            })
        else {
            return Ok(None);
        };
        let Some((name, block)) = profiles.league_file(id) else {
            return Ok(None);
        };
        let side = super::DivisionSwapSide {
            name,
            block: *block,
            club: club.id,
            division: id,
            stadiums: club.stadiums,
            members: self
                .clubs
                .iter()
                .filter(|c| c.indexed && c.division == id)
                .map(|c| c.id)
                .collect(),
        };
        let Some(preseason) = super::grouped_preseason(
            &mut self.source,
            &profiles.fixture_files,
            today,
            format,
            &side,
            None,
        )?
        else {
            return Ok(None);
        };
        let Some(groups) = preseason.swap_groups(id) else {
            return Ok(None);
        };
        let choices = groups.map(|group| {
            let mut entries: Vec<_> = group
                .iter()
                .copied()
                .filter(|id| preseason.eligible.contains(id))
                .filter_map(|id| self.club(id))
                .filter(|c| profiles.division_swap_tier(c).is_some())
                .map(|c| ClubOption {
                    id: c.id,
                    label: c.name.clone(),
                    detail: None,
                })
                .collect();
            entries.sort_by_cached_key(|entry| fold_search(&entry.label));
            entries
        });
        Ok(choices
            .iter()
            .all(|group| !group.is_empty())
            .then_some(choices))
    }

    pub fn competition_calendar(
        &mut self,
        id: i32,
        phase: Option<&str>,
        future: bool,
        start: usize,
    ) -> Result<CompetitionCalendar> {
        self.filtered_competition_calendar(id, phase, future, start, "", None)
    }

    pub fn competition_edit_target(&self, club: i32, field: &str) -> Result<ClubOption> {
        let profiles = &self.club_profiles;
        let id = match field {
            "points_deduction" => profiles
                .deduction_edits
                .get(&club)
                .map(|edit| edit.competition),
            super::STATE_SWAP => profiles.state_swap.as_ref().and_then(|batch| {
                batch
                    .changes
                    .iter()
                    .find(|change| change.0 == club)
                    .map(|change| change.2)
            }),
            _ => field
                .strip_prefix("fixture_date_")
                .and_then(|key| profiles.fixture_edits.get(key))
                .filter(|edit| edit.home == club)
                .map(|edit| edit.competition),
        };
        id.and_then(|id| profiles.divisions.get(&id))
            .cloned()
            .ok_or_else(|| invalid(BAD_CALENDAR))
    }

    pub fn filtered_competition_calendar(
        &mut self,
        id: i32,
        phase: Option<&str>,
        future: bool,
        start: usize,
        club_query: &str,
        fixture_key: Option<&str>,
    ) -> Result<CompetitionCalendar> {
        let club_query = fold_search(club_query.trim());
        if !self.club_profiles.divisions.contains_key(&id) {
            return Err(invalid(BAD_CALENDAR));
        }
        let entries = self.cup_entries(id)?;
        let mut selected_season = None;
        let mut phases = BTreeSet::new();
        let mut clubs = BTreeSet::new();
        let mut rows = Vec::new();
        let profiles = &self.club_profiles;
        let today = self.current_date;
        visit_calendar(&mut self.source, &profiles.fixture_files, |fixture| {
            if fixture.competition != id {
                return Ok(());
            }
            let Some(original) = fixture.date else {
                return Ok(());
            };
            let pending = profiles.fixture_edits.get(&fixture.key);
            let date = pending.map_or(original, |edit| edit.after);
            let group = fixture.phase();
            phases.insert(group.clone());
            if phase.is_some_and(|filter| filter != group) {
                return Ok(());
            }
            selected_season = Some(fixture.season);
            let replacement = profiles.cup_edits.get(&id).filter(|e| e.key == fixture.key);
            let mut pair = replacement.map_or([fixture.home, fixture.away], |e| e.selected);
            if let Some(swap) = &profiles.division_swap {
                for (index, team) in pair.iter_mut().enumerate() {
                    let field = fixture.offset + 12 + index as u64 * 4;
                    if let Some(change) = swap
                        .patches
                        .iter()
                        .find(|patch| patch.offset == field && patch.after.len() == 4)
                    {
                        *team = i32_at(&change.after, 0);
                    }
                }
            }
            if pair[0] == pair[1] || pair.iter().any(|team| !self.club_lookup.contains_key(team)) {
                return Ok(());
            }
            clubs.extend(pair);
            if !club_query.is_empty()
                && !pair.iter().any(|team| {
                    self.clubs[self.club_lookup[team]]
                        .search
                        .contains(&club_query)
                })
            {
                return Ok(());
            }
            if future && !(fixture.unplayed() && today.is_some_and(|now| date > now)) {
                return Ok(());
            }
            rows.push((
                date,
                fixture,
                pair,
                pending.is_some() || replacement.is_some(),
            ));
            Ok(())
        })?;
        rows.sort_by_key(|(date, fixture, ..)| (*date, fixture.offset));
        let total = rows.len();
        let start = fixture_key
            .and_then(|key| rows.iter().position(|(_, game, ..)| game.key == key))
            .map_or(start, |index| index / 20 * 20);
        let games = rows
            .into_iter()
            .skip(start)
            .take(20)
            .map(|(date, fixture, pair, pending)| {
                let [home, away] = pair.map(|id| ClubOption {
                    id,
                    label: self.clubs[self.club_lookup[&id]].name.clone(),
                    detail: None,
                });
                let editable = (!profiles.linked_final(id)
                    || entries
                        .as_ref()
                        .is_some_and(|cup| cup.key == fixture.key && !cup.pending))
                    && profiles.division_swap.is_none()
                    && profiles.state_swap.is_none()
                    && fixture.unplayed()
                    && today.is_some_and(|now| date > now);
                CompetitionGame {
                    season: fixture.season,
                    phase: fixture.phase(),
                    date: date.iso(),
                    home,
                    away,
                    score: (fixture.result[0] < 254 && fixture.result[1] < 254)
                        .then(|| [fixture.result[0], fixture.result[1]]),
                    key: fixture.key,
                    editable,
                    pending,
                }
            })
            .collect();
        // A fixture page may refer to a previous season. Never offer the
        // current season's editing controls beside a historical phase.
        let current = phase.is_none()
            || selected_season.is_some_and(|year| {
                profiles
                    .domestic_divisions
                    .get(&id)
                    .and_then(|&nation| profiles.save_version?.division_format(nation))
                    .zip(today)
                    .is_some_and(|(format, date)| year == format.season_year(date))
            });
        let mut checked = if current {
            self.check_standings(id, false)?
        } else {
            CheckedStandings::default()
        };
        // Display the completed English top flight without enabling regular-season edits.
        let editable_count = checked.rows.len();
        if current && id == 7 && editable_count == 0 && checked.conflict.is_none() {
            checked = self.check_standings(id, true)?;
        }
        let CheckedStandings {
            rows: standings,
            conflict: standings_conflict,
        } = checked;
        let mut ranking = self
            .verified_ranking(id, standings.len())?
            .map(|(_, keys)| keys)
            .unwrap_or_default();
        let staged = self
            .club_profiles
            .ranking_edits
            .get(&id)
            .filter(|_| !ranking.is_empty());
        if let Some(edit) = staged {
            ranking.clone_from(&edit.order);
        }
        let ranking_pending = staged.is_some();
        let qualification = if id == qualification::UEFA_CUP && phase.is_none() {
            self.qualification_pairs()?
        } else {
            Default::default()
        };
        Ok(CompetitionCalendar {
            start,
            state_entries: if phase.is_none() {
                self.state_entries(id)
            } else {
                None
            },
            state_pending: self.club_profiles.state_swap.is_some(),
            uefa_repair: qualification
                .repair
                .map(|(club, _)| (club, self.club_profiles.uefa_repair.is_some())),
            qualification_season: qualification.season,
            qualification: qualification.pairs,
            allocations: qualification.allocations,
            ranking,
            ranking_pending,
            final_standings: editable_count == 0 && !standings.is_empty(),
            entries: entries.filter(|cup| {
                !self.club_profiles.fixture_edits.contains_key(&cup.key)
                    && phase.is_none_or(|_| selected_season == u16::try_from(cup.date.year()).ok())
            }),
            movement: self.movement_rule(id, editable_count)?,
            extra_promotion: if current
                && (7..=9).contains(&id)
                && editable_count == 0
                && standings_conflict.is_none()
            {
                self.extra_promotion_plan(id)?.map(|plan| plan.clubs)
            } else {
                None
            },
            standings_conflict,
            extra_promotion_pending: self.club_profiles.extra_promotions.contains_key(&id),
            group_labels: Self::group_labels(id),
            groups: if current {
                self.competition_groups(id)?
            } else {
                None
            },
            standings,
            phases: phases.into_iter().collect(),
            clubs: clubs.len(),
            total,
            games,
        })
    }

    pub fn stage_fixture_date(
        &mut self,
        competition: i32,
        key: &str,
        home: i32,
        away: i32,
        target: &str,
    ) -> Result<()> {
        let after = Date::parse(target)?;
        let linked = if self.club_profiles.linked_final(competition) {
            let cup = self
                .cup_entries(competition)?
                .filter(|cup| cup.key == key && !cup.pending)
                .ok_or_else(|| invalid(UNAVAILABLE))?;
            Some(cup.date_offset)
        } else {
            None
        };
        let today = self.current_date.ok_or_else(|| invalid(UNAVAILABLE))?;
        let profiles = &mut self.club_profiles;
        if profiles.division_swap.is_some()
            || profiles.state_swap.is_some()
            || !profiles.divisions.contains_key(&competition)
            || home == away
            || ![home, away]
                .iter()
                .all(|id| self.club_lookup.contains_key(id))
        {
            return Err(invalid(UNAVAILABLE));
        }
        let mut selected = None;
        let mut conflict = profiles.cup_edits.values().any(|edit| {
            edit.date == after && edit.selected.iter().any(|id| [home, away].contains(id))
        });
        visit_calendar(&mut self.source, &profiles.fixture_files, |fixture| {
            if fixture.key == key {
                if (fixture.competition, fixture.home, fixture.away) != (competition, home, away)
                    || !fixture.unplayed()
                    || fixture.date.is_none_or(|day| day <= today)
                {
                    return Err(invalid(UNAVAILABLE));
                }
                selected = Some(fixture);
            } else if [fixture.home, fixture.away]
                .iter()
                .any(|id| [home, away].contains(id))
            {
                // Reserve both dates so undoing one change cannot create a clash.
                conflict |= fixture.date == Some(after)
                    || profiles
                        .fixture_edits
                        .get(&fixture.key)
                        .is_some_and(|edit| edit.after == after);
            }
            Ok(())
        })?;
        let fixture = selected.ok_or_else(|| invalid(UNAVAILABLE))?;
        let before = fixture.date.ok_or_else(|| invalid(UNAVAILABLE))?;
        if before == after {
            profiles.fixture_edits.remove(key);
            return Ok(());
        }
        if after <= today || before.year() != after.year() {
            return Err(invalid("Escolha uma data futura no mesmo ano da partida."));
        }
        if conflict {
            return Err(invalid("Um dos clubes já tem uma partida nessa data."));
        }
        let ordinal = |date: Date| {
            let bytes = date.encode();
            [bytes[0], bytes[1]]
        };
        let mut patches = vec![Patch::bytes(
            fixture.offset + 42,
            ordinal(before),
            ordinal(after),
        )];
        if let Some(offset) = linked {
            patches.push(Patch::bytes(offset, ordinal(before), ordinal(after)));
        }
        profiles.fixture_edits.insert(
            key.to_owned(),
            FixtureEdit {
                home,
                away,
                competition,
                before,
                after,
                patches,
            },
        );
        Ok(())
    }

    pub(super) fn fixture_changes(&self) -> impl Iterator<Item = ClubChange> + '_ {
        self.club_profiles.fixture_edits.iter().map(|(key, edit)| {
            let home = &self.clubs[self.club_lookup[&edit.home]];
            let away = &self.clubs[self.club_lookup[&edit.away]];
            let competition = &self.club_profiles.divisions[&edit.competition].label;
            ClubChange {
                id: home.id,
                name: home.name.clone(),
                field: format!("fixture_date_{key}").into(),
                label: "Data da partida".into(),
                section: HISTORY,
                before: edit.before.iso(),
                after: edit.after.iso(),
                ground_id: None,
                ground_name: None,
                ground_clubs: vec![],
                honour_id: None,
                honour_competition: Some(format!("{competition} · {} × {}", home.name, away.name)),
                staff_renewal_batch: None,
                rival_batch: None,
                honour_clubs: vec![],
            }
        })
    }
}

pub struct CompetitionStanding {
    pub id: i32,
    pub name: String,
    pub position: u16,
    pub played: u8,
    pub won: u8,
    pub drawn: u8,
    pub lost: u8,
    pub goals_for: u16,
    pub goals_against: u16,
    pub points: i16,
    pub saved_points: i16,
    pub deduction: i16,
    pub pending: bool,
    original: i16,
    away: i16,
    offset: u64,
}

pub(super) struct DeductionEdit {
    pub(super) competition: i32,
    pub(super) patches: [Patch; 2],
    pub(super) total: i16,
    pub(super) away: i16,
    previous: i16,
    deduction: i16,
}

impl Session {
    fn competition_standings(&mut self, competition: i32) -> Result<Vec<CompetitionStanding>> {
        Ok(self.check_standings(competition, false)?.rows)
    }

    fn check_standings(&mut self, competition: i32, finished: bool) -> Result<CheckedStandings> {
        let profiles = &self.club_profiles;
        let Some(version) = profiles.save_version else {
            return Ok(CheckedStandings::default());
        };
        let Some(today) = self.current_date else {
            return Ok(CheckedStandings::default());
        };
        let Some(format) = profiles
            .domestic_divisions
            .get(&competition)
            .and_then(|&nation| version.division_format(nation))
        else {
            return Ok(CheckedStandings::default());
        };
        let Some(&(_, name, count)) = format
            .divisions()
            .iter()
            .find(|entry| entry.0 == competition)
        else {
            return Ok(CheckedStandings::default());
        };
        if format.uses_groups(competition)
            || profiles.league_file(competition).is_none_or(|(file, _)| {
                file != name && format.localized_name(competition) != Some(file.as_str())
            })
            || profiles.division_swap.as_ref().is_some_and(|swap| {
                swap.clubs.iter().any(|&club| {
                    self.club(club)
                        .is_some_and(|club| club.division == competition)
                })
            })
        {
            return Ok(CheckedStandings::default());
        }
        let Some((table, members)) =
            profiles.league_members(&mut self.source, &self.clubs, competition)?
        else {
            return Ok(CheckedStandings::default());
        };
        if members.len() != count || table.year != format.season_year(today) {
            return Ok(CheckedStandings::default());
        }
        let Some(results) = table.regular_results(
            &mut self.source,
            &profiles.fixture_files,
            competition,
            &members,
            finished,
        )?
        else {
            return Ok(CheckedStandings::default());
        };
        let mut rows = Vec::new();
        for id in members {
            let Some(record) = table.club_standing(&mut self.source, id)? else {
                return Ok(CheckedStandings::default());
            };
            let Some(position) = record.position else {
                return Ok(CheckedStandings::default());
            };
            let Some(offset) = table.standing_offset(position) else {
                return Ok(CheckedStandings::default());
            };
            let total = record.total;
            // Compare the two venue records independently, before applying any deduction.
            let [mut home, mut away] = results.get(&id).copied().unwrap_or_default();
            home.points = record.home.points;
            away.points = record.away.points;
            if home != record.home || away != record.away {
                return Ok(CheckedStandings {
                    rows: vec![],
                    conflict: Some(self.clubs[self.club_lookup[&id]].name.clone()),
                });
            }
            let earned = |record: crate::club_calendar::ClubStanding| {
                i16::from(record.won) * 3 + i16::from(record.drawn)
            };
            let Some(original) = earned(total).checked_sub(total.points) else {
                return Ok(CheckedStandings::default());
            };
            if record.home.points != earned(record.home)
                || original < 0
                || earned(record.away).checked_sub(record.away.points) != Some(original)
            {
                return Ok(CheckedStandings::default());
            }
            let pending = profiles.deduction_edits.get(&id);
            rows.push(CompetitionStanding {
                id,
                name: self.clubs[self.club_lookup[&id]].name.clone(),
                position,
                played: total.played,
                won: total.won,
                drawn: total.drawn,
                lost: total.lost,
                goals_for: total.goals_for,
                goals_against: total.goals_against,
                saved_points: total.points,
                points: pending.map_or(total.points, |edit| edit.total),
                deduction: pending.map_or(original, |edit| edit.deduction),
                pending: pending.is_some(),
                original,
                away: record.away.points,
                offset,
            });
        }
        rows.sort_by_key(|row| row.position);
        Ok(CheckedStandings {
            rows,
            conflict: None,
        })
    }

    pub fn stage_points_deduction(
        &mut self,
        competition: i32,
        club: i32,
        deduction: i16,
    ) -> Result<()> {
        if deduction < 0 {
            return Err(invalid("O desconto de pontos não pode ser negativo."));
        }
        let row = self
            .competition_standings(competition)?
            .into_iter()
            .find(|row| row.id == club)
            .ok_or_else(|| invalid("A classificação não permite alterar o desconto de pontos."))?;
        if deduction == row.original {
            self.club_profiles.deduction_edits.remove(&club);
            return Ok(());
        }
        let earned = i16::from(row.won) * 3 + i16::from(row.drawn);
        let total = earned - deduction;
        let away = row.away + row.original - deduction;
        let patch = |relative: u64, before: i16, after: i16| {
            Patch::bytes(
                row.offset + relative,
                before.to_le_bytes(),
                after.to_le_bytes(),
            )
        };
        let patches = [
            patch(25, earned - row.original, total),
            patch(53, row.away, away),
        ];
        self.club_profiles.deduction_edits.insert(
            club,
            DeductionEdit {
                competition,
                patches,
                total,
                away,
                previous: row.original,
                deduction,
            },
        );
        Ok(())
    }

    pub(super) fn deduction_changes(&self) -> impl Iterator<Item = ClubChange> + '_ {
        self.club_profiles
            .deduction_edits
            .iter()
            .map(|(&id, edit)| ClubChange {
                id,
                name: self.clubs[self.club_lookup[&id]].name.clone(),
                field: "points_deduction".into(),
                label: "Desconto de pontos".into(),
                section: HISTORY,
                before: edit.previous.to_string(),
                after: edit.deduction.to_string(),
                ground_id: None,
                ground_name: None,
                ground_clubs: vec![],
                honour_id: None,
                honour_competition: Some(
                    self.club_profiles.divisions[&edit.competition]
                        .label
                        .clone(),
                ),
                staff_renewal_batch: None,
                rival_batch: None,
                honour_clubs: vec![],
            })
    }
}

// The projection assumes one playoff winner. CM 3.9.68 can keep its original
// playoff bracket despite a different cutoff in the league header.
pub struct MovementRule {
    pub upper: i32,
    pub upper_name: String,
    pub lower_name: String,
    pub upper_size: usize,
    pub direct: u8,
    pub playoff: u8,
    pub restore_only: Option<u8>,
    pub pending: bool,
    original: u8,
    relegation_offset: u64,
    promotion_offset: u64,
}

pub(super) struct MovementEdit {
    pub(super) patches: [Patch; 2],
    preview_only: bool,
    before: u8,
    after: u8,
}

impl Session {
    fn movement_rule(
        &mut self,
        upper: i32,
        verified_upper_count: usize,
    ) -> Result<Option<MovementRule>> {
        use super::DivisionSwapFormat;
        if !(7..=9).contains(&upper) {
            return Ok(None);
        }
        let Some(format) = self
            .club_profiles
            .save_version
            .and_then(|v| v.division_format(61))
        else {
            return Ok(None);
        };
        let lower = upper + 1;
        let playoff = if lower == 8 && format == DivisionSwapFormat::EnglishRestructures {
            6
        } else {
            4
        };
        let upper_size = if upper == 7 { 20 } else { 24 };
        if upper_size != verified_upper_count {
            return Ok(None);
        }
        let Some(year) = self.current_date.map(|d| format.season_year(d)) else {
            return Ok(None);
        };
        let mut headers = Vec::new();
        for (id, count) in [(upper, upper_size), (lower, 24)] {
            if self.club_profiles.domestic_divisions.get(&id) != Some(&61)
                || (id == lower && self.competition_standings(id)?.len() != count)
            {
                return Ok(None);
            }
            let Some((name, block)) = self.club_profiles.league_file(id) else {
                return Ok(None);
            };
            let Some(header) = crate::club_calendar::movement_header(
                &mut self.source,
                *block,
                name,
                id,
                count as u8,
                year,
                format,
            )?
            else {
                return Ok(None);
            };
            headers.push(header);
        }
        let (top_offset, top) = headers[0];
        let (promotion_offset, bottom) = headers[1];
        let original = bottom[0];
        if !(1..=4).contains(&original) || bottom[1] != playoff || top[3] != original + 1 {
            return Ok(None);
        }
        let edit = self.club_profiles.movement_edits.get(&upper);
        Ok(Some(MovementRule {
            upper,
            upper_size,
            playoff,
            restore_only: if format == DivisionSwapFormat::English {
                english_places(lower).map(|(n, _)| n as u8)
            } else {
                None
            },
            original,
            upper_name: self.club_profiles.divisions[&upper].label.clone(),
            lower_name: self.club_profiles.divisions[&lower].label.clone(),
            pending: edit.is_some(),
            direct: edit.map_or(original, |e| e.after),
            relegation_offset: top_offset + 3,
            promotion_offset,
        }))
    }

    pub fn stage_league_movement(&mut self, upper: i32, direct: u8) -> Result<()> {
        if !(1..=4).contains(&direct) {
            return Err(invalid("Escolha de uma a quatro vagas de acesso direto."));
        }
        let count = self.competition_standings(upper)?.len();
        let rule = self.movement_rule(upper, count)?.ok_or_else(|| {
            invalid("As divisões não permitem alterar as vagas de acesso e rebaixamento.")
        })?;
        let before = rule.original;
        if direct == before {
            self.club_profiles.movement_edits.remove(&upper);
        } else {
            let patches = [
                Patch::bytes(rule.relegation_offset, [before + 1], [direct + 1]),
                Patch::bytes(rule.promotion_offset, [before], [direct]),
            ];
            self.club_profiles.movement_edits.insert(
                upper,
                MovementEdit {
                    patches,
                    preview_only: rule.restore_only.is_some_and(|n| direct != n),
                    before,
                    after: direct,
                },
            );
        }
        Ok(())
    }

    pub(crate) fn validate_movement_export(&self) -> Result<()> {
        if self
            .club_profiles
            .movement_edits
            .values()
            .any(|e| e.preview_only)
        {
            return Err(invalid(
                "O CM 3.9.68 pode rebaixar os clubes errados. Desfaça a simulação de acesso antes de exportar.",
            ));
        }
        Ok(())
    }

    pub(super) fn movement_changes(&self) -> impl Iterator<Item = ClubChange> + '_ {
        self.club_profiles
            .movement_edits
            .iter()
            .map(|(&upper, edit)| {
                let label = |id| self.club_profiles.divisions[&id].label.clone();
                let value = |direct: u8| format!("{} ↓ · {} ↑ + 1", direct + 1, direct);
                ClubChange {
                    // Reserve negative review IDs for league pairs, outside the club directory.
                    id: -upper,
                    name: label(upper),
                    field: if edit.preview_only {
                        "league_movement_preview"
                    } else {
                        "league_movement"
                    }
                    .into(),
                    label: "Rebaixamento e acesso".into(),
                    section: HISTORY,
                    before: value(edit.before),
                    after: value(edit.after),
                    ground_id: None,
                    ground_name: None,
                    ground_clubs: vec![],
                    honour_id: None,
                    honour_competition: Some(label(upper + 1)),
                    honour_clubs: vec![],
                    staff_renewal_batch: None,
                    rival_batch: None,
                }
            })
    }
}

// Only single-match cups with a verified, fixed two-entry table.
impl super::ClubProfiles {
    fn linked_final(&self, id: i32) -> bool {
        matches!(id, 329 | 353)
            || self
                .league_files
                .get(&id)
                .is_some_and(|files| files.iter().any(|(_, block)| block.size == 1781))
            || matches!(
                (self.save_version, id),
                (Some(super::ClubSaveVersion::Official), 325)
                    | (
                        Some(super::ClubSaveVersion::Restructures),
                        91 | 96 | 99 | 205 | 243 | 270 | 312 | 428
                    )
            )
    }
}

pub struct CupEntryOptions {
    pub selected: [i32; 2],
    pub options: [Vec<ClubOption>; 2],
    pub pending: bool,
    original: [i32; 2],
    slots: [u64; 2],
    game: u64,
    date: Date,
    date_offset: u64,
    key: String,
}
pub(super) struct CupEdit {
    pub(super) patches: Vec<Patch>,
    pub(super) selected: [i32; 2],
    original: [i32; 2],
    date: Date,
    key: String,
}
impl Session {
    fn cup_entries(&mut self, id: i32) -> Result<Option<CupEntryOptions>> {
        let profiles = &self.club_profiles;
        if !profiles.linked_final(id)
            || profiles.save_version.is_none()
            || profiles.division_swap.is_some()
            || profiles.state_swap.is_some()
        {
            return Ok(None);
        }
        use super::ClubSaveVersion::{Official, Restructures};
        let domestic = match (profiles.save_version, id) {
            (Some(_), 353) => Some(61),
            (Some(_), 329) | (Some(Official), 325) | (Some(Restructures), 205) => None,
            (Some(Restructures), 91) => Some(74),
            (Some(Restructures), 96) => Some(70),
            (Some(Restructures), 99) => Some(150),
            (Some(Restructures), 243) => Some(8),
            (Some(Restructures), 270) => Some(27),
            (Some(Restructures), 312) => Some(201),
            _ => return Ok(None),
        };
        let Some(today) = self.current_date else {
            return Ok(None);
        };
        let Some([(name, block)]) = profiles.league_files.get(&id).map(Vec::as_slice) else {
            return Ok(None);
        };
        if block.size != 1781 || block.offset.checked_add(block.size).is_none() {
            return Ok(None);
        }
        let mut b = [0; 1781];
        self.source.seek(SeekFrom::Start(block.offset))?;
        self.source.read_exact(&mut b)?;
        let word = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        if crate::latin1(&b[..80]) != *name
            || i32_at(&b, 80) != 1
            || b[84..108].iter().any(|&v| v != 0)
            || word(1570) != 1
            || word(1572) != 2
            || i32_at(&b, 1595) != id
            || i32_at(&b, 1627) != 2
            || !matches!((word(1715), word(1717)), (0, 1) | (1, 0))
        {
            return Ok(None);
        }
        let year = word(1574);
        let Some(date) = Date::from_ordinal(year as i16, word(1602) as i16).filter(|d| *d > today)
        else {
            return Ok(None);
        };
        let indices = [word(1715), word(1717)].map(|index| 1703 + usize::from(index) * 6);
        let original = indices.map(|i| i32_at(&b, i));
        if original[0] == original[1]
            || original.iter().any(|&club| {
                self.club(club).is_none_or(|c| {
                    !c.indexed
                        || c.division < 0
                        || c.nation < 0
                        || domestic.is_some_and(|nation| c.nation != nation)
                })
            })
        {
            return Ok(None);
        }
        let mut busy = BTreeSet::new();
        let mut game = None;
        let mut ambiguous = false;
        visit_calendar(&mut self.source, &profiles.fixture_files, |row| {
            if row.competition == id && row.season == year {
                ambiguous |= game.is_some()
                    || row.date != Some(date)
                    || !row.unplayed()
                    || row.stage != 0
                    || row.marker != 255
                    || [row.home, row.away] != original;
                game = Some(row);
            } else if row.date == Some(date)
                || profiles
                    .fixture_edits
                    .get(&row.key)
                    .is_some_and(|edit| edit.after == date)
            {
                busy.extend([row.home, row.away]);
            }
            Ok(())
        })?;
        let Some(game) = game.filter(|_| !ambiguous) else {
            return Ok(None);
        };

        for (&other, edit) in &profiles.cup_edits {
            if other != id && edit.date == date {
                busy.extend(edit.selected);
            }
        }
        let options = original.map(|team| {
            let incumbent = &self.clubs[self.club_lookup[&team]];
            let mut pool: Vec<_> = self
                .clubs
                .iter()
                .filter(|club| {
                    club.indexed
                        && club.nation == incumbent.nation
                        && club.division == incumbent.division
                        && !busy.contains(&club.id)
                        && (club.id == team || !original.contains(&club.id))
                })
                .take(51)
                .map(|club| ClubOption {
                    id: club.id,
                    label: club.name.clone(),
                    detail: None,
                })
                .collect();
            pool.sort_by_cached_key(|club| fold_search(&club.label));
            pool
        });
        if options
            .iter()
            .zip(original)
            .any(|(pool, id)| pool.len() > 50 || !pool.iter().any(|c| c.id == id))
        {
            return Ok(None);
        }
        let edit = profiles.cup_edits.get(&id);
        Ok(Some(CupEntryOptions {
            options,
            selected: edit.map_or(original, |e| e.selected),
            pending: edit.is_some(),
            original,
            date,
            key: game.key,
            slots: indices.map(|i| block.offset + i as u64),
            game: game.offset,
            date_offset: block.offset + 1602,
        }))
    }

    pub fn stage_cup_entries(&mut self, competition: i32, selected: [i32; 2]) -> Result<()> {
        let cup = self
            .cup_entries(competition)?
            .ok_or_else(|| invalid("A final não permite substituir participantes."))?;
        if self.club_profiles.fixture_edits.contains_key(&cup.key)
            || selected[0] == selected[1]
            || cup
                .options
                .iter()
                .zip(selected)
                .any(|(pool, id)| !pool.iter().any(|item| item.id == id))
        {
            return Err(invalid(
                "Escolha dois clubes distintos e disponíveis para a final.",
            ));
        }
        if cup.original == selected {
            self.club_profiles.cup_edits.remove(&competition);
            return Ok(());
        }
        let mut patches = Vec::new();
        for (i, &after) in selected.iter().enumerate() {
            let before = cup.original[i];
            if before != after {
                for offset in [cup.slots[i], cup.game + 12 + i as u64 * 4] {
                    patches.push(Patch::bytes(
                        offset,
                        before.to_le_bytes(),
                        after.to_le_bytes(),
                    ));
                }
            }
        }
        self.club_profiles.cup_edits.insert(
            competition,
            CupEdit {
                patches,
                selected,
                original: cup.original,
                date: cup.date,
                key: cup.key,
            },
        );
        Ok(())
    }

    pub(super) fn cup_changes(&self) -> impl Iterator<Item = ClubChange> + '_ {
        self.club_profiles.cup_edits.iter().map(|(&id, edit)| {
            let pair = |clubs: [i32; 2]| {
                clubs
                    .map(|club| self.clubs[self.club_lookup[&club]].name.clone())
                    .join(" × ")
            };
            ClubChange {
                id: -id,
                name: self.club_profiles.divisions[&id].label.clone(),
                field: "cup_entries".into(),
                label: "Participantes da final".into(),
                section: HISTORY,
                before: pair(edit.original),
                after: pair(edit.selected),
                ground_id: None,
                ground_name: None,
                ground_clubs: vec![],
                honour_id: None,
                honour_competition: Some(edit.date.iso()),
                honour_clubs: vec![],
                staff_renewal_batch: None,
                rival_batch: None,
            }
        })
    }
}

pub(super) struct RankingEdit {
    pub(super) patches: Vec<Patch>,
    original: Vec<u8>,
    order: Vec<u8>,
}

impl Session {
    fn verified_ranking(&mut self, id: i32, count: usize) -> Result<Option<(u64, Vec<u8>)>> {
        if count < 2 || id <= 0 {
            return Ok(None);
        }
        let Some((name, block)) = self.club_profiles.league_file(id) else {
            return Ok(None);
        };
        crate::club_calendar::ranking_header(&mut self.source, *block, name, id, count)
    }

    pub fn stage_league_ranking(&mut self, competition: i32, order: Vec<u8>) -> Result<()> {
        let count = self.competition_standings(competition)?.len();
        let (offset, original) = self
            .verified_ranking(competition, count)?
            .ok_or_else(|| invalid("A liga não permite alterar os critérios de desempate."))?;
        if order.len() != original.len() || original.iter().any(|key| !order.contains(key)) {
            return Err(invalid(
                "Use cada critério de desempate disponível uma única vez.",
            ));
        }
        if original == order {
            self.club_profiles.ranking_edits.remove(&competition);
            return Ok(());
        }
        let patches = original
            .iter()
            .zip(&order)
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, (&a, &b))| Patch::bytes(offset + i as u64, [a], [b]))
            .collect();
        self.club_profiles.ranking_edits.insert(
            competition,
            RankingEdit {
                patches,
                original,
                order,
            },
        );
        Ok(())
    }

    pub(super) fn ranking_changes(&self) -> impl Iterator<Item = ClubChange> + '_ {
        self.club_profiles.ranking_edits.iter().map(|(&id, edit)| {
            let labels = |keys: &[u8]| {
                keys.iter()
                    .map(|key| match key {
                        1 => "Saldo de gols",
                        2 => "Gols marcados",
                        3 => "Vitórias",
                        _ => unreachable!(),
                    })
                    .collect::<Vec<_>>()
                    .join(" → ")
            };
            ClubChange {
                id: -id,
                name: self.club_profiles.divisions[&id].label.clone(),
                field: "league_ranking".into(),
                label: "Critérios de desempate".into(),
                section: HISTORY,
                before: labels(&edit.original),
                after: labels(&edit.order),
                ground_id: None,
                ground_name: None,
                ground_clubs: vec![],
                honour_id: None,
                honour_competition: None,
                honour_clubs: vec![],
                staff_renewal_batch: None,
                rival_batch: None,
            }
        })
    }
}

pub struct LeagueImpact {
    pub name: String,
    pub standings: Vec<CompetitionStanding>,
    pub ranking: [Vec<u8>; 2],
    pub promotion: Option<[u8; 2]>,
    pub playoffs: Option<u8>,
    pub relegation: Option<[u8; 2]>,
}

impl Session {
    // One table per changed league, including both sides of a movement rule.
    pub fn league_impacts(&mut self) -> Result<Vec<LeagueImpact>> {
        let profiles = &self.club_profiles;
        let ids: BTreeSet<_> = profiles
            .deduction_edits
            .values()
            .map(|e| e.competition)
            .chain(profiles.ranking_edits.keys().copied())
            .chain(
                profiles
                    .movement_edits
                    .keys()
                    .flat_map(|&upper| [upper, upper + 1]),
            )
            .collect();
        let mut rules = std::collections::BTreeMap::new();
        for upper in 7..=9 {
            if ids.contains(&upper) || ids.contains(&(upper + 1)) {
                let count = self.competition_standings(upper)?.len();
                if let Some(rule) = self.movement_rule(upper, count)? {
                    rules.insert(upper, rule);
                } else if self.club_profiles.movement_edits.contains_key(&upper) {
                    return Err(invalid(BAD_CALENDAR));
                }
            }
        }
        let mut impacts = Vec::new();
        for id in ids {
            let standings = self.competition_standings(id)?;
            if standings.is_empty() {
                return Err(invalid(BAD_CALENDAR));
            }
            let ranking = if let Some(edit) = self.club_profiles.ranking_edits.get(&id) {
                [edit.original.clone(), edit.order.clone()]
            } else {
                let keys = self
                    .verified_ranking(id, standings.len())?
                    .map(|(_, keys)| keys)
                    .unwrap_or_default();
                [keys.clone(), keys]
            };
            let above = rules.get(&(id - 1));
            impacts.push(LeagueImpact {
                name: self.club_profiles.divisions[&id].label.clone(),
                standings,
                ranking,
                promotion: above.map(|r| [r.original, r.direct]),
                playoffs: above.map(|r| r.playoff),
                relegation: rules.get(&id).map(|r| [r.original + 1, r.direct + 1]),
            });
        }
        Ok(impacts)
    }
}

// A completed English season uses row flags, not the projected playoff cutoff.
// Only change the extra pair. Keep the actual playoff winner and every score.
pub(super) struct ExtraPromotion {
    clubs: [ClubOption; 3],
    pub(super) patches: Vec<Patch>,
}

// Verified in the official English leagues. The executable selects the semifinal
// pairs by table index even if the header advertises different direct places.
fn english_places(division: i32) -> Option<(usize, usize)> {
    // (direct promotion places, relegation places)
    match division {
        7 => Some((0, 3)),
        8 => Some((2, 3)),
        9 => Some((2, 4)),
        10 => Some((3, 1)),
        _ => None,
    }
}

struct FinalTable {
    rows: Vec<CompetitionStanding>,
    flags: Vec<(u64, u8)>,
    winner: Option<usize>,
}

// Scores after extra time replace the second leg score. Penalties decide a
// tied aggregate without adding goals to it. The final has no first leg.
fn playoff_winner(game: &Fixture, first: Option<&Fixture>) -> Option<i32> {
    let [mut home, mut away] = [0u16; 2];
    if let Some(leg) = first {
        if (leg.home, leg.away) != (game.away, game.home)
            || leg.date? >= game.date?
            || leg.result[..2].iter().any(|&v| v >= 254)
        {
            return None;
        }
        home = u16::from(leg.result[1]);
        away = u16::from(leg.result[0]);
    }
    let decide = |a: u16, b: u16| match a.cmp(&b) {
        std::cmp::Ordering::Greater => Some(game.home),
        std::cmp::Ordering::Less => Some(game.away),
        std::cmp::Ordering::Equal => None,
    };
    for [a, b] in [
        [game.result[0], game.result[1]],
        [game.tiebreak[0], game.tiebreak[1]],
    ] {
        if a >= 254 || b >= 254 {
            return None;
        }
        if let Some(winner) = decide(home + u16::from(a), away + u16::from(b)) {
            return Some(winner);
        }
    }
    let [_, _, a, b] = game.tiebreak;
    if a >= 254 || b >= 254 {
        return None;
    }
    decide(u16::from(a), u16::from(b))
}

impl Session {
    fn english_final_table(&mut self, id: i32, repair: bool) -> Result<Option<FinalTable>> {
        use super::DivisionSwapFormat;
        let Some((direct, relegated)) = english_places(id) else {
            return Ok(None);
        };
        let Some(today) = self.current_date else {
            return Ok(None);
        };
        let year = DivisionSwapFormat::English.season_year(today);
        let rows = self.check_standings(id, true)?.rows;
        let size = if id == 7 { 20 } else { 24 };
        if rows.len() != size || rows.windows(2).any(|pair| pair[0].points < pair[1].points) {
            return Ok(None);
        }
        let mut valid = true;
        let mut first_legs = Vec::with_capacity(2);
        let mut second_legs = Vec::with_capacity(2);
        let mut final_game = None;
        visit_calendar(
            &mut self.source,
            &self.club_profiles.fixture_files,
            |game| {
                if game.competition != id || game.season != year {
                    return Ok(());
                }
                if game.date.is_none_or(|date| date > today) {
                    valid = false;
                }
                match (game.stage, game.marker, game.round) {
                    (0, 255, _) => {}
                    (160, 0, 133) if id > 7 && first_legs.len() < 2 => first_legs.push(game),
                    (160, 0, 134) if id > 7 && second_legs.len() < 2 => second_legs.push(game),
                    (160, 0, 150) if id > 7 && final_game.is_none() => final_game = Some(game),
                    _ => valid = false,
                }
                Ok(())
            },
        )?;
        if !valid {
            return Ok(None);
        }
        let mut expected = vec![255; size];
        let winner = if direct > 0 {
            let Some(final_game) = final_game else {
                return Ok(None);
            };
            let mut finalists = BTreeSet::new();
            for i in 0..2 {
                let a = rows[direct + i].id;
                let b = rows[direct + 3 - i].id;
                let pair = |g: &&Fixture| (g.home, g.away) == (a, b) || (g.home, g.away) == (b, a);
                let (Some(first), Some(second)) =
                    (first_legs.iter().find(pair), second_legs.iter().find(pair))
                else {
                    return Ok(None);
                };
                if second.date >= final_game.date {
                    return Ok(None);
                }
                let Some(winner) = playoff_winner(second, Some(first)) else {
                    return Ok(None);
                };
                finalists.insert(winner);
            }
            if finalists != BTreeSet::from([final_game.home, final_game.away]) {
                return Ok(None);
            }
            let final_winner = playoff_winner(&final_game, None);
            let Some(index) = (direct..direct + 4).find(|&i| Some(rows[i].id) == final_winner)
            else {
                return Ok(None);
            };
            expected[..direct].fill(0);
            expected[direct..direct + 4].fill(254);
            expected[index] = 0;
            Some(index)
        } else {
            None
        };
        expected[0] = 5;
        expected[size - relegated - usize::from(repair && id == 7)..].fill(3);
        if repair && id == 8 {
            expected[6] = 1;
        }
        let mut flags = Vec::with_capacity(size);
        for (row, flag) in rows.iter().zip(expected) {
            let Some(offset) = row.offset.checked_add(55) else {
                return Ok(None);
            };
            self.source.seek(SeekFrom::Start(offset))?;
            let mut end = [0; 4];
            self.source.read_exact(&mut end)?;
            if end != [flag, 0, row.position as u8, row.position as u8] {
                return Ok(None);
            }
            flags.push((offset, flag));
        }
        Ok(Some(FinalTable {
            rows,
            flags,
            winner,
        }))
    }

    fn extra_promotion_plan(&mut self, upper: i32) -> Result<Option<ExtraPromotion>> {
        use super::DivisionSwapFormat;
        if !(7..=9).contains(&upper) {
            return Ok(None);
        }
        let lower = upper + 1;
        let format = DivisionSwapFormat::English;
        let Some(today) = self.current_date else {
            return Ok(None);
        };
        let profiles = &self.club_profiles;
        if profiles.save_version.and_then(|v| v.division_format(61)) != Some(format)
            || profiles.division_swap.is_some()
            || profiles
                .movement_edits
                .keys()
                .any(|id| (*id - upper).abs() <= 1)
        {
            return Ok(None);
        }
        let year = format.season_year(today);
        let mut headers = Vec::new();
        for id in [upper, lower] {
            let Some((name, block)) = profiles.league_file(id) else {
                return Ok(None);
            };
            if profiles.domestic_divisions.get(&id) != Some(&61) {
                return Ok(None);
            }
            let count = if id == 7 { 20 } else { 24 };
            let Some((_, header)) = crate::club_calendar::movement_header(
                &mut self.source,
                *block,
                name,
                id,
                count,
                year,
                format,
            )?
            else {
                return Ok(None);
            };
            headers.push(header);
        }
        let repair = match (upper, headers.as_slice()) {
            (7, [[0, 0, 0, 3], [2, 4, 0, 3]])
            | (8, [[2, 4, 0, 3], [2, 4, 0, 4]])
            | (9, [[2, 4, 0, 4], [3, 4, 0, 1]]) => false,
            (7, [[0, 0, 0, 4], [3, 4, 0, 3]]) => true,
            _ => return Ok(None),
        };
        let Some(top) = self.english_final_table(upper, repair)? else {
            return Ok(None);
        };
        let Some(bottom) = self.english_final_table(lower, repair)? else {
            return Ok(None);
        };
        let Some(winner) = bottom.winner else {
            return Ok(None);
        };
        let up = usize::from(headers[1][0]) - usize::from(repair);
        if up == winner {
            return Ok(None);
        }
        let down = if repair {
            top.rows.len() - 1
        } else {
            top.rows.len() - usize::from(headers[0][3]) - 1
        };
        let mut patches = vec![Patch::bytes(bottom.flags[up].0, [254], [0])];
        if !repair {
            patches.push(Patch::bytes(top.flags[down].0, [255], [3]));
        }
        let clubs =
            [&bottom.rows[up], &top.rows[down], &bottom.rows[winner]].map(|row| ClubOption {
                id: row.id,
                label: row.name.clone(),
                detail: Some(row.position.to_string()),
            });
        Ok(Some(ExtraPromotion { clubs, patches }))
    }

    pub fn stage_extra_promotion(&mut self, promoted: i32, relegated: i32) -> Result<()> {
        let upper = self.club(relegated).map_or(-1, |c| c.division);
        let plan = self
            .extra_promotion_plan(upper)?
            .filter(|p| p.clubs[0].id == promoted && p.clubs[1].id == relegated)
            .ok_or_else(|| {
                invalid("As divisões não permitem alterar as vagas de acesso e rebaixamento.")
            })?;
        self.club_profiles.extra_promotions.insert(upper, plan);
        Ok(())
    }

    pub(super) fn extra_promotion_changes(&self) -> impl Iterator<Item = ClubChange> + '_ {
        self.club_profiles
            .extra_promotions
            .iter()
            .map(|(&upper, plan)| {
                let [up, down, _] = &plan.clubs;
                ClubChange {
                    id: -upper,
                    name: self.club_profiles.divisions[&upper].label.clone(),
                    field: "extra_promotion".into(),
                    label: "Rebaixamento e acesso".into(),
                    section: HISTORY,
                    before: format!(
                        "{} · {} / {} · {}",
                        down.label,
                        down.detail.as_deref().unwrap_or_default(),
                        up.label,
                        up.detail.as_deref().unwrap_or_default()
                    ),
                    after: format!("{} ↓ / {} ↑", down.label, up.label),
                    ground_id: None,
                    ground_name: None,
                    ground_clubs: vec![],
                    honour_id: None,
                    honour_competition: Some(
                        self.club_profiles.divisions[&(upper + 1)].label.clone(),
                    ),
                    honour_clubs: vec![],
                    staff_renewal_batch: None,
                    rival_batch: None,
                }
            })
    }
}
