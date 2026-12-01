use crate::{Block, Result, date::Date, i32_at, invalid, session::visit_rows, u32_at};
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom},
};

pub(crate) const FITNESS_SIZE: usize = 31;
pub(crate) const MORALE_OFFSET: u64 = 69;
pub(crate) const ASKING_PRICE_OFFSET: usize = 82;
pub(crate) const FITNESS_OFFSETS: [u64; 2] = [8, 10];
const INJURY_SIZE: usize = 48;
pub(crate) const INJURY_DAYS_OFFSET: u64 = 40;
pub(crate) const INJURY_LINK_OFFSET: u64 = 14;

pub(crate) struct VacantInjury {
    pub index: i32,
    pub offset: u64,
    pub bytes: [u8; INJURY_SIZE],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SquadState {
    pub club_team: Option<u8>,
    pub morale: u8,
    pub fitness: Option<i16>,
    pub match_fitness: Option<i16>,
    pub shirt_number: Option<u8>,
    pub squad_status: Option<u8>,
    pub transfer_status: Option<u8>,
    pub asking_price: Option<i32>,
    pub injury: Option<InjuryRecovery>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InjuryRecovery {
    pub kind: u8,
    pub full_days: i16,
    pub light_days: i16,
}

impl InjuryRecovery {
    pub(crate) fn new_record(self, today: Date) -> Result<[u8; INJURY_SIZE]> {
        if self.kind > 76 {
            return Err(
                invalid("Escolha um tipo de lesão disponível para criação.").at("injury-kind")
            );
        }
        if self.full_days < 1 || !(0..=self.full_days).contains(&self.light_days) {
            return Err(invalid("Informe pelo menos um dia para recuperação completa e um prazo de treino leve entre zero e esse total.").at("injury-full_days"));
        }
        let mut row = [0; INJURY_SIZE];
        row[0] = self.kind;
        row[26] = u8::MAX; // No match competition.
        row[32..40].copy_from_slice(&today.encode());
        for (field, days) in row[40..].as_chunks_mut::<2>().0.iter_mut().zip([
            self.full_days,
            self.light_days,
            self.full_days,
            self.light_days,
        ]) {
            field.copy_from_slice(&days.to_le_bytes());
        }
        Ok(row)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct InjuryRecord {
    pub offset: u64,
    pub elapsed: i16,
    pub recovery: InjuryRecovery,
}

impl InjuryRecord {
    pub fn days_bytes(self, recovery: InjuryRecovery) -> Result<[u8; 8]> {
        if recovery.kind != self.recovery.kind {
            return Err(
                invalid("O tipo só pode ser escolhido ao criar uma lesão.").at("profile-squad")
            );
        }
        let full = self.elapsed.checked_add(recovery.full_days);
        let light = self.elapsed.checked_add(recovery.light_days);
        let (Some(full @ 1..), Some(light @ 0..)) = (full, light) else {
            return Err(invalid("O prazo da lesão ultrapassa o limite do save."));
        };
        if recovery.full_days < 1
            || recovery.light_days > recovery.full_days
            || (recovery.light_days != self.recovery.light_days && recovery.light_days < 0)
            || light > full
        {
            return Err(invalid(
                "Informe ao menos um dia para a recuperação completa e um prazo de treino leve até essa data.",
            ));
        }
        let fields = [full, light, recovery.full_days, recovery.light_days];
        Ok(std::array::from_fn(|byte| {
            fields[byte / 2].to_le_bytes()[byte % 2]
        }))
    }
}

impl SquadState {
    pub(crate) fn validate(self, before: Self, alternate: Option<u8>) -> Result<()> {
        if self.club_team != before.club_team
            && (alternate.is_none() || self.club_team != alternate)
        {
            return Err(
                invalid("Escolha uma equipe do clube disponível para edição.")
                    .at("squad-club_team"),
            );
        }
        if self.morale != before.morale && !(1..=20).contains(&self.morale) {
            return Err(invalid("A moral deve ficar entre 1 e 20.").at("squad-morale"));
        }
        for (before, after, maximum, label, field) in [
            (
                before.fitness,
                self.fitness,
                10_000,
                "Condição física",
                "squad-fitness",
            ),
            (
                before.match_fitness,
                self.match_fitness,
                10_000,
                "Ritmo de jogo",
                "squad-match_fitness",
            ),
            (
                before.shirt_number.map(i16::from),
                self.shirt_number.map(i16::from),
                50,
                "Número da camisa",
                "squad-shirt_number",
            ),
            (
                before.transfer_status.map(i16::from),
                self.transfer_status.map(i16::from),
                2,
                "Disponibilidade",
                "squad-transfer_status",
            ),
        ] {
            if before != after
                && !matches!((before, after), (Some(_), Some(value)) if (0..=maximum).contains(&value))
            {
                return Err(
                    invalid(format!("{label} indisponível ou fora da faixa de edição.")).at(field),
                );
            }
        }
        if self.squad_status != before.squad_status
            && !matches!(
                (before.squad_status, self.squad_status),
                (Some(_), Some(1..=7))
            )
        {
            return Err(
                invalid("Escolha um status de elenco disponível para edição.")
                    .at("squad-squad_status"),
            );
        }
        if self.asking_price != before.asking_price
            && !matches!(
                (before.asking_price, self.asking_price),
                (Some(_), Some(0..))
            )
        {
            return Err(
                invalid("Informe um preço pedido válido e maior ou igual a zero.")
                    .at("squad-asking_price"),
            );
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FitnessRecord {
    pub offset: u64,
    pub values: [i16; 2],
    pub injury_index: i32,
    pub can_add_injury: bool,
    pub injury: Option<InjuryRecord>,
}

pub(crate) fn read_fitness(
    input: &mut BufReader<File>,
    block: Block,
    count: u64,
) -> Result<(Vec<FitnessRecord>, Vec<VacantInjury>)> {
    let Some(size) = count
        .checked_mul(FITNESS_SIZE as u64)
        .filter(|size| *size <= block.size)
    else {
        return Ok((Vec::new(), Vec::new()));
    };
    let mut records = Vec::new();
    let mut recognized = true;
    visit_rows::<FITNESS_SIZE>(input, Block { size, ..block }, |offset, row| {
        let values = [8, 10].map(|i| i16::from_le_bytes([row[i], row[i + 1]]));
        let ordinal = i16::from_le_bytes([row[0], row[1]]);
        let year = i16::from_le_bytes([row[2], row[3]]);
        recognized &= (0..366).contains(&ordinal)
            && (1..=9999).contains(&year)
            && u32_at(row, 4) <= 1
            && (0..=10_000).contains(&values[0]);
        if recognized {
            records.push(FitnessRecord {
                offset,
                values,
                injury_index: i32_at(row, INJURY_LINK_OFFSET as usize),
                can_add_injury: false,
                injury: None,
            });
        }
        Ok(())
    })?;
    if !recognized {
        return Ok((Vec::new(), Vec::new()));
    }
    let vacant = read_recoveries(input, block, size, &mut records)?;
    Ok((records, vacant))
}

fn read_recoveries(
    input: &mut BufReader<File>,
    block: Block,
    prefix_size: u64,
    fitness: &mut [FitnessRecord],
) -> Result<Vec<VacantInjury>> {
    let Some(start) = prefix_size
        .checked_add(4)
        .filter(|start| *start <= block.size)
    else {
        return Ok(Vec::new());
    };
    input.seek(SeekFrom::Start(block.offset + prefix_size))?;
    let mut count = [0; 4];
    input.read_exact(&mut count)?;
    let count = u64::from(u32::from_le_bytes(count));
    let Some(size) = count
        .checked_mul(INJURY_SIZE as u64)
        .filter(|size| *size <= block.size - start)
    else {
        return Ok(Vec::new());
    };
    let Some(queued) = recovery_queue(input, block, start + size, fitness.len())? else {
        return Ok(Vec::new());
    };
    let mut owners = HashMap::new();
    for (ordinal, record) in fitness.iter_mut().enumerate() {
        record.can_add_injury = record.injury_index == -1 && !queued.contains(&ordinal);
        if let Ok(index) = u64::try_from(record.injury_index)
            && index < count
        {
            owners
                .entry(index)
                .and_modify(|unique| *unique = None)
                .or_insert(Some(ordinal));
        }
    }
    let injuries = Block {
        offset: block.offset + start,
        size,
    };
    let mut vacant = Vec::new();
    visit_rows::<INJURY_SIZE>(input, injuries, |offset, row| {
        let index = (offset - injuries.offset) / INJURY_SIZE as u64;
        if row[0] == u8::MAX && !owners.contains_key(&index) {
            vacant.push(VacantInjury {
                index: index as i32,
                offset,
                bytes: *row,
            });
            return Ok(());
        }
        let Some(&Some(owner)) = owners.get(&index) else {
            return Ok(());
        };
        let [full, light, full_days, light_days] =
            [40, 42, 44, 46].map(|field| i16::from_le_bytes([row[field], row[field + 1]]));
        let elapsed = i32::from(full) - i32::from(full_days);
        if row[0] < 0x51
            && !queued.contains(&owner)
            && Date::decode(row[32..40].try_into().unwrap()).is_some()
            && (0..=full).contains(&light)
            && full_days > 0
            && elapsed >= 0
            && i32::from(light) - i32::from(light_days) == elapsed
        {
            fitness[owner].injury = Some(InjuryRecord {
                offset,
                elapsed: elapsed as i16,
                recovery: InjuryRecovery {
                    kind: row[0],
                    full_days,
                    light_days,
                },
            });
        }
        Ok(())
    })?;
    Ok(vacant)
}

fn recovery_queue(
    input: &mut BufReader<File>,
    block: Block,
    start: u64,
    staff_count: usize,
) -> Result<Option<std::collections::HashSet<usize>>> {
    use std::collections::HashSet;
    const QUEUE_SIZE: usize = 22;
    if block.size - start < 10 {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(block.offset + start))?;
    let mut count = [0; 4];
    input.read_exact(&mut count)?;
    let queue_size = u64::from(u32::from_le_bytes(count)) * QUEUE_SIZE as u64;
    if queue_size > block.size - start - 10 {
        return Ok(None);
    }
    let outbreaks = start + 4 + queue_size;
    input.seek(SeekFrom::Start(block.offset + outbreaks))?;
    input.read_exact(&mut count)?;
    let outbreak_size = u64::from(u32::from_le_bytes(count)) * 17;
    if outbreak_size > block.size - outbreaks - 6 {
        return Ok(None);
    }
    let matches = outbreaks + 4 + outbreak_size;
    input.seek(SeekFrom::Start(block.offset + matches))?;
    let mut count = [0; 2];
    input.read_exact(&mut count)?;
    if u64::from(u16::from_le_bytes(count)) * 6 != block.size - matches - 2 {
        return Ok(None);
    }
    let mut queued = HashSet::new();
    let mut recognized = true;
    visit_rows::<QUEUE_SIZE>(
        input,
        Block {
            offset: block.offset + start + 4,
            size: queue_size,
        },
        |_, row| {
            let owner = u32_at(row, 8) as usize;
            recognized &= owner < staff_count;
            if recognized {
                queued.insert(owner);
            }
            Ok(())
        },
    )?;
    visit_rows::<6>(
        input,
        Block {
            offset: block.offset + matches + 2,
            size: block.size - matches - 2,
        },
        |_, row| {
            let owner = u32_at(row, 0) as usize;
            recognized &= owner < staff_count;
            if recognized {
                queued.insert(owner);
            }
            Ok(())
        },
    )?;
    Ok(recognized.then_some(queued))
}
