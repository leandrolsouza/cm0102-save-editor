use crate::{
    Block, Result,
    date::Date,
    i32_at, invalid,
    session::visit_rows,
    transfers::{ExistingTransferChange, PlannedTransfer, copy_bytes, copy_until},
    u32_at,
};
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read, Seek, SeekFrom, Write},
};

pub(crate) const CONTRACT_SIZE: usize = 80;
pub(crate) const TERMS_OFFSET: u64 = 12;
pub(crate) const TERMS_SIZE: usize = 42;
pub(crate) const LOAN_END_OFFSET: u64 = 45;
pub(crate) const LOAN_WAGE_SHARE_OFFSET: u64 = 54;
pub(crate) const LOAN_CUP_OFFSET: u64 = 28;
pub(crate) const LOAN_PARENT_OFFSET: u64 = 29;
pub(crate) const CONTRACT_FLAGS_OFFSET: u64 = 53;
pub(crate) const SHIRT_OFFSET: u64 = 58;
pub(crate) const TRANSFER_OFFSET: u64 = 78;
pub(crate) const ROLE_OFFSET: u64 = 79;
pub(crate) const SCHEDULED_SLOT_OFFSET: u64 = 74;
const PART_TIME: u8 = 0x80;
const CONTRACT_AUXILIARY: u8 = 0x40;
const CONTRACT_KIND: u8 = 0x3f;
const ROLLING: u8 = 1;
const FIXED_TERM: u8 = 2;
const TRIAL: u8 = 5;
const MAX_TRIAL_DAYS: i32 = 28;
const LOAN: u8 = 6;
const ENDING_LOAN: u8 = 7;
pub(crate) const LINK_START: u64 = 4007;
pub(crate) const LINK_SIZE: usize = 79;
pub(crate) const MAX_WAGE: i32 = i32::MAX / 52;
const NEGOTIATION_SIZE: usize = 111;
const NEGOTIATION_DATE: usize = 81;
const NEGOTIATION_SLOT: usize = 89;
const NEGOTIATION_VALUE: usize = 93;

#[derive(Clone, Copy)]
pub(crate) struct AgreedTerms {
    pub wage: Option<i32>,
    pub fixed_end: Option<Date>,
    pub position: u64,
    pub native: bool,
    pub reference: u32,
}

pub(crate) struct AcceptedOffers {
    pub block: Block,
    pub entry_offset: u64,
    count_position: u64,
    count: u16,
    owners: HashMap<i32, usize>,
    agreed_terms: HashMap<(i32, i32, u32), Option<AgreedTerms>>,
    active: Block,
}

pub(crate) struct ContractExpansion<'a> {
    pub first_slot: u32,
    pub deals: &'a [PlannedTransfer],
    pub active_records: &'a [[u8; CONTRACT_SIZE]],
    pub existing: &'a [ExistingTransferChange],
}

pub struct NewLoanRequest<'a> {
    pub club_id: i32,
    pub end: &'a str,
    pub wage_share: i32,
    pub allow_cup_matches: bool,
    pub allow_parent_matches: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct PlannedLoan {
    pub destination: i32,
    pub end: Date,
    pub wage_share: i32,
    pub allow_cup_matches: bool,
    pub allow_parent_matches: bool,
}

impl AcceptedOffers {
    pub fn read(
        input: &mut BufReader<File>,
        block: Block,
        entry_offset: u64,
    ) -> Result<Option<Self>> {
        let Some(active) = contract_table(input, block)? else {
            return Ok(None);
        };
        let end = block.offset + block.size;
        let active_end = active.offset + active.size;
        if end - active_end < 13 {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(active_end))?;
        let mut decisions = [0; 4];
        input.read_exact(&mut decisions)?;
        let decisions = u64::from(u32::from_le_bytes(decisions));
        let Some(count_position) = active_end
            .checked_add(8 + decisions * 14)
            .filter(|&pos| pos <= end - 5)
        else {
            return Ok(None);
        };
        input.seek(SeekFrom::Start(count_position))?;
        let mut owners = HashMap::new();
        let mut agreed_terms = HashMap::new();
        let mut counts = [0; 2];
        for (catalog, count) in counts.iter_mut().enumerate() {
            let position = input.stream_position()?;
            if position > end - 2 {
                return Ok(None);
            }
            let mut bytes = [0; 2];
            input.read_exact(&mut bytes)?;
            *count = u16::from_le_bytes(bytes);
            if *count > i16::MAX as u16
                || u64::from(*count) * NEGOTIATION_SIZE as u64 > end - position - 2
            {
                return Ok(None);
            }
            let mut row = [0; NEGOTIATION_SIZE];
            for index in 0..*count {
                input.read_exact(&mut row)?;
                *owners.entry(i32_at(&row, 0)).or_default() += 1;
                if catalog == 0
                    && let Some((owner, club, slot, mut terms)) = accepted_terms(&row)
                {
                    terms.position = position + 2 + u64::from(index) * NEGOTIATION_SIZE as u64;
                    agreed_terms
                        .entry((owner, club, slot))
                        .and_modify(|terms| *terms = None)
                        .or_insert(Some(terms));
                }
            }
        }
        if input.stream_position()? != end - 1 {
            return Ok(None);
        }
        Ok(Some(Self {
            block,
            entry_offset,
            count_position,
            count: counts[0],
            owners,
            agreed_terms,
            active,
        }))
    }

