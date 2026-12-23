use super::{
    ClubChange, ClubOption, HISTORY, Patch, Session, fold_search, invalid, visit_calendar,
};
use crate::{Result, i32_at, latin1};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek, SeekFrom};

pub(super) const UEFA_CUP: i32 = 328;
const STATE_SIZE: usize = 10269;
const TOTAL: usize = 118;
const DIRECT_START: usize = 83;
const DRAWN: usize = 82;

pub(in crate::session::club_profile) struct QuotaEdit {
    pub(in crate::session::club_profile) patch: Patch,
    country: String,
    before: u8,
    after: u8,
}

pub struct QualificationAllocation {
    pub nation: i32,
    pub original: Option<u8>,
    offset: Option<u64>,
    pub country: String,
    pub seeded: Option<u8>,
    pub direct: u8,
    pub qualifying: u8,
    pub unconfirmed: u8,
}

#[derive(Default)]
pub(super) struct Qualification {
    pub(super) season: Option<i16>,
    pub(super) repair: Option<(ClubOption, u64)>,
    pub(super) pairs: Vec<QualificationPair>,
    pub(super) allocations: Vec<QualificationAllocation>,
}

fn read_seeds(bytes: &[u8], year: i16) -> Option<BTreeMap<i32, (u8, usize)>> {
    if bytes.len() != 1522 || bytes[0] != 51 || bytes[919..921] != year.to_le_bytes() {
        return None;
    }
    let mut seeds = BTreeMap::new();
    for (i, row) in bytes[1..919].as_chunks::<18>().0.iter().enumerate() {
        let id = i32_at(row, 0);
        if id < 0 || row[13] > 4 || seeds.insert(id, (row[13], 14 + i * 18)).is_some() {
            return None;
        }
    }
    (seeds.values().map(|(n, _)| u16::from(*n)).sum::<u16>()
        == if year == 2001 { 117 } else { 118 })
    .then_some(seeds)
}

pub struct QualificationPair {
    pub country: String,
    pub direct: ClubOption,
    pub preliminary: ClubOption,
    pub pending: bool,
    offsets: [u64; 3],
}

pub(in crate::session::club_profile) struct QualificationEdit {
    pub(in crate::session::club_profile) patches: [Patch; 5],
    preliminary: i32,
}

