use crate::{Block, Result, date::Date, i32_at, invalid, session::visit_rows};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
};

const STAFF_SIZE: usize = 29;
const ENTRY_SIZE: usize = 14;
const BAN_SIZE: usize = 20;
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
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SuspensionRecord {
    pub id: u16,
    pub offset: u64,
    authorities: [u8; 4],
    date: Date,
    pub by_matches: bool,
    served: u8,
    pub total: u16,
}

impl SuspensionRecord {
    pub fn view(self, value: u16) -> Suspension {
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
        }
    }

    pub fn validate(self, value: u16) -> Result<()> {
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
}

struct RuleGroup {
    authority: Option<u8>,
    members: Vec<DisciplinedMember>,
}

pub(crate) fn read_suspensions(
    input: &mut BufReader<File>,
    block: Block,
    staff_count: u64,
) -> Result<HashMap<u32, Vec<SuspensionRecord>>> {
    let Some(prefix) = staff_count
        .checked_mul(STAFF_SIZE as u64)
        .filter(|&size| size <= block.size)
    else {
        return Ok(HashMap::new());
    };
    let mut slots = Slots::new();
    let mut expected = HashMap::<u8, usize>::new();
    visit_rows::<STAFF_SIZE>(
        input,
        Block {
            size: prefix,
            ..block
        },
        |offset, row| {
            let owner = ((offset - block.offset) / STAFF_SIZE as u64) as u32;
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
        if let Some(bans) = suspension_table(input, block, cursor)? {
            return join_suspensions(input, bans, &groups, &slots);
        }
        let Some(next) = read_rule_group(input, block, cursor, staff_count, &slots, &expected)?
        else {
            break;
        };
        cursor = next.0;
        groups.push(next.1);
    }
    Ok(HashMap::new())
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
) -> Result<Option<Block>> {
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
        (held_offset + 2 + u64::from(held) * 10 == block.size).then_some(Block {
            offset: block.offset + start + 2,
            size,
        }),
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
            });
        }
        Ok(())
    })?;
    let mut candidates = hits
        .into_iter()
        .filter(|(authority, count)| expected[authority] == *count);
    let first = candidates.next().map(|(authority, _)| authority);
    let authority = first.filter(|_| candidates.next().is_none());
    Ok(valid.then_some((end, RuleGroup { authority, members })))
}

fn join_suspensions(
    input: &mut BufReader<File>,
    table: Block,
    groups: &[RuleGroup],
    slots: &Slots,
) -> Result<HashMap<u32, Vec<SuspensionRecord>>> {
    let mut found = HashSet::<u8>::new();
    let duplicates: HashSet<_> = groups
        .iter()
        .filter_map(|group| group.authority)
        .filter(|&authority| !found.insert(authority))
        .collect();
    let mut references = HashMap::<u16, Vec<(u32, Option<u8>)>>::new();
    for group in groups {
        for member in &group.members {
            let authority = group.authority.filter(|authority| {
                !duplicates.contains(authority)
                    && slots
                        .get(&(member.id, member.ordinal))
                        .is_some_and(|ids| ids.contains(authority))
            });
            if u64::from(member.ban) >= table.size / BAN_SIZE as u64 {
                return Ok(HashMap::new());
            }
            references
                .entry(member.ban)
                .or_default()
                .push((member.id, authority));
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
            || owners.iter().any(|(id, authority)| {
                *id != owner || authority.is_none_or(|rule| !assigned.contains(&rule))
            })
            || assigned
                .iter()
                .any(|authority| !owners.contains(&(owner, Some(*authority))))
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
        });
        Ok(())
    })?;
    Ok(result)
}
