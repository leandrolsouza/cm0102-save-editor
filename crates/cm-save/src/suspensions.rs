use crate::{Block, Result, date::Date, i32_at, invalid, session::visit_rows};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
};

const STAFF_SIZE: usize = 29;
pub(crate) const ENTRY_SIZE: usize = 14;
pub(crate) const BAN_SIZE: usize = 20;
const MAX_BODIES: usize = 255;

#[derive(Clone, Debug)]
pub struct Suspension {
    pub id: u16,
    pub authorities: Vec<u8>,
    pub starts_on: String,
    pub by_matches: bool,
    pub served: u8,
    pub original: u16,
    pub value: u16,
    pub can_remove: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct NewSuspension {
    pub authority: u8,
    pub by_matches: bool,
    pub total: u16,
}

impl NewSuspension {
    pub(crate) fn row(self, date: Date) -> Result<[u8; BAN_SIZE]> {
        let mut row = [0; BAN_SIZE];
        let days = if self.by_matches && (1..=127).contains(&self.total) {
            row[0] = self.total as u8;
            -1_i16
        } else if !self.by_matches && (1..=32767).contains(&self.total) {
            row[0] = u8::MAX;
            self.total as i16
        } else {
            return Err(
                invalid("Informe de 1 a 127 jogos ou de 1 a 32767 dias de suspensão.")
                    .at("new-suspension-total"),
            );
        };
        row[2..4].copy_from_slice(&days.to_le_bytes());
        row[4..12].copy_from_slice(&date.encode());
        row[12..16].fill(u8::MAX);
        row[if self.authority == 0 { 15 } else { 14 }] = self.authority;
        row[16..].copy_from_slice(&[2, 1, 0, 4]);
        Ok(row)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct SuspensionRecord {
    pub id: u16,
    pub offset: u64,
    authorities: [u8; 4],
    date: Date,
    pub by_matches: bool,
    served: u8,
    pub total: u16,
    pub removable_links: Vec<u64>,
}

impl SuspensionRecord {
    pub fn view(&self, value: u16) -> Suspension {
        Suspension {
            id: self.id,
            authorities: self
                .authorities
                .into_iter()
                .filter(|&id| id != u8::MAX)
                .collect(),
            starts_on: self.date.iso(),
            by_matches: self.by_matches,
            served: self.served,
            original: self.total,
            value,
            can_remove: !self.removable_links.is_empty(),
        }
    }

    pub fn validate(&self, value: u16) -> Result<()> {
        if value == 0 && !self.removable_links.is_empty() {
            return Ok(());
        }
        if self.by_matches {
            if !(u16::from(self.served) + 1..=127).contains(&value) {
                return Err(invalid(format!(
                    "A suspensão deve ter mais de {} jogos no total, até 127.",
                    self.served
                )));
            }
        } else if !(1..=i16::MAX as u16).contains(&value) {
            return Err(invalid("Informe de 1 a 32767 dias de suspensão."));
        }
        Ok(())
    }
}

type Slots = HashMap<(u32, u32), Vec<u8>>;

struct DisciplinedMember {
    id: u32,
    ordinal: u32,
    ban: u16,
    link_offset: u64,
}

struct RuleGroup {
    authority: Option<u8>,
    members: Vec<DisciplinedMember>,
    inactive: Vec<(u32, u32, u64)>,
    entries: Block,
    pending: u16,
}

#[derive(Default)]
pub(crate) struct Discipline {
    pub decoded: bool,
    pub records: HashMap<u32, Vec<SuspensionRecord>>,
    pub creation: Option<DisciplineCreation>,
}

pub(crate) struct DisciplineCreation {
    pub block: Block,
    pub bans: Block,
    groups: HashMap<u8, RuleGroup>,
    rows: Vec<[[u8; 5]; 4]>,
    held_owners: HashSet<u32>,
}

pub(crate) enum SuspensionLink {
    Existing(u64),
    New { entries: Block, slot: u64 },
}

impl DisciplineCreation {
    pub fn link(&self, owner: i32, authority: u8) -> Option<SuspensionLink> {
        let row = self.rows.get(usize::try_from(owner).ok()?)?;
        if self.held_owners.contains(&(owner as u32)) {
            return None;
        }
        let group = self.groups.get(&authority)?;
        if row.iter().any(|slot| slot[0] == authority) {
            return group.inactive.iter().find_map(|&(id, ordinal, offset)| {
                (id == owner as u32
                    && row
                        .iter()
                        .any(|slot| slot[0] == authority && i32_at(slot, 1) == ordinal as i32))
                .then_some(SuspensionLink::Existing(offset))
            });
        }
        let slot = row.iter().position(|slot| *slot == [u8::MAX; 5])?;
        Some(SuspensionLink::New {
            entries: group.entries,
            slot: self.block.offset + owner as u64 * STAFF_SIZE as u64 + slot as u64 * 5,
        })
    }

    pub fn authorities(&self, owner: i32) -> Vec<u8> {
        let mut ids: Vec<_> = self
            .groups
            .keys()
            .copied()
            .filter(|&id| self.link(owner, id).is_some())
            .collect();
        ids.sort_unstable();
        ids
    }

    pub fn ordinal_is_used(&self, owner: i32, ordinal: u32) -> bool {
        self.rows[owner as usize]
            .iter()
            .any(|slot| slot[0] != u8::MAX && i32_at(slot, 1) == ordinal as i32)
    }
}

pub(crate) fn read_suspensions(
    input: &mut BufReader<File>,
    block: Block,
    staff_count: u64,
) -> Result<Discipline> {
    let Some(prefix) = staff_count
        .checked_mul(STAFF_SIZE as u64)
        .filter(|&size| size <= block.size)
    else {
        return Ok(Discipline::default());
    };
    let mut slots = Slots::new();
    let mut expected = HashMap::<u8, usize>::new();
    let mut rows = Vec::new();
    visit_rows::<STAFF_SIZE>(
        input,
        Block {
            size: prefix,
            ..block
        },
        |offset, row| {
            let owner = ((offset - block.offset) / STAFF_SIZE as u64) as u32;
            rows.push(row[..20].as_chunks::<5>().0.try_into().unwrap());
            for slot in row[..20].as_chunks::<5>().0 {
                let authority = slot[0];
                if authority != u8::MAX
                    && let Ok(local) = u32::try_from(i32_at(slot, 1))
                {
                    let authorities = slots.entry((owner, local)).or_default();
                    if !authorities.contains(&authority) {
                        authorities.push(authority);
                        *expected.entry(authority).or_default() += 1;
                    }
                }
            }
            Ok(())
        },
    )?;

    let mut cursor = prefix;
    let mut groups = Vec::new();
    for _ in 0..=MAX_BODIES {
        if let Some((bans, held)) = suspension_table(input, block, cursor)? {
            let mut held_owners = HashSet::new();
            let mut recognized = true;
            visit_rows::<10>(input, held, |_, row| {
                let owner = i32_at(row, 0);
                recognized &= u64::try_from(owner).is_ok_and(|id| id < staff_count);
                held_owners.insert(owner as u32);
                Ok(())
            })?;
            let can_create =
                recognized && groups.iter().all(|group: &RuleGroup| group.pending == 0);
            let Some(records) =
                join_suspensions(input, bans, &groups, &slots, can_create, &held_owners)?
            else {
                return Ok(Discipline::default());
            };
            let creation = can_create.then(|| {
                let mut occurrences = HashMap::<u8, usize>::new();
                for id in groups.iter().filter_map(|group| group.authority) {
                    *occurrences.entry(id).or_default() += 1;
                }
                DisciplineCreation {
                    block,
                    bans,
                    rows,
                    held_owners,
                    groups: groups
                        .into_iter()
                        .filter_map(|group| {
                            let id = group.authority?;
                            (occurrences[&id] == 1).then_some((id, group))
                        })
                        .collect(),
                }
            });
            return Ok(Discipline {
                decoded: true,
                records,
                creation,
            });
        }
        let Some(next) = read_rule_group(input, block, cursor, staff_count, &slots, &expected)?
        else {
            break;
        };
        cursor = next.0;
        groups.push(next.1);
    }
    Ok(Discipline::default())
}

fn read_at<const N: usize>(
    input: &mut BufReader<File>,
    block: Block,
    relative: u64,
) -> Result<Option<[u8; N]>> {
    if relative
        .checked_add(N as u64)
        .is_none_or(|end| end > block.size)
    {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(block.offset + relative))?;
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    Ok(Some(bytes))
}

fn suspension_table(
    input: &mut BufReader<File>,
    block: Block,
    start: u64,
) -> Result<Option<(Block, Block)>> {
    let Some(count) = read_at::<2>(input, block, start)?
        .map(i16::from_le_bytes)
        .filter(|&count| count >= 0)
    else {
        return Ok(None);
    };
    let size = u64::from(count as u16) * BAN_SIZE as u64;
    let nation_offset = start + 2 + size;
    let Some(nations) = read_at::<2>(input, block, nation_offset)?
        .map(i16::from_le_bytes)
        .filter(|&count| count >= 0)
    else {
        return Ok(None);
    };
    let held_offset = nation_offset + 2 + u64::from(nations as u16) * 8;
    let Some(held) = read_at::<2>(input, block, held_offset)?.map(u16::from_le_bytes) else {
        return Ok(None);
    };
    Ok(
        (held_offset + 2 + u64::from(held) * 10 == block.size).then_some((
            Block {
                offset: block.offset + start + 2,
                size,
            },
            Block {
                offset: block.offset + held_offset + 2,
                size: u64::from(held) * 10,
            },
        )),
    )
}

fn read_rule_group(
    input: &mut BufReader<File>,
    block: Block,
    start: u64,
    staff_count: u64,
    slots: &Slots,
    expected: &HashMap<u8, usize>,
) -> Result<Option<(u64, RuleGroup)>> {
    let Some(count) = read_at::<4>(input, block, start)?.map(u32::from_le_bytes) else {
        return Ok(None);
    };
    let size = u64::from(count) * ENTRY_SIZE as u64;
    let pending_offset = start + 4 + size;
    let Some(pending) = read_at::<2>(input, block, pending_offset)?.map(u16::from_le_bytes) else {
        return Ok(None);
    };
    let end = pending_offset + 2 + u64::from(pending) * 112;
    if end > block.size {
        return Ok(None);
    }
    let entries = Block {
        offset: block.offset + start + 4,
        size,
    };
    let mut hits = HashMap::<u8, usize>::new();
    let mut members = Vec::new();
    let mut inactive = Vec::new();
    let mut valid = true;
    visit_rows::<ENTRY_SIZE>(input, entries, |offset, row| {
        let owner = i32_at(row, 0);
        let ban = i16::from_le_bytes([row[6], row[7]]);
        if owner == -1 {
            return Ok(());
        }
        valid &= u64::try_from(owner).is_ok_and(|id| id < staff_count) && ban >= -1;
        let owner = owner as u32;
        let ordinal = ((offset - entries.offset) / ENTRY_SIZE as u64) as u32;
        for &authority in slots.get(&(owner, ordinal)).into_iter().flatten() {
            *hits.entry(authority).or_default() += 1;
        }
        if let Ok(ban) = u16::try_from(ban) {
            members.push(DisciplinedMember {
                id: owner,
                ordinal,
                ban,
                link_offset: offset + 6,
            });
        } else if ban == -1 {
            inactive.push((owner, ordinal, offset + 6));
        }
        Ok(())
    })?;
    let mut candidates = hits
        .into_iter()
        .filter(|(authority, count)| expected[authority] == *count);
    let first = candidates.next().map(|(authority, _)| authority);
    let authority = first.filter(|_| candidates.next().is_none());
    Ok(valid.then_some((
        end,
        RuleGroup {
            authority,
            members,
            inactive,
            entries,
            pending,
        },
    )))
}

fn join_suspensions(
    input: &mut BufReader<File>,
    table: Block,
    groups: &[RuleGroup],
    slots: &Slots,
    removable: bool,
    held_owners: &HashSet<u32>,
) -> Result<Option<HashMap<u32, Vec<SuspensionRecord>>>> {
    let mut found = HashSet::<u8>::new();
    let duplicates: HashSet<_> = groups
        .iter()
        .filter_map(|group| group.authority)
        .filter(|&authority| !found.insert(authority))
        .collect();
    let mut references = HashMap::<u16, Vec<(u32, Option<u8>, u64)>>::new();
    for group in groups {
        for member in &group.members {
            let authority = group.authority.filter(|authority| {
                !duplicates.contains(authority)
                    && slots
                        .get(&(member.id, member.ordinal))
                        .is_some_and(|ids| ids.contains(authority))
            });
            if u64::from(member.ban) >= table.size / BAN_SIZE as u64 {
                return Ok(None);
            }
            references.entry(member.ban).or_default().push((
                member.id,
                authority,
                member.link_offset,
            ));
        }
    }
    let mut result = HashMap::<u32, Vec<SuspensionRecord>>::new();
    visit_rows::<BAN_SIZE>(input, table, |offset, row| {
        let id = ((offset - table.offset) / BAN_SIZE as u64) as u16;
        let Some(owners) = references.get(&id) else {
            return Ok(());
        };
        let owner = owners[0].0;
        let authorities: [u8; 4] = row[12..16].try_into().unwrap();
        let assigned: HashSet<_> = authorities
            .into_iter()
            .filter(|&id| id != u8::MAX)
            .collect();
        if assigned.is_empty()
            || owners.iter().any(|(id, authority, _)| {
                *id != owner || authority.is_none_or(|rule| !assigned.contains(&rule))
            })
            || assigned
                .iter()
                .any(|authority| !owners.iter().any(|&(_, id, _)| id == Some(*authority)))
        {
            return Ok(());
        }
        let Some(date) = Date::decode(row[4..12].try_into().unwrap()) else {
            return Ok(());
        };
        let (by_matches, served, total) = match row[0] {
            total @ 1..=127 if row[1] < total => (true, row[1], u16::from(total)),
            u8::MAX if i16::from_le_bytes([row[2], row[3]]) > 0 => {
                (false, 0, u16::from_le_bytes([row[2], row[3]]))
            }
            _ => return Ok(()),
        };
        result.entry(owner).or_default().push(SuspensionRecord {
            id,
            offset,
            authorities,
            date,
            by_matches,
            served,
            total,
            removable_links: if removable && !held_owners.contains(&owner) {
                owners.iter().map(|entry| entry.2).collect()
            } else {
                Vec::new()
            },
        });
        Ok(())
    })?;
    Ok(Some(result))
}