impl Session {
    // The last code-2 entry in 2001 had no
    // qualifying fixture in the sampled draws. It must stay in its original slot.
    pub(super) fn qualification_pairs(&mut self) -> Result<Qualification> {
        let profiles = &self.club_profiles;
        let Some(year @ (2001 | 2002)) = self.current_date.map(|d| d.year()) else {
            return Ok(Qualification::default());
        };
        if !matches!(
            profiles.save_version,
            Some(super::super::ClubSaveVersion::Official)
        ) {
            return Ok(Qualification::default());
        }
        let Some(files) = profiles.league_files.get(&UEFA_CUP) else {
            return Ok(Qualification::default());
        };
        // A language switch can leave a duplicate block from the previous season.
        // Accept exactly one current layout and only a verified 2001 archive alongside it.
        let mut selected = None;
        for (name, block) in files {
            if block.offset.checked_add(block.size).is_none() {
                return Ok(Qualification::default());
            }
            let (stats, header, draw) = match (year, block.size) {
                (2001, 25741) => (118, 118, 207),
                (2002, 29565) => (116, 116, 206),
                (2002, 29683) => (117, 118, 206),
                (2002, 25741 | 70417) if files.len() == 2 => {
                    let mut old = [0; 52];
                    self.source.seek(SeekFrom::Start(
                        block.offset + (block.size - STATE_SIZE as u64),
                    ))?;
                    self.source.read_exact(&mut old)?;
                    if old[27..29] != 2001u16.to_le_bytes() || i32_at(&old, 48) != UEFA_CUP {
                        return Ok(Qualification::default());
                    }
                    continue;
                }
                _ => return Ok(Qualification::default()),
            };
            if selected
                .replace((name, block, stats, header, draw))
                .is_some()
            {
                return Ok(Qualification::default());
            }
        }
        let Some((name, block, stats, header, draw)) = selected else {
            return Ok(Qualification::default());
        };
        let mut b = vec![0; block.size as usize];
        let state = b.len() - STATE_SIZE;
        let entries = state + 884;
        let byes = state + 9399;
        self.source.seek(SeekFrom::Start(block.offset))?;
        self.source.read_exact(&mut b)?;
        let word = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        if latin1(&b[..80]) != *name
            || i32_at(&b, 80) != 1
            || i32_at(&b, 84) != header
            || i32_at(&b, 88) != stats as i32
            || b[92 + stats * 118..92 + stats * 118 + 8] != [0; 8]
            || (year == 2001 && b[state - 8..state] != [0; 8])
            || word(state + 23) != 8
            || word(state + 25) != 145
            || word(state + 27) != year as u16
            || word(state + 29) != 0
            || i32_at(&b, state + 48) != UEFA_CUP
            || word(byes - 4) != 145
            || word(byes - 2) != 35
            || word(state + 52) != draw
            || self.current_date >= super::Date::from_ordinal(year, draw as i16)
        {
            return Ok(Qualification::default());
        }
        if !profiles
            .fixture_files
            .iter()
            .any(|(y, _)| *y == year as u16)
        {
            return Ok(Qualification::default());
        }
        let mut scheduled = false;
        visit_calendar(&mut self.source, &profiles.fixture_files, |game| {
            scheduled |= game.competition == UEFA_CUP
                && !(year == 2002
                    && game.season == 2001
                    && game
                        .date
                        .zip(self.current_date)
                        .is_some_and(|(date, today)| date < today)
                    && game.result != [255; 4]);
            Ok(())
        })?;
        if scheduled {
            return Ok(Qualification::default());
        }
        let mut members = BTreeSet::new();
        for row in b[92..92 + stats * 118].as_chunks::<118>().0 {
            if !members.insert(i32_at(row, 0))
                || row[4..if year == 2001 { 114 } else { 25 }]
                    .iter()
                    .any(|&v| v != 0)
            {
                return Ok(Qualification::default());
            }
        }
        // A missing main entry is recoverable only if exactly one statistics
        // record is unmatched. Do not infer the ambiguous last code-2 place.
        let mut unmatched = members.clone();
        for i in 0..TOTAL {
            unmatched.remove(&i32_at(&b, entries + i * 6));
        }
        let mut registered = BTreeSet::new();
        let mut protected = BTreeSet::new();
        let mut slots = Vec::with_capacity(TOTAL);
        let mut repair = None;
        for i in 0..145 {
            let entry = entries + i * 6;
            let id = i32_at(&b, entry);
            if i >= TOTAL {
                if id != -1 || word(entry + 4) != 0 {
                    return Ok(Qualification::default());
                }
                continue;
            }
            let id = if id == -1 {
                if i == DRAWN || unmatched.len() != 1 || repair.is_some() {
                    return Ok(Qualification::default());
                }
                let Some(candidate) = unmatched.pop_first().filter(|id| *id >= 0) else {
                    return Ok(Qualification::default());
                };
                repair = Some((candidate, block.offset + entry as u64, i < DRAWN));
                candidate
            } else {
                id
            };
            let code = if i < DIRECT_START { 2 } else { 1 };
            if !members.remove(&id) {
                protected.insert(i);
            }
            if !registered.insert(id) || word(entry + 4) != code {
                return Ok(Qualification::default());
            }
            if i >= DIRECT_START {
                let bye = byes + (i - DIRECT_START) * 6;
                let linked = i32_at(&b, bye);
                if linked == -1 && repair.is_none() {
                    repair = Some((id, block.offset + bye as u64, false));
                } else if linked != id {
                    return Ok(Qualification::default());
                }
                if b[bye + 4] != 3 {
                    return Ok(Qualification::default());
                }
            }
            let Some(&index) = self.club_lookup.get(&id) else {
                return Ok(Qualification::default());
            };
            let club = &self.clubs[index];
            if !club.indexed || club.nation < 0 {
                return Ok(Qualification::default());
            }
            let Some(offset) = club.offset.checked_add(475) else {
                return Ok(Qualification::default());
            };
            self.source.seek(SeekFrom::Start(offset))?;
            let mut data = [0; 5];
            self.source.read_exact(&mut data)?;
            if i32_at(&data, 0) != UEFA_CUP || data[4] != code as u8 {
                return Ok(Qualification::default());
            }
            slots.push(club);
        }
        let expected_missing: &[usize] = match stats {
            116 => &[0, 8],
            117 => &[0],
            _ => &[],
        };
        if !members.is_empty()
            || !protected
                .iter()
                .copied()
                .eq(expected_missing.iter().copied())
        {
            return Ok(Qualification::default());
        }
        // Offer a repair only after every registration, statistic and club link
        // has been checked. Keep swaps and quota edits disabled until re-open.
        if let Some((id, offset, preliminary)) = repair {
            let club = &self.clubs[self.club_lookup[&id]];
            return Ok(Qualification {
                season: Some(year),
                repair: Some((
                    ClubOption {
                        id,
                        label: club.name.clone(),
                        detail: Some(if preliminary { "qualifying" } else { "direct" }.into()),
                    },
                    offset,
                )),
                ..Default::default()
            });
        }
        let country_name = |id| {
            self.countries
                .iter()
                .find(|country| country.id == id)
                .map(|c| c.label.clone())
                .unwrap_or_else(|| format!("#{id}"))
        };
        let mut counts = BTreeMap::new();
        for (i, club) in slots.iter().enumerate() {
            let row = counts
                .entry(club.nation)
                .or_insert_with(|| QualificationAllocation {
                    nation: club.nation,
                    original: None,
                    offset: None,
                    country: country_name(club.nation),
                    seeded: None,
                    direct: 0,
                    qualifying: 0,
                    unconfirmed: 0,
                });
            if i < DRAWN {
                row.qualifying += 1;
            } else if i >= DIRECT_START {
                row.direct += 1;
            } else {
                row.unconfirmed += 1;
            }
        }
        if let Some(seed) = profiles
            .uefa_seeding
            .filter(|b| b.size == 1522 && b.offset.checked_add(b.size).is_some())
        {
            let mut bytes = [0; 1522];
            self.source.seek(SeekFrom::Start(seed.offset))?;
            self.source.read_exact(&mut bytes)?;
            if let Some(seeds) = read_seeds(&bytes, year)
                && seeds.keys().eq(counts.keys())
            {
                for (id, row) in &mut counts {
                    let (count, relative) = seeds[id];
                    row.original = Some(count);
                    row.seeded = Some(
                        profiles
                            .quota_edits
                            .get(id)
                            .map_or(count, |edit| edit.after),
                    );
                    row.offset = seed.offset.checked_add(relative as u64);
                }
            }
        }
        let mut allocations: Vec<_> = counts.into_values().collect();
        allocations.sort_by_cached_key(|row| fold_search(&row.country));
        let mut pairs = vec![];
        for (j, direct) in slots[DIRECT_START..].iter().enumerate() {
            for (i, preliminary) in slots[..DRAWN].iter().enumerate() {
                if protected.contains(&i) || direct.nation != preliminary.nation {
                    continue;
                }
                let pending = profiles
                    .qualification_edits
                    .get(&direct.id)
                    .is_some_and(|e| e.preliminary == preliminary.id);
                if !pending
                    && (profiles.qualification_edits.contains_key(&direct.id)
                        || profiles
                            .qualification_edits
                            .values()
                            .any(|e| e.preliminary == preliminary.id))
                {
                    continue;
                }
                if pairs.len() >= 50 {
                    return Ok(Qualification::default());
                }
                pairs.push(QualificationPair {
                    country: country_name(direct.nation),
                    direct: ClubOption {
                        id: direct.id,
                        label: direct.name.clone(),
                        detail: None,
                    },
                    preliminary: ClubOption {
                        id: preliminary.id,
                        label: preliminary.name.clone(),
                        detail: None,
                    },
                    pending,
                    offsets: [
                        entries + (DIRECT_START + j) * 6,
                        entries + i * 6,
                        byes + j * 6,
                    ]
                    .map(|n| block.offset + n as u64),
                });
            }
        }
        pairs.sort_by_cached_key(|p| {
            (
                fold_search(&p.direct.label),
                fold_search(&p.preliminary.label),
            )
        });
        Ok(Qualification {
            season: Some(year),
            pairs,
            allocations,
            repair: None,
        })
    }

