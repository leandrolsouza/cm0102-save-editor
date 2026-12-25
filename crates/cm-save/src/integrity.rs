use super::{
    EMPTY, File, HashSet, Index, Page, Player, RECORD_SIZE, RawPreferences, Result, Session,
    fold_search, invalid, page,
};
use std::io::{Read, Seek, SeekFrom, Write};

#[derive(Default)]
pub(super) struct Audit {
    pub available: bool,
    pub count_offset: Option<u64>,
    pub duplicates: HashSet<i32>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PreferenceIssue {
    Missing,
    Unknown,
    Duplicate,
    Shared,
}

pub struct PreferenceFinding<'a> {
    pub player: Option<i32>,
    pub staff: i32,
    pub name: &'a str,
    pub club: Option<&'a str>,
    pub reference: i32,
    pub issue: PreferenceIssue,
    pub can_create: bool,
    pub in_batch: bool,
}

impl Session {
    /// Audit source links only. None means the table cannot be inspected.
    pub fn preference_integrity(
        &self,
        query: &str,
        start: usize,
        limit: usize,
    ) -> Option<Page<PreferenceFinding<'_>>> {
        let audit = &self.preference_audit;
        if !audit.available {
            return None;
        }
        let query = fold_search(query.trim());
        let findings = self.people.iter().filter_map(|person| {
            let (id, reference) = person.preference_link?;
            let issue = match self.preferences.get(&reference) {
                Some(record) if record.owners > 1 => PreferenceIssue::Shared,
                Some(_) => return None,
                None if reference == EMPTY => PreferenceIssue::Missing,
                None if audit.duplicates.contains(&reference) => PreferenceIssue::Duplicate,
                None => PreferenceIssue::Unknown,
            };
            if !person.search.contains(&query) {
                return None;
            }
            let player = self.player(id).ok().filter(|p| {
                p.editable && p.staff_id == person.id && self.person(person.id).is_some()
            });
            Some(PreferenceFinding {
                player: player.map(|p| p.id),
                staff: person.id,
                name: &person.name,
                club: person
                    .club
                    .and_then(|c| self.club(c))
                    .map(|c| c.name.as_str()),
                reference,
                in_batch: player.is_some_and(|p| self.preference_batch.contains(&p.id)),
                can_create: player.is_some_and(|p| self.can_create_preferences(p)),
                issue,
            })
        });
        Some(page(findings, start, limit))
    }
}

impl Session {
    fn missing_preference_candidates(&self) -> impl Iterator<Item = i32> + '_ {
        self.players
            .iter()
            .filter(|p| {
                self.can_create_preferences(p) && !self.preference_edits.contains_key(&p.id)
            })
            .map(|p| p.id)
    }

    pub fn preference_batch_size(&self) -> usize {
        self.preference_batch.len()
    }

    pub fn preference_batch_candidates(&self) -> usize {
        if self.preference_batch.is_empty() {
            self.missing_preference_candidates().count()
        } else {
            0
        }
    }

    pub fn stage_preference_batch(&mut self) -> usize {
        if self.preference_batch.is_empty() {
            self.preference_batch = self.missing_preference_candidates().collect();
        }
        self.preference_batch_size()
    }

    pub fn undo_preference_batch(&mut self) {
        self.preference_batch.clear();
    }

    pub(super) fn can_create_preferences(&self, player: &Player) -> bool {
        player.preference_id == EMPTY
            && self.preference_audit.count_offset.is_some()
            && self.record_staff_id(player).is_some()
    }

    pub(super) fn preference_base(&self, player: &Player) -> Option<(RawPreferences, bool)> {
        if self.can_create_preferences(player) {
            return Some(([[EMPTY; 3]; 4], true));
        }
        let record = self.preferences.get(&player.preference_id)?;
        Some((record.lists, player.editable && record.owners == 1))
    }
}

const TABLE: &str = "Preferences.dat";
const DESCRIPTOR: u64 = 1214;