    pub fn contains(&self, staff: i32) -> bool {
        self.owners.contains_key(&staff)
    }

    pub fn agreed_terms(&self, staff: i32, club: i32, slot: u32) -> Option<AgreedTerms> {
        self.agreed_terms
            .get(&(staff, club, slot))
            .copied()
            .flatten()
    }

    pub fn unique_agreed_terms(&self, staff: i32, club: i32, slot: u32) -> Option<AgreedTerms> {
        (self.owners.get(&staff) == Some(&1))
            .then(|| self.agreed_terms(staff, club, slot))
            .flatten()
    }

    pub fn has_room(&self, staged: usize) -> bool {
        usize::from(self.count).saturating_add(staged) < i16::MAX as usize
    }

    pub fn next_active_index(&self, extra: usize) -> Result<u32> {
        (self.active.size / CONTRACT_SIZE as u64)
            .checked_add(extra as u64)
            .and_then(|index| i32::try_from(index).ok())
            .map(|index| index as u32)
            .ok_or_else(|| invalid("A tabela de contratos atingiu o limite do jogo."))
    }

    pub fn extend(
        &self,
        source: &mut BufReader<File>,
        output: &mut File,
        offset: u64,
        expansion: ContractExpansion<'_>,
    ) -> Result<Block> {
        let ContractExpansion {
            first_slot,
            deals,
            active_records,
            existing,
        } = expansion;
        let removed = existing
            .iter()
            .filter(|change| change.update.is_none())
            .map(|change| 1 + usize::from(change.exchange.is_some()))
            .sum::<usize>();
        let added = deals
            .iter()
            .map(PlannedTransfer::contract_count)
            .sum::<usize>();
        let size = self
            .block
            .size
            .checked_sub(removed as u64 * NEGOTIATION_SIZE as u64)
            .and_then(|size| {
                size.checked_add(
                    added as u64 * NEGOTIATION_SIZE as u64
                        + active_records.len() as u64 * CONTRACT_SIZE as u64,
                )
            })
            .ok_or_else(|| invalid("Tamanho inválido para o bloco de contratos."))?;
        if offset > u64::from(u32::MAX) || size > u64::from(u32::MAX) {
            return Err(invalid(
                "O bloco de contratos ficaria fora dos limites do índice.",
            ));
        }
        let count = usize::from(self.count) - removed + added;
        if count > i16::MAX as usize {
            return Err(invalid(
                "O catálogo de ofertas contratuais atingiu o limite do jogo.",
            ));
        }
        source.seek(SeekFrom::Start(self.block.offset))?;
        output.seek(SeekFrom::Start(offset))?;
        let inserted_active_records =
            offset + (self.active.offset + self.active.size - self.block.offset);
        if !active_records.is_empty() {
            copy_bytes(source, output, self.active.offset - self.block.offset - 4)?;
            output.write_all(&self.next_active_index(active_records.len())?.to_le_bytes())?;
            source.seek(SeekFrom::Start(self.active.offset))?;
            copy_bytes(source, output, self.active.size)?;
            for record in active_records {
                output.write_all(record)?;
            }
        }
        let position = source.stream_position()?;
        copy_bytes(source, output, self.count_position - position)?;
        output.write_all(&(count as u16).to_le_bytes())?;
        let entries_end = self.count_position + 2 + u64::from(self.count) * NEGOTIATION_SIZE as u64;
        source.seek(SeekFrom::Start(self.count_position + 2))?;
        let mut by_position: Vec<_> = existing
            .iter()
            .flat_map(|change| {
                change
                    .contracts()
                    .map(move |(link, update)| (link, update, change))
            })
            .collect();
        by_position.sort_unstable_by_key(|(link, _, _)| link.position);
        for &(link, update, change) in &by_position {
            copy_until(source, output, link.position)?;
            let mut row = [0; NEGOTIATION_SIZE];
            source.read_exact(&mut row)?;
            if !accepted_terms(&row).is_some_and(|(owner, club, slot, terms)| {
                owner == link.owner
                    && club == link.destination
                    && slot == change.slot
                    && terms.reference == link.reference
            }) {
                return Err(invalid("O contrato acertado de origem mudou."));
            }
            if let Some(deal) = change.update {
                let terms = update
                    .ok_or_else(|| invalid("O acordo atualizado está sem um dos contratos."))?;
                row[4..8].copy_from_slice(&terms.destination.to_le_bytes());
                row[12..16].copy_from_slice(&terms.wage.to_le_bytes());
                if deal.date != change.original_date {
                    row[37..45].copy_from_slice(&deal.date.encode());
                }
                if Date::decode(row[45..53].try_into().unwrap()) != Some(terms.contract_end) {
                    row[45..53].copy_from_slice(&terms.contract_end.encode());
                }
                output.write_all(&row)?;
            }
        }
        copy_until(source, output, entries_end)?;
        let inserted = output.stream_position()?;
        for (index, deal) in deals.iter().enumerate() {
            for row in accepted_records(deal, first_slot + index as u32) {
                output.write_all(&row)?;
            }
        }
        copy_bytes(
            source,
            output,
            self.block.offset + self.block.size - entries_end,
        )?;
        output.seek(SeekFrom::Start(inserted))?;
        for (index, deal) in deals.iter().enumerate() {
            for expected in accepted_records(deal, first_slot + index as u32) {
                let mut row = [0; NEGOTIATION_SIZE];
                output.read_exact(&mut row)?;
                if row != expected {
                    return Err(invalid("A verificação dos novos contratos falhou."));
                }
            }
        }
        output.seek(SeekFrom::Start(inserted_active_records))?;
        for record in active_records {
            let mut bytes = [0; CONTRACT_SIZE];
            output.read_exact(&mut bytes)?;
            if &bytes != record {
                return Err(invalid("A verificação dos novos contratos ativos falhou."));
            }
        }
        let block = Block { offset, size };
        if !existing.is_empty() {
            let verified = Self::read(
                &mut BufReader::new(output.try_clone()?),
                block,
                self.entry_offset,
            )?
            .ok_or_else(|| invalid("A verificação dos contratos acertados falhou."))?;
            for (link, update, change) in by_position {
                let valid = match update {
                    Some(terms_after) => verified
                        .unique_agreed_terms(link.owner, terms_after.destination, change.slot)
                        .is_some_and(|terms| {
                            terms.reference == link.reference
                                && terms.wage == Some(terms_after.wage)
                                && terms.fixed_end == Some(terms_after.contract_end)
                        }),
                    None => !verified.contains(link.owner),
                };
                if !valid {
                    return Err(invalid("A verificação dos contratos acertados falhou."));
                }
            }
        }
        Ok(block)
    }
}