    pub fn stage_uefa_repair(&mut self, competition: i32, entrant: i32) -> Result<()> {
        let Some((club, offset)) = self
            .qualification_pairs()?
            .repair
            .filter(|(club, _)| competition == UEFA_CUP && club.id == entrant)
        else {
            return Err(invalid(
                "A inscrição da Copa da UEFA não pode ser restaurada.",
            ));
        };
        self.club_profiles.uefa_repair = Some((
            club,
            Patch::bytes(offset, (-1i32).to_le_bytes(), entrant.to_le_bytes()),
        ));
        Ok(())
    }

    pub fn stage_uefa_quota(&mut self, competition: i32, donor: i32, recipient: i32) -> Result<()> {
        let unavailable =
            || invalid("Escolha países diferentes e mantenha entre zero e quatro vagas por país.");
        if competition != UEFA_CUP || donor == recipient {
            return Err(unavailable());
        }
        let mut rows = self.qualification_pairs()?.allocations;
        for (id, delta) in [(donor, -1), (recipient, 1)] {
            let row = rows
                .iter_mut()
                .find(|row| row.nation == id)
                .ok_or_else(unavailable)?;
            row.seeded = Some(
                row.seeded
                    .and_then(|n| n.checked_add_signed(delta))
                    .filter(|n| *n <= 4)
                    .ok_or_else(unavailable)?,
            );
        }
        let mut updated = BTreeMap::new();
        for row in rows {
            if row.original == row.seeded {
                continue;
            }
            let before = row.original.ok_or_else(unavailable)?;
            let after = row.seeded.ok_or_else(unavailable)?;
            let offset = row.offset.ok_or_else(unavailable)?;
            updated.insert(
                row.nation,
                QuotaEdit {
                    country: row.country,
                    before,
                    after,
                    patch: Patch::bytes(offset, [before], [after]),
                },
            );
        }
        self.club_profiles.quota_edits = updated;
        Ok(())
    }

