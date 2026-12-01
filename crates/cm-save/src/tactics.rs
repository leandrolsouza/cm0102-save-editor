use crate::session::Patch;
use crate::{Block, Result, i32_at, invalid};
use std::io::{Read, Seek, SeekFrom};

pub(crate) const SELECTION_SIZE: usize = 145;

pub(crate) fn counted_end(
    input: &mut (impl Read + Seek),
    block: Block,
    start: u64,
    width: u64,
) -> Result<Option<u64>> {
    let Some(data) = start.checked_add(4).filter(|&end| end <= block.size) else {
        return Ok(None);
    };
    let position = block
        .offset
        .checked_add(start)
        .ok_or_else(|| invalid("Posição de tabela fora do save."))?;
    input.seek(SeekFrom::Start(position))?;
    let mut count = [0; 4];
    input.read_exact(&mut count)?;
    Ok(u64::from(u32::from_le_bytes(count))
        .checked_mul(width)
        .and_then(|size| data.checked_add(size))
        .filter(|&end| end <= block.size))
}

pub(crate) fn selections(input: &mut (impl Read + Seek), tactics: Block) -> Result<Option<Block>> {
    let mut table = 0;
    for _ in 0..2 {
        let Some(next) = counted_end(input, tactics, table, 6371)? else {
            return Ok(None);
        };
        table = next;
    }
    let Some(end) = counted_end(input, tactics, table, SELECTION_SIZE as u64)? else {
        return Ok(None);
    };
    Ok(Some(Block {
        offset: tactics.offset + table + 4,
        size: end - table - 4,
    }))
}

pub(crate) fn selection_offset(block: Block, row: u64) -> Option<u64> {
    let relative = row.checked_mul(SELECTION_SIZE as u64)?;
    if relative.checked_add(SELECTION_SIZE as u64)? > block.size {
        return None;
    }
    block.offset.checked_add(relative)
}

pub(crate) fn clear_from_selection(
    input: &mut (impl Read + Seek),
    offset: u64,
    staff: &[i32],
    patches: &mut Vec<Patch>,
) -> Result<()> {
    input.seek(SeekFrom::Start(offset))?;
    let mut before = [0; SELECTION_SIZE];
    input.read_exact(&mut before)?;
    let after = remove_from_tactics(before, staff);
    for field in (2..134).step_by(4) {
        if before[field..field + 4] != after[field..field + 4] {
            patches.push(Patch::number(
                offset + field as u64,
                i32_at(&before, field) as u32,
                i32_at(&after, field) as u32,
            ));
        }
    }
    Ok(())
}

pub(crate) fn remove_from_tactics(
    mut row: [u8; SELECTION_SIZE],
    staff: &[i32],
) -> [u8; SELECTION_SIZE] {
    for field in (2..86).step_by(4) {
        if staff.contains(&i32_at(&row, field)) {
            row[field..field + 4].copy_from_slice(&(-1i32).to_le_bytes());
        }
    }
    for field in (86..134).step_by(8) {
        let first = i32_at(&row, field);
        let second = i32_at(&row, field + 4);
        if staff.contains(&first) {
            let next = if staff.contains(&second) { -1 } else { second };
            row[field..field + 4].copy_from_slice(&next.to_le_bytes());
            row[field + 4..field + 8].copy_from_slice(&(-1i32).to_le_bytes());
        } else if staff.contains(&second) {
            row[field + 4..field + 8].copy_from_slice(&(-1i32).to_le_bytes());
        }
    }
    row
}