pub(crate) fn loan_record(owner: i32, today: Date, loan: PlannedLoan) -> [u8; CONTRACT_SIZE] {
    let wage = loan.wage_share.to_le_bytes();
    let mut row = [0; CONTRACT_SIZE];
    row[..4].copy_from_slice(&owner.to_le_bytes());
    row[4..8].copy_from_slice(&loan.destination.to_le_bytes());
    row[12..16].copy_from_slice(&wage);
    row[16..28].fill(0xff);
    row[28] = u8::from(loan.allow_cup_matches);
    row[29] = u8::from(loan.allow_parent_matches);
    row[37..45].copy_from_slice(&today.encode());
    row[45..53].copy_from_slice(&loan.end.encode());
    row[53] = LOAN;
    row[54..58].copy_from_slice(&wage);
    row[74..78].fill(0xff);
    row[78] = 4;
    row[79] = 10;
    row
}

fn accepted_records(
    deal: &PlannedTransfer,
    slot: u32,
) -> impl Iterator<Item = [u8; NEGOTIATION_SIZE]> {
    std::iter::once(accepted_record(deal, slot)).chain(deal.exchange.map(|exchange| {
        accepted_record(
            &PlannedTransfer {
                owner: exchange.owner,
                destination: exchange.destination,
                wage: exchange.wage,
                contract_end: exchange.contract_end,
                ..*deal
            },
            slot,
        )
    }))
}

fn accepted_record(deal: &PlannedTransfer, slot: u32) -> [u8; NEGOTIATION_SIZE] {
    let mut row = [0; NEGOTIATION_SIZE];
    row[..4].copy_from_slice(&deal.owner.to_le_bytes());
    row[4..8].copy_from_slice(&deal.destination.to_le_bytes());
    // A transfer fee belongs to the deal between clubs, with no signing payment.
    row[12..16].copy_from_slice(&deal.wage.to_le_bytes());
    row[16..28].fill(0xff);
    row[37..45].copy_from_slice(&deal.date.encode());
    row[45..53].copy_from_slice(&deal.contract_end.encode());
    row[53] = 2;
    row[74..78].fill(0xff);
    row[79] = 0x2a;
    row[NEGOTIATION_DATE..NEGOTIATION_SLOT].copy_from_slice(&deal.booked_on.encode());
    row[NEGOTIATION_SLOT..NEGOTIATION_VALUE].copy_from_slice(&slot.to_le_bytes());
    row[NEGOTIATION_VALUE..97].copy_from_slice(&slot.to_le_bytes());
    row[97] = 11;
    row[98] = 1;
    row[99..103].fill(0xff);
    row
}