    pub(in crate::session::club_profile) fn quota_change(&self) -> Option<ClubChange> {
        let edits = &self.club_profiles.quota_edits;
        if edits.is_empty() {
            return None;
        }
        let summary = |original| {
            edits
                .values()
                .map(|edit| {
                    format!(
                        "{} · {}",
                        edit.country,
                        if original { edit.before } else { edit.after }
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        Some(ClubChange {
            id: -UEFA_CUP,
            name: self.club_profiles.divisions[&UEFA_CUP].label.clone(),
            field: "qualification_quota".into(),
            label: "Cotas por país nesta temporada".into(),
            section: HISTORY,
            before: summary(true),
            after: summary(false),
            ground_id: None,
            ground_name: None,
            ground_clubs: vec![],
            honour_id: None,
            honour_competition: None,
            honour_clubs: vec![],
            staff_renewal_batch: None,
            rival_batch: None,
        })
    }

    pub fn stage_qualification_swap(
        &mut self,
        competition: i32,
        direct: i32,
        preliminary: i32,
    ) -> Result<()> {
        let unavailable =
            || invalid("As vagas de classificação não estão disponíveis para esta troca.");
        if competition != UEFA_CUP {
            return Err(unavailable());
        }
        let pair = self
            .qualification_pairs()?
            .pairs
            .into_iter()
            .find(|p| !p.pending && p.direct.id == direct && p.preliminary.id == preliminary)
            .ok_or_else(unavailable)?;
        let [first, second, bye] = pair.offsets;
        let patches = [
            Patch::bytes(first, direct.to_le_bytes(), preliminary.to_le_bytes()),
            Patch::bytes(second, preliminary.to_le_bytes(), direct.to_le_bytes()),
            Patch::bytes(bye, direct.to_le_bytes(), preliminary.to_le_bytes()),
            Patch::bytes(self.clubs[self.club_lookup[&direct]].offset + 479, [1], [2]),
            Patch::bytes(
                self.clubs[self.club_lookup[&preliminary]].offset + 479,
                [2],
                [1],
            ),
        ];
        self.club_profiles.qualification_edits.insert(
            direct,
            QualificationEdit {
                patches,
                preliminary,
            },
        );
        Ok(())
    }

    pub(in crate::session::club_profile) fn qualification_changes(
        &self,
    ) -> impl Iterator<Item = ClubChange> + '_ {
        self.club_profiles
            .qualification_edits
            .iter()
            .map(|(&direct, e)| {
                let name = |id| self.clubs[self.club_lookup[&id]].name.clone();
                ClubChange {
                    id: -UEFA_CUP,
                    name: self.club_profiles.divisions[&UEFA_CUP].label.clone(),
                    field: format!("qualification_{direct}").into(),
                    label: "Vaga direta".into(),
                    section: HISTORY,
                    before: name(direct),
                    after: name(e.preliminary),
                    ground_id: None,
                    ground_name: None,
                    ground_clubs: vec![],
                    honour_id: None,
                    honour_competition: None,
                    honour_clubs: vec![name(direct), name(e.preliminary)],
                    staff_renewal_batch: None,
                    rival_batch: None,
                }
            })
            .chain(self.club_profiles.uefa_repair.iter().map(|(club, _)| {
                ClubChange {
                    id: -UEFA_CUP,
                    name: self.club_profiles.divisions[&UEFA_CUP].label.clone(),
                    field: "qualification_repair".into(),
                    label: if club.detail.as_deref() == Some("qualifying") {
                        "Vaga na preliminar"
                    } else {
                        "Vaga direta"
                    }
                    .into(),
                    section: HISTORY,
                    before: "—".into(),
                    after: club.label.clone(),
                    ground_id: None,
                    ground_name: None,
                    ground_clubs: vec![],
                    honour_id: None,
                    honour_competition: None,
                    honour_clubs: vec![],
                    staff_renewal_batch: None,
                    rival_batch: None,
                }
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeding_requires_unique_associations_and_known_season_distribution() {
        let mut bytes = [0u8; 1522];
        bytes[0] = 51;
        bytes[919..921].copy_from_slice(&2001u16.to_le_bytes());
        for i in 0..51 {
            bytes[1 + i * 18] = i as u8;
            bytes[14 + i * 18] = if i < 15 { 3 } else { 2 };
        }
        let seeds = read_seeds(&bytes, 2001).unwrap();
        assert_eq!(seeds[&0], (3, 14));
        assert_eq!(seeds[&50], (2, 914));
        assert!(read_seeds(&bytes[..1521], 2001).is_none());
        bytes[919] += 1;
        assert!(read_seeds(&bytes, 2001).is_none());
        bytes[919] -= 1;
        bytes[14] = 2;
        assert!(read_seeds(&bytes, 2001).is_none());
        bytes[14] = 3;
        bytes[19] = 0;
        assert!(read_seeds(&bytes, 2001).is_none());
    }
}