pub(super) fn validated_count(
    input: &mut (impl Read + Seek),
    index: &Index,
    count: u64,
) -> Result<Option<u64>> {
    let (Ok(db), Ok(general)) = (index.block("index.dat"), index.block("general.dat")) else {
        return Ok(None);
    };
    let mut version = [0; 11];
    let mut descriptor = [0; 67];
    if db.size < DESCRIPTOR + 67
        || general.size < super::SAVED_VERSION_OFFSET + version.len() as u64
    {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(
        general.offset + super::SAVED_VERSION_OFFSET,
    ))?;
    input.read_exact(&mut version)?;
    input.seek(SeekFrom::Start(db.offset + DESCRIPTOR))?;
    input.read_exact(&mut descriptor)?;
    Ok((version == *b"26/27 V1.1\0"
        && crate::latin1(&descriptor[..51]) == TABLE
        && crate::u32_at(&descriptor, 51) == 22
        && u64::from(crate::u32_at(&descriptor, 55)) == count)
        .then_some(db.offset + DESCRIPTOR + 55))
}

pub(super) fn verification_error() -> crate::Error {
    invalid("A verificação da cópia falhou. Tente exportar novamente.")
}

pub(super) fn new_row(id: i32, lists: &RawPreferences) -> [u8; RECORD_SIZE] {
    let mut row = [0; RECORD_SIZE];
    for (chunk, value) in row
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(std::iter::once(&id).chain(lists.iter().flatten()))
    {
        chunk.copy_from_slice(&value.to_le_bytes());
    }
    row
}

// Run last, after all patches and relocations have been checked at their original offsets.
pub(super) fn insert_rows(file: &mut File, rows: &[[u8; RECORD_SIZE]]) -> Result<()> {
    let length = file.metadata()?.len();
    file.rewind()?;
    let index = Index::read(&mut *file, length)?;
    let block = index.block(TABLE)?;
    let at = block
        .offset
        .checked_add(block.size)
        .ok_or_else(verification_error)?;
    let extra = (rows.len() as u64)
        .checked_mul(RECORD_SIZE as u64)
        .ok_or_else(verification_error)?;
    let end = length
        .checked_add(extra)
        .filter(|&n| n <= u32::MAX as u64)
        .ok_or_else(verification_error)?;
    let size = block
        .size
        .checked_add(extra)
        .ok_or_else(verification_error)?;
    if block.size == 0
        || !block.size.is_multiple_of(RECORD_SIZE as u64)
        || validated_count(file, &index, size / RECORD_SIZE as u64)?.is_none()
    {
        return Err(verification_error());
    }
    let mut data = vec![0; 1024 * 1024];
    let mut check = vec![0; data.len()];
    let mut cursor = length;
    while cursor > at {
        let n = (cursor - at).min(data.len() as u64) as usize;
        cursor -= n as u64;
        file.seek(SeekFrom::Start(cursor))?;
        file.read_exact(&mut data[..n])?;
        file.seek(SeekFrom::Start(cursor + extra))?;
        file.write_all(&data[..n])?;
        file.seek(SeekFrom::Start(cursor + extra))?;
        file.read_exact(&mut check[..n])?;
        if data[..n] != check[..n] {
            return Err(verification_error());
        }
    }
    file.seek(SeekFrom::Start(at))?;
    file.write_all(rows.as_flattened())?;
    file.seek(SeekFrom::Start(index.entry_offset(TABLE) + 4))?;
    file.write_all(&(size as u32).to_le_bytes())?;
    for (name, other) in index.blocks().filter(|(_, b)| b.offset >= at) {
        file.seek(SeekFrom::Start(index.entry_offset(name)))?;
        file.write_all(&((other.offset + extra) as u32).to_le_bytes())?;
    }
    file.rewind()?;
    if file.metadata()?.len() != end {
        return Err(verification_error());
    }
    let updated = Index::read(&mut *file, end)?;
    for (name, old) in index.blocks() {
        let new = updated.block(name)?;
        if new.offset != old.offset + if old.offset >= at { extra } else { 0 }
            || new.size != if name == TABLE { size } else { old.size }
        {
            return Err(verification_error());
        }
    }
    if validated_count(file, &updated, size / RECORD_SIZE as u64)?.is_none() {
        return Err(verification_error());
    }
    file.seek(SeekFrom::Start(at))?;
    for expected in rows {
        let mut actual = [0; RECORD_SIZE];
        file.read_exact(&mut actual)?;
        if actual != *expected {
            return Err(verification_error());
        }
    }
    Ok(())
}