fn accepted_terms(row: &[u8; NEGOTIATION_SIZE]) -> Option<(i32, i32, u32, AgreedTerms)> {
    let contract_kind = row[53] & CONTRACT_KIND;
    if row[97] != 11 || row[98] != 1 || !matches!(contract_kind, ROLLING | FIXED_TERM) {
        return None;
    }
    let owner = i32_at(row, 0);
    let club = i32_at(row, 4);
    let wage = i32_at(row, 12);
    let fixed_end = (contract_kind == FIXED_TERM)
        .then(|| Date::decode(row[45..53].try_into().unwrap()))
        .flatten();
    // Older editor exports stored this date and both matching integers one byte early.
    let legacy_slot = u32_at(row, NEGOTIATION_SLOT - 1);
    let legacy = row[96] == 0
        && legacy_slot == u32_at(row, NEGOTIATION_VALUE - 1)
        && row[80..88] == row[37..45]
        && Date::decode(row[80..88].try_into().unwrap()).is_some();
    let slot = if legacy {
        legacy_slot
    } else {
        u32_at(row, NEGOTIATION_SLOT)
    };
    Some((
        owner,
        club,
        slot,
        AgreedTerms {
            wage: (wage >= 0).then_some(wage),
            fixed_end,
            position: 0,
            native: !legacy,
            reference: u32_at(
                row,
                if legacy {
                    NEGOTIATION_VALUE - 1
                } else {
                    NEGOTIATION_VALUE
                },
            ),
        },
    ))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractTerms {
    pub wage: i32,
    pub bonuses: [i32; 3],
    pub clauses: [bool; 4],
    pub release_fee: i32,
    pub starts_on: Option<String>,
    pub ends_on: Option<String>,
    pub part_time: bool,
    pub rolling: bool,
    pub trial: bool,
}

pub struct LoanContract {
    pub club: String,
    pub starts_on: String,
    pub ends_on: String,
    pub pending_end: Option<String>,
    pub editable: bool,
    pub early_return_on: Option<String>,
    pub return_scheduled: bool,
    pub pending_return: bool,
    pub wage_share: Option<i32>,
    pub allow_cup_matches: bool,
    pub allow_parent_matches: bool,
    pub wage_share_editable: bool,
    pub pending_options: LoanOptions,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoanOptions {
    pub wage_share: Option<i32>,
    pub allow_cup_matches: Option<bool>,
    pub allow_parent_matches: Option<bool>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ContractState {
    pub concerns: u64,
    pub offset: u64,
    owner: i32,
    pub club: i32,
    pub shirt: i8,
    pub transfer: u8,
    pub role: u8,
    pub terms: Option<ContractRecord>,
    pub ends_on: Option<Date>,
    pub flags: u8,
    pub league_appearances: i16,
    pub scheduled_slot: Option<u32>,
    pub loan_period: Option<LoanPeriod>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct LoanPeriod {
    pub start: Date,
    pub end: Date,
    pub original_end: [u8; 8],
    pub wage_share: i32,
    pub additional_wage_share: i32,
    pub cup_matches: u8,
    pub parent_matches: u8,
}

#[derive(Debug, Default)]
pub(crate) struct PlayerContracts {
    pub current: Option<ContractState>,
    pub primary: Option<ContractState>,
    pub loan: Option<ContractState>,
}

impl ContractState {
    fn is_loan(self) -> bool {
        matches!(self.flags & CONTRACT_KIND, LOAN | ENDING_LOAN)
    }

    pub fn ending_loan(self) -> bool {
        self.flags & CONTRACT_KIND == ENDING_LOAN
    }

    pub fn unflagged_fixed_term(self) -> bool {
        self.flags & !PART_TIME == FIXED_TERM
    }

    pub fn duration_available(self) -> bool {
        matches!(self.flags & CONTRACT_KIND, ROLLING | FIXED_TERM)
            && self.flags & CONTRACT_AUXILIARY == 0
            && self.terms.is_some_and(|record| record.dates_editable)
    }

    pub fn early_return_flags(self) -> u8 {
        (self.flags & 0xc7) | ENDING_LOAN
    }

    pub fn number(self) -> Option<u8> {
        let number = self.shirt.unsigned_abs();
        (number <= 50).then_some(number)
    }

    pub fn number_byte(self, number: u8) -> u8 {
        let number = number as i8;
        if self.shirt <= 0 {
            -number as u8
        } else {
            number as u8
        }
    }

    pub fn transfer_status(self) -> Option<u8> {
        matches!(self.transfer, 4..=6).then_some(self.transfer & 3)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ContractRecord {
    pub raw: [u8; TERMS_SIZE],
    pub dates_editable: bool,
}

impl ContractRecord {
    pub(crate) fn release_clause_flags(raw: &[u8; TERMS_SIZE]) -> [u8; 4] {
        raw[16..20].try_into().unwrap()
    }

    pub fn terms(raw: [u8; TERMS_SIZE]) -> ContractTerms {
        ContractTerms {
            wage: i32_at(&raw, 0),
            bonuses: [4, 8, 12].map(|offset| i32_at(&raw, offset)),
            clauses: Self::release_clause_flags(&raw).map(|flag| flag != 0),
            release_fee: i32_at(&raw, 21),
            starts_on: Date::decode(raw[25..33].try_into().unwrap()).map(Date::iso),
            ends_on: Date::decode(raw[33..41].try_into().unwrap()).map(Date::iso),
            part_time: raw[41] & PART_TIME != 0,
            rolling: raw[41] & CONTRACT_KIND == ROLLING,
            trial: raw[41] & CONTRACT_KIND == TRIAL,
        }
    }

    pub fn prepare_trial_end(self, value: &str, today: Option<Date>) -> Result<[u8; TERMS_SIZE]> {
        let error = |message| invalid(message).at("trial-end");
        let start = Date::decode(self.raw[25..33].try_into().unwrap());
        let end = Date::decode(self.raw[33..41].try_into().unwrap());
        let (Some(start), Some(end), Some(today)) = (start, end, today) else {
            return Err(error("As datas do período de teste estão indisponíveis."));
        };
        if self.raw[41] & CONTRACT_KIND != TRIAL
            || !self.dates_editable
            || start > today
            || end <= today
        {
            return Err(error("O período de teste está indisponível para edição."));
        }
        let target = Date::parse(value)
            .map_err(|_| error("Informe uma data válida para o fim do teste."))?;
        if target == end {
            return Ok(self.raw);
        }
        if target <= today || target.days_since(start) > MAX_TRIAL_DAYS {
            return Err(error(
                "Escolha uma data futura, até 28 dias após o início do teste.",
            ));
        }
        let mut raw = self.raw;
        raw[33..41].copy_from_slice(&target.encode());
        Ok(raw)
    }

    pub fn prepare(self, after: ContractTerms, current: Option<Date>) -> Result<[u8; TERMS_SIZE]> {
        let before = Self::terms(self.raw);
        if before.trial || after.trial {
            return Err(invalid("Use o campo de término do período de teste.").at("trial-end"));
        }
        let mut raw = self.raw;
        if after.wage != before.wage {
            if !(0..=MAX_WAGE).contains(&after.wage) {
                return Err(invalid(format!(
                    "O salário deve ficar entre £0 e £{MAX_WAGE} por semana."
                ))
                .at("contract-wage"));
            }
            raw[0..4].copy_from_slice(&after.wage.to_le_bytes());
        }
        for (index, value) in after.bonuses.into_iter().enumerate() {
            if value != before.bonuses[index] {
                if value < -1 {
                    return Err(
                        invalid("Informe um bônus em libras ou use −1 para removê-lo.")
                            .at(format!("contract-bonus-{index}")),
                    );
                }
                let offset = 4 + index * 4;
                raw[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
            }
        }
        if after.clauses != before.clauses || after.release_fee != before.release_fee {
            for (index, flag) in after.clauses.into_iter().enumerate() {
                if flag != before.clauses[index] {
                    if raw[16 + index] > 1 {
                        return Err(invalid("A cláusula já foi acionada nesta carreira."));
                    }
                    raw[16 + index] = u8::from(flag);
                }
            }
            if after.clauses[1] {
                if after.clauses[0] || after.clauses[2] || after.clauses[3] || raw[20] != 0 {
                    return Err(invalid(
                        "A cláusula de valor mínimo deve ser a única cláusula de rescisão.",
                    )
                    .at("contract-clause-1"));
                }
                if after.release_fee <= 0 {
                    return Err(
                        invalid("Informe um valor positivo para a cláusula de rescisão.")
                            .at("contract-release_fee"),
                    );
                }
            } else if after.release_fee != before.release_fee
                && (after.release_fee < 0 || !after.clauses.into_iter().any(|flag| flag))
            {
                return Err(invalid(
                    "Ative uma cláusula de rescisão e informe um valor igual ou maior que zero.",
                )
                .at("contract-release_fee"));
            }
            raw[21..25].copy_from_slice(&after.release_fee.to_le_bytes());
        }
        if after.part_time != before.part_time {
            raw[41] = (raw[41] & !PART_TIME) | (u8::from(after.part_time) * PART_TIME);
        }
        if after.rolling != before.rolling {
            let kind = if after.rolling { ROLLING } else { FIXED_TERM };
            raw[41] = (raw[41] & !CONTRACT_KIND) | kind;
        }
        if after.starts_on != before.starts_on
            || after.ends_on != before.ends_on
            || after.rolling != before.rolling
        {
            let Some(current) = current.filter(|_| self.dates_editable) else {
                return Err(
                    invalid("As datas deste contrato estão indisponíveis para edição.").at(
                        if after.rolling != before.rolling {
                            "contract-duration"
                        } else {
                            "profile-contract"
                        },
                    ),
                );
            };
            let parse = |value: Option<&str>| {
                Date::parse(value.unwrap_or_default())
                    .map_err(|_| invalid("Informe datas válidas para o contrato."))
            };
            let start = parse(after.starts_on.as_deref())
                .map_err(|error| error.at("contract-starts_on"))?;
            let end =
                parse(after.ends_on.as_deref()).map_err(|error| error.at("contract-ends_on"))?;
            if start > current || start >= end {
                return Err(invalid(
                    "O início do contrato deve ser anterior ao término e não pode estar no futuro.",
                )
                .at(if start > current {
                    "contract-starts_on"
                } else {
                    "contract-ends_on"
                }));
            }
            if (after.ends_on != before.ends_on || before.rolling && !after.rolling)
                && !(1..=i32::from(i16::MAX)).contains(&end.days_since(current))
            {
                return Err(invalid(
                    "O término do contrato deve ficar entre 1 e 32767 dias após a data da carreira.",
                ).at("contract-ends_on"));
            }
            if after.starts_on != before.starts_on {
                raw[25..33].copy_from_slice(&start.encode());
            }
            if after.ends_on != before.ends_on {
                raw[33..41].copy_from_slice(&end.encode());
            }
        }
        Ok(raw)
    }
}

#[derive(Default)]
pub(crate) struct Contracts {
    records: Vec<Option<ContractState>>,
    by_club: HashMap<(i32, i32), Option<usize>>,
}

impl Contracts {
    fn linked(&self, staff: i32, index: i32) -> Option<ContractState> {
        usize::try_from(index)
            .ok()
            .and_then(|index| self.records.get(index).copied().flatten())
            .filter(|record| record.owner == staff)
    }

    pub fn is_inbound_loan(&self, staff: i32, club: i32, [primary, loan]: [i32; 2]) -> bool {
        self.linked(staff, loan)
            .is_some_and(|record| record.is_loan() && record.club == club)
            && self
                .linked(staff, primary)
                .is_none_or(|record| record.club != club)
    }

    pub fn resolve(&self, staff: i32, club: i32, links: Option<[i32; 2]>) -> PlayerContracts {
        let Some([primary, loan]) = links else {
            let current = self
                .by_club
                .get(&(staff, club))
                .copied()
                .flatten()
                .and_then(|index| self.records[index]);
            return PlayerContracts {
                primary: current.filter(|record| !record.is_loan()),
                current,
                loan: None,
            };
        };
        let primary = self
            .linked(staff, primary)
            .filter(|record| !record.is_loan());
        let loan = self
            .linked(staff, loan)
            .filter(|record| record.is_loan() && record.club == club);
        let current = loan.or(primary.filter(|record| record.club == club));
        PlayerContracts {
            current,
            primary,
            loan: loan.filter(|record| primary.is_some_and(|parent| parent.club != record.club)),
        }
    }
}

pub(crate) fn read_contract_links(
    input: &mut BufReader<File>,
    block: Block,
    staff_count: u64,
    retirement_flags: &mut Vec<u8>,
    concern_links: &mut Vec<[(i32, u32); 2]>,
) -> Result<Option<Vec<[i32; 2]>>> {
    let start = LINK_START;
    let Some(size) = staff_count.checked_mul(LINK_SIZE as u64).filter(|size| {
        start
            .checked_add(*size)
            .is_some_and(|end| end <= block.size)
    }) else {
        return Ok(None);
    };
    input.seek(SeekFrom::Start(block.offset + LINK_START - 4))?;
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    if u64::from(u32::from_le_bytes(bytes)) != staff_count {
        return Ok(None);
    }
    let mut links = Vec::new();
    visit_rows::<LINK_SIZE>(
        input,
        Block {
            offset: block.offset + start,
            size,
        },
        |_, row| {
            links.push([i32_at(row, 0), i32_at(row, 4)]);
            retirement_flags.push(row[11]);
            concern_links.push([39, 59].map(|at| (i32_at(row, at), u32_at(row, at + 16))));
            Ok(())
        },
    )?;
    Ok(Some(links))
}

pub(crate) fn contract_table(input: &mut BufReader<File>, block: Block) -> Result<Option<Block>> {
    if block.size < 8 {
        return Ok(None);
    }
    input.seek(SeekFrom::Start(block.offset))?;
    let mut header = [0; 8];
    input.read_exact(&mut header)?;
    let descriptors = u64::from(u32_at(&header, 0));
    let Some(start) = descriptors
        .checked_mul(21)
        .and_then(|size| size.checked_add(8))
        .filter(|start| *start <= block.size)
    else {
        return Ok(None);
    };
    let mut count = u32_at(&header, 4);
    if descriptors != 0 {
        input.seek(SeekFrom::Start(block.offset + start - 4))?;
        let mut bytes = [0; 4];
        input.read_exact(&mut bytes)?;
        count = u32::from_le_bytes(bytes);
    }
    let Some(size) = u64::from(count)
        .checked_mul(CONTRACT_SIZE as u64)
        .filter(|size| *size <= block.size - start)
    else {
        return Ok(None);
    };
    Ok(Some(Block {
        offset: block.offset + start,
        size,
    }))
}

pub(crate) fn read_contracts(input: &mut BufReader<File>, block: Block) -> Result<Contracts> {
    let mut contracts = Contracts::default();
    let Some(table) = contract_table(input, block)? else {
        return Ok(contracts);
    };
    visit_rows::<CONTRACT_SIZE>(input, table, |offset, row| {
        let key = (i32_at(row, 0), i32_at(row, 4));
        if key.0 >= 0 && key.1 >= 0 {
            let terms =
                matches!(row[53] & CONTRACT_KIND, ROLLING | FIXED_TERM | TRIAL).then(|| {
                    ContractRecord {
                        raw: row[12..54].try_into().unwrap(),
                        dates_editable: row[73] == 0
                            && i32_at(row, 74) == -1
                            && [37, 45].into_iter().all(|position| {
                                Date::decode(row[position..position + 8].try_into().unwrap())
                                    .is_some()
                            }),
                    }
                });
            let start = Date::decode(row[37..45].try_into().unwrap());
            let end_bytes: [u8; 8] = row[45..53].try_into().unwrap();
            let ends_on = Date::decode(end_bytes);
            let loan_period = match (row[53] & CONTRACT_KIND, start, ends_on) {
                (LOAN | ENDING_LOAN, Some(start), Some(end)) if end >= start => Some(LoanPeriod {
                    start,
                    end,
                    original_end: end_bytes,
                    wage_share: i32_at(row, 12),
                    additional_wage_share: i32_at(row, LOAN_WAGE_SHARE_OFFSET as usize),
                    cup_matches: row[LOAN_CUP_OFFSET as usize],
                    parent_matches: row[LOAN_PARENT_OFFSET as usize],
                }),
                _ => None,
            };
            let ordinal = contracts.records.len();
            contracts
                .by_club
                .entry(key)
                .and_modify(|unique| *unique = None)
                .or_insert(Some(ordinal));
            contracts.records.push(Some(ContractState {
                offset,
                concerns: u64::from(u32_at(row, 64)) | (u64::from(u32_at(row, 69)) << 32),
                owner: key.0,
                club: key.1,
                shirt: row[SHIRT_OFFSET as usize] as i8,
                transfer: row[TRANSFER_OFFSET as usize],
                role: row[ROLE_OFFSET as usize],
                terms,
                ends_on,
                flags: row[53],
                league_appearances: i16::from_le_bytes([row[59], row[60]]),
                scheduled_slot: (row[73] != 0).then(|| u32_at(row, SCHEDULED_SLOT_OFFSET as usize)),
                loan_period,
            }));
        } else {
            contracts.records.push(None);
        }
        Ok(())
    })?;
    Ok(contracts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_the_link_in_current_and_older_agreed_contracts() {
        let deal = PlannedTransfer {
            kind: Default::default(),
            owner: 12,
            destination: 17,
            booked_on: Date::parse("2002-05-22").unwrap(),
            date: Date::parse("2002-05-23").unwrap(),
            fee: 4_000,
            conditions: Default::default(),
            exchange: None,
            wage: 1_500,
            contract_end: Date::parse("2005-06-30").unwrap(),
        };
        let slot = 775_u32;
        let mut native = accepted_record(&deal, slot);
        assert_eq!(&native[81..89], &deal.booked_on.encode());
        assert_eq!(u32_at(&native, 89), slot);
        assert_eq!(u32_at(&native, 93), slot);
        native[93..97].copy_from_slice(&2_905_u32.to_le_bytes());
        let mut legacy = accepted_record(&deal, slot);
        legacy.copy_within(81..97, 80);
        legacy[80..88].copy_from_slice(&deal.date.encode());
        legacy[96] = 0;
        for row in [native, legacy] {
            let (owner, club, link, terms) = accepted_terms(&row).unwrap();
            assert_eq!((owner, club, link), (12, 17, slot));
            assert_eq!(
                (terms.wage, terms.fixed_end),
                (Some(1_500), Some(deal.contract_end))
            );
        }
        native[98] = 0;
        assert!(accepted_terms(&native).is_none());
    }

    #[test]
    fn prepares_only_changed_terms_and_preserves_staged_date_encoding() {
        let current = Date::parse("2001-07-14").unwrap();
        let mut bytes = [0; TERMS_SIZE];
        bytes[0..4].copy_from_slice(&17_000_i32.to_le_bytes());
        bytes[4..8].copy_from_slice(&(-1_i32).to_le_bytes());
        bytes[25..33].copy_from_slice(&Date::parse("1999-06-01").unwrap().encode());
        bytes[33..41].copy_from_slice(&Date::parse("2004-06-30").unwrap().encode());
        bytes[41] = 2;
        let contract = ContractRecord {
            raw: bytes,
            dates_editable: true,
        };
        let mut terms = ContractRecord::terms(bytes);
        assert_eq!(
            contract.prepare(terms.clone(), Some(current)).unwrap(),
            bytes
        );
        terms.part_time = true;
        terms.wage = 25_000;
        terms.bonuses[0] = 700;
        terms.clauses[1] = true;
        terms.release_fee = 30_000_000;
        terms.starts_on = Some("2000-02-29".into());
        terms.ends_on = Some("2006-06-30".into());
        let exported = contract.prepare(terms.clone(), Some(current)).unwrap();
        assert_eq!(ContractRecord::terms(exported), terms);
        assert_eq!(&exported[25..33], &[59, 0, 208, 7, 1, 0, 0, 0]);
        assert_eq!(exported[41], 130);
        assert_eq!(&exported[8..16], &bytes[8..16]);
        let mut invalid = terms.clone();
        invalid.clauses[3] = true;
        assert!(contract.prepare(invalid, Some(current)).is_err());
        let mut invalid = terms;
        invalid.ends_on = Some("2000-01-01".into());
        assert!(contract.prepare(invalid, Some(current)).is_err());
    }

    #[test]
    fn changes_duration_without_rewriting_part_time_flags_or_reference_dates() {
        let current = Date::parse("2001-07-14").unwrap();
        let mut raw = [0; TERMS_SIZE];
        raw[25..33].copy_from_slice(&Date::parse("2000-06-01").unwrap().encode());
        raw[33..41].copy_from_slice(&Date::parse("2004-06-30").unwrap().encode());
        raw[41] = 194;
        let fixed = ContractRecord {
            raw,
            dates_editable: true,
        };
        let mut terms = ContractRecord::terms(raw);
        terms.rolling = true;
        let changed = fixed.prepare(terms, Some(current)).unwrap();
        assert_eq!(&changed[..41], &raw[..41]);
        assert_eq!(changed[41], 193);
        let rolling = ContractRecord {
            raw: changed,
            dates_editable: true,
        };
        let mut terms = ContractRecord::terms(changed);
        terms.rolling = false;
        assert_eq!(rolling.prepare(terms.clone(), Some(current)).unwrap(), raw);
        let later = Date::parse("2004-07-01").unwrap();
        assert_eq!(
            rolling.prepare(terms, Some(later)).unwrap_err().field(),
            Some("contract-ends_on")
        );
    }

    #[test]
    fn changes_only_the_trial_end_and_checks_the_supported_period() {
        let today = Date::parse("2001-07-25").unwrap();
        let mut raw = [0xff; TERMS_SIZE];
        raw[25..33].copy_from_slice(&Date::parse("2001-07-18").unwrap().encode());
        raw[33..41].copy_from_slice(&Date::parse("2001-08-01").unwrap().encode());
        raw[41] = TRIAL;
        let trial = ContractRecord {
            raw,
            dates_editable: true,
        };
        let mut expected = raw;
        expected[33..41].copy_from_slice(&Date::parse("2001-07-26").unwrap().encode());
        assert_eq!(
            trial.prepare_trial_end("2001-07-26", Some(today)).unwrap(),
            expected
        );
        assert!(trial.prepare_trial_end("2001-08-15", Some(today)).is_ok());
        for date in ["2001-07-25", "2001-08-16", "2001-02-29"] {
            assert_eq!(
                trial
                    .prepare_trial_end(date, Some(today))
                    .unwrap_err()
                    .field(),
                Some("trial-end")
            );
        }
    }
}
