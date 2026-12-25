use crate::session::Patch;
use crate::{Block, Result, date::Date, i32_at, invalid, u32_at};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
};

const RECORD_SIZE: u64 = 9;
const MAX_COUNT: usize = i16::MAX as usize;
const OFFER_SIZE: usize = 65;
const OFFER_WITHOUT_LINKS: usize = OFFER_SIZE + 4;
const OFFER_WITH_SELF_LINK: usize = OFFER_SIZE + 8;
const EXCHANGE_SIZE: usize = 7;
const STAFF_INFO_SIZE: u64 = 8;
const CLUB_INFO_SIZE: usize = 16;
const DATED_OFFER_SIZE: usize = 12;
const WORK_PERMIT_SIZE: usize = 14;
const LEAGUE_BONUS: usize = 53;
const LEAGUE_GAMES: usize = 57;
pub(crate) const PAYMENT_MILESTONES: [u8; 6] = [1, 10, 20, 30, 40, 50];
const INTERNATIONAL_BONUS: usize = 58;
const INTERNATIONAL_GAMES: usize = 62;
const SELL_ON_PERCENT: usize = 63;
const INSTALLMENTS: usize = 64;
const PENDING_INSTALLMENT_SIZE: usize = 13;
const COMPLETED_CLAUSE_SIZE: usize = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletedTransferTerms {
    ResalePercent(u8),
    LeagueAppearances { amount: i32, games: u8 },
    InternationalAppearances { amount: i32, games: u8 },
}

impl CompletedTransferTerms {
    pub(crate) fn validate_resale(self, fee: i32) -> Result<()> {
        if let Self::ResalePercent(percent) = self
            && fee.checked_mul(i32::from(percent)).is_none()
        {
            return Err(invalid(
                "O valor da venda multiplicado pelo percentual de revenda excede o limite de cálculo do jogo.",
            ));
        }
        Ok(())
    }

    pub(crate) fn games(self) -> Option<u8> {
        match self {
            Self::ResalePercent(_) => None,
            Self::LeagueAppearances { games, .. }
            | Self::InternationalAppearances { games, .. } => Some(games),
        }
    }

    pub(crate) fn with_value(self, value: i32, revised_games: Option<u8>) -> Option<Self> {
        match self {
            Self::ResalePercent(_) => (revised_games.is_none() && (1..=100).contains(&value))
                .then_some(Self::ResalePercent(value as u8)),
            Self::LeagueAppearances { games, .. } => {
                (value > 0).then_some(Self::LeagueAppearances {
                    amount: value,
                    games: revised_games.unwrap_or(games),
                })
            }
            Self::InternationalAppearances { games, .. } => {
                (value > 0).then_some(Self::InternationalAppearances {
                    amount: value,
                    games: revised_games.unwrap_or(games),
                })
            }
        }
    }

    pub(crate) fn terms_patch(self, offset: u64, revised: Self) -> Patch {
        if let (Self::ResalePercent(before), Self::ResalePercent(after)) = (self, revised) {
            Patch::bytes(offset, [before], [after])
        } else {
            let bytes = |terms| match terms {
                Self::LeagueAppearances { amount, games }
                | Self::InternationalAppearances { amount, games } => {
                    let mut bytes = [0; 5];
                    bytes[..4].copy_from_slice(&amount.to_le_bytes());
                    bytes[4] = games;
                    bytes
                }
                Self::ResalePercent(_) => unreachable!(),
            };
            Patch::bytes(offset + 4, bytes(self), bytes(revised))
        }
    }
}

#[derive(Clone, Copy)]
enum ClauseTable {
    Resale,
    League,
    International,
}

#[derive(Clone, Copy)]
pub(crate) struct CompletedTransferClause {
    pub offset: u64,
    pub staff: i32,
    pub recipient: i32,
    pub buyer: Option<i32>,
    pub terms: CompletedTransferTerms,
    pub active: bool,
    pub international_baseline: Option<u8>,
}

impl CompletedTransferClause {
    pub fn allows_payment(self, games: u8, appearances: Option<i16>) -> bool {
        match appearances {
            Some(count) => self.milestones(count).any(|goal| goal == games),
            None => {
                self.terms.games() == Some(games) && self.milestones(0).any(|goal| goal == games)
            }
        }
    }

    pub fn milestones(self, appearances: i16) -> impl Iterator<Item = u8> {
        PAYMENT_MILESTONES.into_iter().filter(move |&games| {
            i16::from(games) > appearances
                && self
                    .international_baseline
                    .is_none_or(|base| base.checked_add(games).is_some())
        })
    }

    pub fn validate_caps(self, terms: CompletedTransferTerms, before: u8, after: u8) -> Result<()> {
        if let Some(base) = self.international_baseline
            && let CompletedTransferTerms::InternationalAppearances { games, .. } = terms
            && let Some(target) = base.checked_add(games)
            && PAYMENT_MILESTONES.contains(&games)
            && before != after
            && ((before >= base && after < base) || (before < target && after >= target))
        {
            return Err(invalid("O total pela seleção não pode ficar abaixo do registrado na transferência nem atingir ou ultrapassar uma meta de pagamento pendente.").at("international-caps"));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransferConditions {
    pub installments: i32,
    pub sell_on_percent: i32,
    pub league_bonus: i32,
    pub league_games: i32,
    pub international_bonus: i32,
    pub international_games: i32,
}

impl Default for TransferConditions {
    fn default() -> Self {
        Self {
            installments: 0,
            sell_on_percent: 0,
            league_bonus: 0,
            league_games: 10,
            international_bonus: 0,
            international_games: 10,
        }
    }
}

impl TransferConditions {
    pub(crate) fn validate_caps(self, caps: u8) -> Result<()> {
        if self.international_bonus > 0 && self.international_games > i32::from(u8::MAX - caps) {
            return Err(invalid(
                "A meta pela seleção ultrapassa o limite de 255 partidas com o total atual.",
            )
            .at("transfer-international-games"));
        }
        Ok(())
    }

    fn read(row: &[u8]) -> Self {
        let byte = |position: usize| i32::from(row[position] as i8).max(0);
        let league_bonus = i32_at(row, LEAGUE_BONUS).max(0);
        let international_bonus = i32_at(row, INTERNATIONAL_BONUS).max(0);
        Self {
            installments: byte(INSTALLMENTS),
            sell_on_percent: byte(SELL_ON_PERCENT),
            league_bonus,
            league_games: if league_bonus > 0 {
                byte(LEAGUE_GAMES)
            } else {
                10
            },
            international_bonus,
            international_games: if international_bonus > 0 {
                byte(INTERNATIONAL_GAMES)
            } else {
                10
            },
        }
    }

    pub(crate) fn validate(mut self, fee: i32, original: Option<Self>) -> Result<Self> {
        let max_count = i32::from(i8::MAX);
        if self.installments != 0 && !(2..=max_count).contains(&self.installments) {
            return Err(invalid(
                "Informe de 2 a 127 parcelas, ou deixe em branco para pagamento à vista.",
            )
            .at("transfer-installments"));
        }
        if self.installments > 0 && fee < self.installments {
            return Err(
                invalid("O valor da transferência deve cobrir pelo menos £1 por parcela.")
                    .at("transfer-fee"),
            );
        }
        if !(0..=100).contains(&self.sell_on_percent) {
            return Err(
                invalid("Informe um percentual de revenda entre 0 e 100.").at("transfer-sell-on")
            );
        }
        for (bonus, games, previous, bonus_field, games_field) in [
            (
                self.league_bonus,
                &mut self.league_games,
                original.map(|terms| (terms.league_bonus, terms.league_games)),
                "transfer-league-bonus",
                "transfer-league-games",
            ),
            (
                self.international_bonus,
                &mut self.international_games,
                original.map(|terms| (terms.international_bonus, terms.international_games)),
                "transfer-international-bonus",
                "transfer-international-games",
            ),
        ] {
            if bonus < 0 {
                return Err(
                    invalid("Informe um pagamento igual ou superior a zero.").at(bonus_field)
                );
            }
            if bonus == 0 {
                *games = 10;
            } else if previous != Some((bonus, *games))
                && !PAYMENT_MILESTONES.map(i32::from).contains(games)
            {
                return Err(
                    invalid("Escolha 1, 10, 20, 30, 40 ou 50 partidas para o pagamento.")
                        .at(games_field),
                );
            }
        }
        if fee
            .max(0)
            .checked_add(self.league_bonus)
            .and_then(|total| total.checked_add(self.international_bonus))
            .is_none()
        {
            return Err(invalid("A soma do valor da transferência e dos pagamentos por jogos excede o limite do jogo.").at("transfer-fee"));
        }
        Ok(self)
    }

    fn write(self, row: &mut [u8]) {
        let previous = Self::read(row);
        for (position, old, new) in [
            (INSTALLMENTS, previous.installments, self.installments),
            (
                SELL_ON_PERCENT,
                previous.sell_on_percent,
                self.sell_on_percent,
            ),
        ] {
            if old != new {
                row[position] = new as u8;
            }
        }
        for (position, active, count) in [
            (LEAGUE_GAMES, self.league_bonus > 0, self.league_games),
            (
                INTERNATIONAL_GAMES,
                self.international_bonus > 0,
                self.international_games,
            ),
        ] {
            if active && i32::from(row[position] as i8).max(0) != count {
                row[position] = count as u8;
            }
        }
        for (position, old, new) in [
            (LEAGUE_BONUS, previous.league_bonus, self.league_bonus),
            (
                INTERNATIONAL_BONUS,
                previous.international_bonus,
                self.international_bonus,
            ),
        ] {
            if old != new {
                row[position..position + 4].copy_from_slice(&new.to_le_bytes());
            }
        }
    }
}

pub struct TransferRequest<'a> {
    pub kind: TransferKind,
    pub club_id: i32,
    pub date: &'a str,
    pub fee: i32,
    pub conditions: Option<TransferConditions>,
    pub exchange: Option<TransferExchangeRequest<'a>>,
    pub wage: i32,
    pub contract_end: &'a str,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransferKind {
    #[default]
    Transfer,
    FreeAgent,
    PreContract,
}

#[derive(Clone, Copy)]
pub struct TransferExchangeRequest<'a> {
    pub player_id: i32,
    pub wage: i32,
    pub contract_end: &'a str,
}

pub enum ScheduledTransferRequest<'a> {
    Keep,
    Update(TransferRequest<'a>),
    Cancel,
}

#[derive(Clone, Copy)]
pub(crate) struct PlannedTransfer {
    pub kind: TransferKind,
    pub owner: i32,
    pub destination: i32,
    pub booked_on: Date,
    pub date: Date,
    pub fee: i32,
    pub conditions: TransferConditions,
    pub exchange: Option<PlannedTransferContract>,
    pub wage: i32,
    pub contract_end: Date,
}

impl PlannedTransfer {
    pub fn contract_count(&self) -> usize {
        1 + usize::from(self.exchange.is_some())
    }

    pub fn main_contract(self) -> PlannedTransferContract {
        PlannedTransferContract {
            owner: self.owner,
            destination: self.destination,
            wage: self.wage,
            contract_end: self.contract_end,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct PlannedTransferContract {
    pub owner: i32,
    pub destination: i32,
    pub wage: i32,
    pub contract_end: Date,
}

#[derive(Clone, Copy)]
pub(crate) struct ExistingTransferChange {
    pub main: ExistingContractLink,
    pub exchange: Option<ExistingContractLink>,
    pub slot: u32,
    pub original_date: Date,
    pub update: Option<PlannedTransfer>,
}

impl ExistingTransferChange {
    pub fn contracts(
        &self,
    ) -> impl Iterator<Item = (ExistingContractLink, Option<PlannedTransferContract>)> {
        std::iter::once((self.main, self.update.map(PlannedTransfer::main_contract))).chain(
            self.exchange
                .map(|link| (link, self.update.and_then(|deal| deal.exchange))),
        )
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ExistingContractLink {
    pub owner: i32,
    pub destination: i32,
    pub position: u64,
    pub reference: u32,
    pub active_link: Option<u64>,
}

pub(crate) struct TransferBatch<'a> {
    pub deals: &'a [PlannedTransfer],
    pub releases: &'a BTreeMap<i32, i32>,
    pub existing: &'a [ExistingTransferChange],
}

pub(crate) struct FutureDeal {
    pub destination: i32,
    pub date: Date,
    pub fee: i32,
    pub free: bool,
    pub conditions: TransferConditions,
    pub exchange_owners: Vec<i32>,
    pub slot: u32,
    pub contract_reference: u32,
    offer_position: u64,
    offer_size: usize,
    simple: bool,
}

struct TransferOffer {
    owner: i32,
    destination: i32,
    fee: i32,
    free: bool,
    conditions: TransferConditions,
    exchange_owners: Vec<i32>,
    status: u8,
    position: u64,
    size: usize,
    contract_reference: u32,
    simple: bool,
    related_slots: Vec<u32>,
    substatus: u8,
}

#[derive(Default)]
struct InterestAgreements {
    direct: HashSet<i32>,
    exchange: HashMap<i32, Vec<(i32, bool)>>,
    people: HashMap<i32, u8>,
}

impl InterestAgreements {
    fn from_offers(offers: &HashMap<u32, TransferOffer>, people: HashMap<i32, u8>) -> Self {
        let mut agreements = Self {
            people,
            ..Self::default()
        };
        let mut ordered: Vec<_> = offers.iter().collect();
        ordered.sort_unstable_by_key(|(slot, _)| **slot);
        let mut examined = HashSet::new();
        for (_, offer) in ordered {
            if agreements.people.contains_key(&offer.owner) && examined.insert(offer.owner) {
                let has_direct = if offer.related_slots.is_empty() {
                    offer.status == 19
                } else {
                    offer.related_slots.iter().any(|slot| {
                        offers.get(slot).is_some_and(|linked| {
                            linked.owner == offer.owner && linked.status == 19
                        })
                    })
                };
                if has_direct {
                    agreements.direct.insert(offer.owner);
                }
            }

            // The exchange lookup counts only open offers for the player's
            // current contract club. Closed offers do not consume its limit.
            let open = match offer.status {
                2 | 3 | 4 | 16 | 20 => false,
                15 => offer.substatus < 3,
                _ => true,
            };
            if open {
                for (index, &staff) in offer.exchange_owners.iter().enumerate() {
                    if agreements
                        .people
                        .get(&staff)
                        .is_some_and(|&count| count != 0)
                    {
                        let exchanges = agreements.exchange.entry(staff).or_default();
                        // The original search counts this offer once even if
                        // the same person occurs more than once in the exchange.
                        if !offer.exchange_owners[..index].contains(&staff) {
                            exchanges.push((offer.destination, offer.status == 19));
                        }
                    }
                }
            }
        }
        agreements
    }

    fn contains(&self, staff: i32, club: Option<i32>) -> bool {
        if self.direct.contains(&staff) {
            return true;
        }
        let Some((club, count)) = club.zip(self.people.get(&staff).copied()) else {
            return false;
        };
        self.exchange.get(&staff).is_some_and(|offers| {
            offers
                .iter()
                .filter(|&&(destination, _)| destination == club)
                .take(usize::from(count))
                .any(|&(_, agreed)| agreed)
        })
    }
}

#[derive(Default)]
struct StaffTransferFlags {
    agreed: HashSet<i32>,
    work_permits: HashSet<i32>,
    single_agreement: HashSet<i32>,
    single_exchange: HashSet<i32>,
    completed_clauses: HashMap<i32, (u8, u8)>,
    interest_flags: HashMap<i32, u8>,
}

impl StaffTransferFlags {
    fn read_row(&mut self, id: i32, row: [u8; 8]) {
        let [flags, offers, _, _, _, _, _, baseline] = row;
        if flags & 0x10 != 0 {
            self.interest_flags.insert(id, row[2]);
        }
        if flags & 0x0e != 0 {
            self.completed_clauses.insert(id, (flags & 0x0e, baseline));
        }
        if flags & 0x50 != 0 {
            self.agreed.insert(id);
        }
        if flags & 0x20 != 0 {
            self.work_permits.insert(id);
        }
        if flags & 0x11 == 0x11 && offers == 1 {
            self.single_agreement.insert(id);
        }
        if flags & 0x11 == 0x10 && offers == 1 {
            self.single_exchange.insert(id);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PendingInstallment {
    pub offset: u64,
    pub buyer: i32,
    pub seller: i32,
    pub amount: i32,
    pub months: u8,
}

impl PendingInstallment {
    pub fn full_reserve(self) -> i32 {
        installment_reserve(self.amount, self.months, self.months)
    }

    pub fn contribution_in(self, club: i32, rows: &[Self], saved: i32) -> Option<i32> {
        let other_contributions = rows
            .iter()
            .filter(|row| row.offset != self.offset)
            .try_fold(0_i64, |total, row| {
                // These agreements still contribute their initial reserve.
                if row.amount != 0 && row.months < 8 {
                    return None;
                }
                let contribution = i64::from(row.full_reserve());
                total.checked_add(if row.buyer == club {
                    -contribution
                } else {
                    contribution
                })
            })?;
        let contribution = i64::from(saved).checked_sub(other_contributions)?;
        i32::try_from(if self.buyer == club {
            contribution.checked_neg()?
        } else {
            contribution
        })
        .ok()
    }

    pub fn revised_reserve(self, original: i32, amount: i32) -> Option<i32> {
        // The table stores the remaining term. Only use a revision when every
        // original term consistent with the saved reserve gives the same result.
        let mut result = None;
        for initial in self.months..=self.months.max(8) {
            if installment_reserve(self.amount, initial, self.months) != original {
                continue;
            }
            let revised = installment_reserve(amount, initial, self.months);
            if result.is_some_and(|prior| prior != revised) {
                return None;
            }
            result = Some(revised);
        }
        result
    }
}

fn installment_reserve(amount: i32, initial: u8, remaining: u8) -> i32 {
    // Reproduce x87 truncation with the exact stored double coefficients.
    fn portion(amount: i32, ratio: f64) -> i32 {
        let bits = ratio.to_bits();
        let significand = (bits & ((1_u64 << 52) - 1)) | (1_u64 << 52);
        let shift = 1075 - (bits >> 52);
        ((u128::from(amount as u32) * u128::from(significand)) >> shift) as i32
    }
    let mut reserve = i64::from(portion(amount, 5.0 / 21.0));
    if remaining < initial {
        for left in remaining..initial.min(8) {
            reserve -= i64::from(portion(amount, if left < 4 { 0.2 } else { 0.1 }));
        }
    }
    reserve.max(0) as i32
}

pub(crate) struct ReleaseQueue {
    pub block: Block,
    pub entry_offset: u64,
    count_position: u64,
    after_records: u64,
    owners: HashSet<i32>,
    future: HashMap<i32, FutureDeal>,
    agreed: HashSet<i32>,
    work_permits: HashMap<i32, i32>,
    offer_capacity: u32,
    offer_count: u32,
    offer_end: u64,
    offer_owners: HashSet<i32>,
    future_count_position: u64,
    future_rows: Vec<(Date, [u8; DATED_OFFER_SIZE])>,
    staff_position: u64,
    pub club_info_position: u64,
    loan_counts: Vec<u8>,
    installments: Option<HashMap<i32, Vec<PendingInstallment>>>,
    completed_clauses: Option<Vec<CompletedTransferClause>>,
    interest_agreements: InterestAgreements,
    scouting_club_table: Block,
}

#[derive(Clone, Copy)]
pub(crate) struct TransferLayout {
    pub clubs: u64,
    pub staff: u64,
}

impl ReleaseQueue {
    pub(crate) fn scouted_club_reputation(
        &self,
        input: &mut (impl Read + Seek),
        club: i32,
    ) -> Result<Option<i16>> {
        const WIDTH: u64 = 9;
        let Ok(club) = u64::try_from(club) else {
            return Ok(None);
        };
        if club >= self.scouting_club_table.size / WIDTH {
            return Ok(None);
        }
        input.seek(SeekFrom::Start(
            self.scouting_club_table.offset + club * WIDTH + 5,
        ))?;
        let mut field = [0; 2];
        input.read_exact(&mut field)?;
        Ok(Some(i16::from_le_bytes(field)))
    }

    pub fn completed_clauses(&self) -> Option<&[CompletedTransferClause]> {
        self.completed_clauses.as_deref()
    }

    pub fn installments(&self, club: i32) -> Option<&[PendingInstallment]> {
        Some(
            self.installments
                .as_ref()?
                .get(&club)
                .map_or(&[], Vec::as_slice),
        )
    }

    pub fn contains(&self, id: i32) -> bool {
        self.owners.contains(&id)
    }

    pub fn has_room(&self, staged: usize) -> bool {
        self.owners.len().saturating_add(staged) < MAX_COUNT
    }

    pub fn future_deal(&self, id: i32) -> Option<&FutureDeal> {
        self.future.get(&id)
    }

    pub(crate) fn has_interest_agreement(&self, staff: i32, club: Option<i32>) -> bool {
        self.interest_agreements.contains(staff, club)
    }

    pub fn editable_future(&self, id: i32) -> Option<&FutureDeal> {
        self.future_deal(id).filter(|deal| deal.simple)
    }

    pub fn has_agreed_deal(&self, id: i32) -> bool {
        self.agreed.contains(&id) || self.future.contains_key(&id)
    }

    pub fn has_work_permit(&self, id: i32, nation: i32) -> bool {
        self.work_permits.get(&id) == Some(&nation)
    }

    pub fn loan_count_change(&self, club: i32, added: usize) -> Result<(u64, u8, u8)> {
        let index = usize::try_from(club).ok();
        let Some((index, &before)) =
            index.and_then(|index| self.loan_counts.get(index).map(|count| (index, count)))
        else {
            return Err(
                invalid("O contador de empréstimos do clube está indisponível.")
                    .at("new-loan-club"),
            );
        };
        let after = usize::from(before)
            .checked_add(added)
            .and_then(|value| i8::try_from(value).ok())
            .ok_or_else(|| {
                invalid("O contador de empréstimos do clube atingiu o limite do formato.")
                    .at("new-loan-club")
            })?;
        Ok((index as u64 * CLUB_INFO_SIZE as u64, before, after as u8))
    }

    pub fn has_existing_offer(&self, id: i32) -> bool {
        self.offer_owners.contains(&id)
    }

    pub fn first_new_slot(&self) -> u32 {
        self.offer_capacity
    }

    pub fn read(
        input: &mut (impl Read + Seek),
        block: Block,
        entry_offset: u64,
        layout: TransferLayout,
    ) -> Result<Option<Self>> {
        let Some(mut cursor) = TransferCursor::new(input, block) else {
            return Ok(None);
        };
        let parsed = (|| -> Option<Self> {
            let mut offers = HashMap::new();
            let mut owners_by_offer = HashMap::<i32, usize>::new();
            let mut referenced_slots = HashSet::new();
            let mut offer_capacity = 0;
            let mut offer_count = 0;
            let mut offer_end = 0;
            for primary in [true, false] {
                let capacity = cursor.count32()?;
                let count = cursor.count32()?;
                if count > capacity || count > cursor.remaining() / (OFFER_SIZE as u64 + 4) {
                    return None;
                }
                for _ in 0..count {
                    let position = cursor.position;
                    let row = cursor.bytes::<OFFER_SIZE>()?;
                    let owner = i32_at(&row, 12);
                    let slot = u32_at(&row, 32);
                    *owners_by_offer.entry(owner).or_default() += 1;
                    let links = cursor.count16()?;
                    if links > cursor.remaining() / 4 {
                        return None;
                    }
                    let mut only_self = links <= 1;
                    let mut related_slots = Vec::new();
                    for _ in 0..links {
                        let link = cursor.word32()?;
                        related_slots.push(link);
                        if !primary || link != slot {
                            only_self = false;
                            referenced_slots.insert(link);
                        }
                    }
                    let parent = i32_at(&row, 40);
                    if parent >= 0 {
                        referenced_slots.insert(parent as u32);
                    }
                    let exchanges = cursor.count16()?;
                    if exchanges > cursor.remaining() / EXCHANGE_SIZE as u64 {
                        return None;
                    }
                    let mut exchange_owners = Vec::new();
                    let mut accepted_exchange = exchanges <= 1;
                    for _ in 0..exchanges {
                        let entry = cursor.bytes::<EXCHANGE_SIZE>()?;
                        let owner = i32_at(&entry, 0);
                        if !u64::try_from(owner).is_ok_and(|id| id < layout.staff) {
                            return None;
                        }
                        *owners_by_offer.entry(owner).or_default() += 1;
                        exchange_owners.push(owner);
                        accepted_exchange &= entry[4] == 2 && entry[6] == 11;
                    }
                    if !primary {
                        continue;
                    }
                    if u64::from(slot) >= capacity
                        || offers
                            .insert(
                                slot,
                                TransferOffer {
                                    owner,
                                    destination: i32_at(&row, 8),
                                    fee: i32_at(&row, 27),
                                    free: row[47] != 0,
                                    conditions: TransferConditions::read(&row),
                                    exchange_owners,
                                    status: row[44],
                                    position,
                                    size: usize::try_from(cursor.position - position).ok()?,
                                    contract_reference: u32_at(&row, 36),
                                    simple: only_self && accepted_exchange && parent == -1,
                                    related_slots,
                                    substatus: row[46],
                                },
                            )
                            .is_some()
                    {
                        return None;
                    }
                }
                if primary {
                    offer_capacity = capacity as u32;
                    offer_count = count as u32;
                    offer_end = cursor.position;
                }
            }
            for _ in 0..150 {
                cursor.list16(4)?;
            }
            cursor.skip(10)?;

            // The scouting archive stores two arrays for each of its 16 counts.
            cursor.list32(8)?;
            let mut entries: u64 = 0;
            for _ in 0..16 {
                entries = entries.checked_add(cursor.count32()?)?;
            }
            cursor.skip(4)?;
            cursor.records(entries, 24)?;
            if layout.clubs > cursor.remaining() / 9 {
                return None;
            }
            let scouting_club_table = Block {
                offset: cursor.position,
                size: layout.clubs * 9,
            };
            let mut club_histories = 0;
            for _ in 0..layout.clubs {
                // A nonzero serialized pointer marks a club with 40 records.
                club_histories += u64::from(cursor.word32()? != 0);
                cursor.skip(5)?;
            }
            cursor.records(club_histories, 40 * 37)?;

            cursor.skip(4)?;
            cursor.list32(37)?;
            let future_count_position = cursor.position;
            let future_count = cursor.count32()?;
            if future_count > cursor.remaining() / DATED_OFFER_SIZE as u64 {
                return None;
            }
            let mut future = HashMap::new();
            let mut future_rows = Vec::new();
            for _ in 0..future_count {
                let row = cursor.bytes::<DATED_OFFER_SIZE>()?;
                let slot = u32_at(&row, 8);
                let offer = offers.get(&slot)?;
                let date = Date::decode(row[..8].try_into().unwrap())?;
                if offer.status != 19
                    || !u64::try_from(offer.owner).is_ok_and(|id| id < layout.staff)
                    || !u64::try_from(offer.destination).is_ok_and(|id| id < layout.clubs)
                    || future
                        .insert(
                            offer.owner,
                            FutureDeal {
                                destination: offer.destination,
                                date,
                                fee: offer.fee,
                                free: offer.free,
                                conditions: offer.conditions,
                                exchange_owners: offer.exchange_owners.clone(),
                                slot,
                                contract_reference: offer.contract_reference,
                                offer_position: offer.position,
                                offer_size: offer.size,
                                simple: offer.simple
                                    && owners_by_offer[&offer.owner] == 1
                                    && offer
                                        .exchange_owners
                                        .iter()
                                        .all(|staff| owners_by_offer[staff] == 1)
                                    && !referenced_slots.contains(&slot),
                            },
                        )
                        .is_some()
                {
                    return None;
                }
                future_rows.push((date, row));
            }
            let staff_position = cursor.position;
            let staff_flags = cursor.staff_flags(layout.staff)?;
            for (&owner, deal) in &mut future {
                deal.simple &= staff_flags.single_agreement.contains(&owner)
                    && deal
                        .exchange_owners
                        .iter()
                        .all(|staff| staff_flags.single_exchange.contains(staff));
            }
            let installments = cursor.installments(layout.clubs)?;
            let flags = &staff_flags.completed_clauses;
            let resale = cursor.completed_clauses(layout, ClauseTable::Resale, flags)?;
            let league = cursor.completed_clauses(layout, ClauseTable::League, flags)?;
            let international =
                cursor.completed_clauses(layout, ClauseTable::International, flags)?;
            let completed_clauses = resale.zip(league).zip(international).map(
                |((mut resale, league), international)| {
                    resale.extend(league);
                    resale.extend(international);
                    resale
                },
            );
            let club_info_position = cursor.position;
            let loan_counts = cursor.club_loan_counts(layout.clubs)?;

            let count_position = cursor.position;
            let count = cursor.count16()?;
            if count > MAX_COUNT as u64 || count > cursor.remaining() / RECORD_SIZE {
                return None;
            }
            let mut owners = HashSet::new();
            for _ in 0..count {
                let owner = cursor.word32()?;
                if u64::from(owner) >= layout.staff || !owners.insert(i32::try_from(owner).ok()?) {
                    return None;
                }
                cursor.skip(RECORD_SIZE - 4)?;
            }
            let after_records = cursor.position;
            let work_permits = cursor.work_permits(&staff_flags.work_permits)?;
            cursor.list16(80)?;
            (cursor.remaining() == 0).then_some(Self {
                block,
                entry_offset,
                count_position,
                after_records,
                owners,
                future,
                agreed: staff_flags.agreed,
                work_permits,
                offer_capacity,
                offer_count,
                offer_end,
                offer_owners: offers.values().map(|offer| offer.owner).collect(),
                future_count_position,
                future_rows,
                staff_position,
                club_info_position,
                loan_counts,
                installments,
                completed_clauses,
                scouting_club_table,
                interest_agreements: InterestAgreements::from_offers(
                    &offers,
                    staff_flags.interest_flags,
                ),
            })
        })();
        if let Some(error) = cursor.error {
            return Err(error.into());
        }
        Ok(parsed)
    }

    pub fn rewrite(
        &self,
        source: &mut (impl Read + Seek),
        output: &mut File,
        layout: TransferLayout,
        offset: u64,
        batch: TransferBatch<'_>,
    ) -> Result<(Block, u64)> {
        let TransferBatch {
            deals,
            releases,
            existing,
        } = batch;
        let count = self.owners.len() + releases.len();
        if count > MAX_COUNT {
            return Err(invalid("A fila de dispensas atingiu o limite do jogo."));
        }
        let transfer_size = deals
            .iter()
            .map(|deal| {
                (OFFER_WITHOUT_LINKS
                    + DATED_OFFER_SIZE
                    + usize::from(deal.exchange.is_some()) * EXCHANGE_SIZE) as u64
            })
            .sum::<u64>();
        let removed = existing
            .iter()
            .filter(|change| change.update.is_none())
            .try_fold(0_u64, |bytes, change| {
                bytes.checked_add(
                    (self.future[&change.main.owner].offer_size + DATED_OFFER_SIZE) as u64,
                )
            })
            .ok_or_else(|| invalid("Tamanho inválido para o bloco de transferências."))?;
        let size = self
            .block
            .size
            .checked_sub(removed)
            .and_then(|size| size.checked_add(releases.len() as u64 * RECORD_SIZE + transfer_size))
            .ok_or_else(|| invalid("Tamanho inválido para o bloco de transferências."))?;
        if u32::try_from(size).is_err() || u32::try_from(offset).is_err() {
            return Err(invalid(
                "O bloco de transferências ficaria fora dos limites do índice.",
            ));
        }
        output.seek(SeekFrom::Start(offset))?;
        source.seek(SeekFrom::Start(self.block.offset))?;
        if !deals.is_empty() || !existing.is_empty() {
            self.write_future(source, output, deals, existing)?;
        }
        copy_until(source, output, self.count_position)?;
        output.write_all(&(count as u16).to_le_bytes())?;
        source.seek(SeekFrom::Start(self.count_position + 2))?;
        copy_bytes(source, output, self.after_records - self.count_position - 2)?;
        let records_start = output.stream_position()?;
        for (&id, &compensation) in releases {
            output.write_all(&release_record(id, compensation))?;
        }
        copy_bytes(
            source,
            output,
            self.block.offset + self.block.size - self.after_records,
        )?;

        let block = Block { offset, size };
        let verified = Self::read(output, block, self.entry_offset, layout)?
            .filter(|queue| queue.owners.len() == count && self.owners.is_subset(&queue.owners));
        let verified =
            verified.ok_or_else(|| invalid("A verificação da fila de dispensas falhou."))?;
        for deal in deals
            .iter()
            .chain(existing.iter().filter_map(|change| change.update.as_ref()))
        {
            if !verified.future_deal(deal.owner).is_some_and(|saved| {
                saved.destination == deal.destination
                    && saved.date == deal.date
                    && saved.fee == deal.fee
                    && (deal.kind == TransferKind::Transfer || saved.free)
                    && saved.conditions == deal.conditions
                    && match deal.exchange {
                        Some(exchange) => {
                            saved.exchange_owners == [exchange.owner]
                                && verified.has_agreed_deal(exchange.owner)
                        }
                        None => saved.exchange_owners.is_empty(),
                    }
            }) || !verified.agreed.contains(&deal.owner)
            {
                return Err(invalid(
                    "A verificação das transferências agendadas falhou.",
                ));
            }
        }
        if existing
            .iter()
            .filter(|change| change.update.is_none())
            .any(|change| {
                std::iter::once(change.main)
                    .chain(change.exchange)
                    .any(|link| {
                        verified.has_agreed_deal(link.owner)
                            || verified.has_existing_offer(link.owner)
                    })
            })
        {
            return Err(invalid(
                "A verificação do cancelamento da transferência falhou.",
            ));
        }
        output.seek(SeekFrom::Start(records_start))?;
        for (&id, &compensation) in releases {
            let mut row = [0; RECORD_SIZE as usize];
            output.read_exact(&mut row)?;
            if row != release_record(id, compensation) {
                return Err(invalid("A verificação dos registros de dispensa falhou."));
            }
        }
        Ok((block, verified.club_info_position))
    }

    fn write_future(
        &self,
        source: &mut (impl Read + Seek),
        output: &mut File,
        deals: &[PlannedTransfer],
        existing: &[ExistingTransferChange],
    ) -> Result<()> {
        let count = deals.len() as u32;
        let capacity = self
            .offer_capacity
            .checked_add(count)
            .filter(|&n| n <= i32::MAX as u32)
            .ok_or_else(|| invalid("O catálogo de propostas atingiu o limite do jogo."))?;
        output.write_all(&capacity.to_le_bytes())?;
        let removed = existing
            .iter()
            .filter(|change| change.update.is_none())
            .count() as u32;
        output.write_all(&(self.offer_count - removed + count).to_le_bytes())?;
        source.seek(SeekFrom::Start(self.block.offset + 8))?;
        let mut by_offer: Vec<_> = existing
            .iter()
            .map(|change| (&self.future[&change.main.owner], change))
            .collect();
        by_offer.sort_unstable_by_key(|(offer, _)| offer.offer_position);
        for (offer, change) in by_offer {
            copy_until(source, output, offer.offer_position)?;
            let mut bytes = [0; OFFER_WITH_SELF_LINK + EXCHANGE_SIZE];
            let row = bytes
                .get_mut(..offer.offer_size)
                .ok_or_else(|| invalid("O formato da oferta de origem é incompatível."))?;
            source.read_exact(row)?;
            if i32_at(row, 12) != change.main.owner
                || i32_at(row, 8) != change.main.destination
                || u32_at(row, 32) != change.slot
                || u32_at(row, 36) != offer.contract_reference
                || row[44] != 19
                || !matches_offer_links(row, change.slot, change.exchange.map(|link| link.owner))
            {
                return Err(invalid("A oferta de origem mudou. Abra o save novamente."));
            }
            if let Some(deal) = change.update {
                if (deal.fee <= 0) != (i32_at(row, 27) <= 0) {
                    row[47] = u8::from(deal.fee <= 0);
                }
                row[8..12].copy_from_slice(&deal.destination.to_le_bytes());
                row[27..31].copy_from_slice(&deal.fee.to_le_bytes());
                deal.conditions.write(row);
                output.write_all(row)?;
            }
        }
        copy_until(source, output, self.offer_end)?;
        for (index, deal) in deals.iter().enumerate() {
            output.write_all(&offer_record(deal, self.offer_capacity + index as u32))?;
            if let Some(exchange) = deal.exchange {
                let mut row = [0; EXCHANGE_SIZE];
                row[..4].copy_from_slice(&exchange.owner.to_le_bytes());
                row[4] = 2;
                row[6] = 11;
                output.write_all(&row)?;
            }
        }
        copy_until(source, output, self.future_count_position)?;
        let future_count = u32::try_from(self.future_rows.len() - removed as usize + deals.len())
            .ok()
            .filter(|&n| n <= i32::MAX as u32)
            .ok_or_else(|| {
                invalid("A lista de transferências agendadas atingiu o limite do jogo.")
            })?;
        output.write_all(&future_count.to_le_bytes())?;
        let mut dates: Vec<_> = deals
            .iter()
            .enumerate()
            .map(|(index, deal)| (deal.date, self.offer_capacity + index as u32))
            .collect();
        let replaced: HashSet<_> = existing
            .iter()
            .filter(|change| {
                change
                    .update
                    .is_none_or(|deal| deal.date != change.original_date)
            })
            .map(|change| change.slot)
            .collect();
        dates.extend(existing.iter().filter_map(|change| {
            let deal = change
                .update
                .filter(|deal| deal.date != change.original_date)?;
            Some((deal.date, change.slot))
        }));
        dates.sort_unstable();
        let mut dates = dates.into_iter().peekable();
        let mut retained_rows: Vec<_> = self
            .future_rows
            .iter()
            .filter(|(_, row)| !replaced.contains(&u32_at(row, 8)))
            .collect();
        retained_rows.sort_by_key(|(date, _)| *date);
        for (date, row) in retained_rows {
            while dates.peek().is_some_and(|(next, _)| next < date) {
                let (next, slot) = dates.next().unwrap();
                output.write_all(&dated_offer(next, slot))?;
            }
            output.write_all(row)?;
        }
        for (date, slot) in dates {
            output.write_all(&dated_offer(date, slot))?;
        }
        source.seek(SeekFrom::Start(self.staff_position))?;
        let mut staff: Vec<_> = deals
            .iter()
            .flat_map(|deal| {
                let flags = if deal.kind == TransferKind::Transfer {
                    0x11
                } else {
                    0x51
                };
                std::iter::once((deal.owner, flags, false))
                    .chain(deal.exchange.map(|exchange| (exchange.owner, 0x10, false)))
            })
            .chain(
                existing
                    .iter()
                    .filter(|change| change.update.is_none())
                    .flat_map(|change| {
                        std::iter::once((change.main.owner, 0x11, true))
                            .chain(change.exchange.map(|link| (link.owner, 0x10, true)))
                    }),
            )
            .collect();
        staff.sort_unstable();
        for (owner, flags, cancel) in staff {
            let position = self.staff_position + owner as u64 * STAFF_INFO_SIZE;
            copy_until(source, output, position)?;
            let mut status = [0; 2];
            source.read_exact(&mut status)?;
            if cancel {
                if status[0] & 0x11 != flags || status[1] != 1 {
                    return Err(invalid("Os vínculos de origem da transferência mudaram."));
                }
                status[0] &= !0x51;
                status[1] = 0;
            } else if status[0] & 0x51 != 0 || status[1] != 0 {
                return Err(invalid(
                    "O jogador já tem uma negociação no save de origem.",
                ));
            } else {
                status[0] |= flags;
                status[1] = 1;
            }
            output.write_all(&status)?;
        }
        Ok(())
    }
}

fn matches_offer_links(offer: &[u8], slot: u32, exchange: Option<i32>) -> bool {
    let tail = match &offer[OFFER_SIZE..] {
        [0, 0, tail @ ..] => tail,
        [1, 0, a, b, c, d, tail @ ..] if u32::from_le_bytes([*a, *b, *c, *d]) == slot => tail,
        _ => return false,
    };
    match tail {
        [0, 0] => exchange.is_none(),
        [1, 0, a, b, c, d, 2, _, 11] => exchange == Some(i32::from_le_bytes([*a, *b, *c, *d])),
        _ => false,
    }
}

fn offer_record(deal: &PlannedTransfer, slot: u32) -> [u8; OFFER_WITHOUT_LINKS] {
    let mut row = [0; OFFER_WITHOUT_LINKS];
    row[8..12].copy_from_slice(&deal.destination.to_le_bytes());
    row[12..16].copy_from_slice(&deal.owner.to_le_bytes());
    row[17] = 11;
    row[18..26].copy_from_slice(&deal.booked_on.encode());
    row[26] = 2;
    row[27..31].copy_from_slice(&deal.fee.to_le_bytes());
    row[32..36].copy_from_slice(&slot.to_le_bytes());
    row[36..40].copy_from_slice(&slot.to_le_bytes());
    row[40..44].fill(0xff);
    row[44] = 19;
    row[45] = 1;
    row[47] = u8::from(deal.fee == 0);
    row[48] = 3;
    match deal.kind {
        TransferKind::Transfer => {}
        TransferKind::FreeAgent => {
            row[16] = 2;
            row[26] = 0xff;
            row[48] = 1;
        }
        TransferKind::PreContract => {
            row[16] = 2;
            row[26] = 0xff;
            row[48] = 4;
        }
    }
    row[LEAGUE_GAMES] = 10;
    row[INTERNATIONAL_GAMES] = 10;
    deal.conditions.write(&mut row);
    if deal.exchange.is_some() {
        row[4] = 1;
        row[16] = 2;
        row[OFFER_SIZE + 2] = 1;
    }
    row
}

fn dated_offer(date: Date, slot: u32) -> [u8; DATED_OFFER_SIZE] {
    let mut row = [0; DATED_OFFER_SIZE];
    row[..8].copy_from_slice(&date.encode());
    row[8..].copy_from_slice(&slot.to_le_bytes());
    row
}

fn release_record(id: i32, compensation: i32) -> [u8; RECORD_SIZE as usize] {
    let mut row = [0; RECORD_SIZE as usize];
    row[..4].copy_from_slice(&id.to_le_bytes());
    row[5..].copy_from_slice(&compensation.to_le_bytes());
    row
}

pub(crate) fn copy_bytes(input: &mut impl Read, output: &mut File, length: u64) -> Result<()> {
    if io::copy(&mut input.take(length), output)? != length {
        return Err(invalid("O bloco de transferências de origem mudou."));
    }
    Ok(())
}

pub(crate) fn copy_until(
    input: &mut (impl Read + Seek),
    output: &mut File,
    position: u64,
) -> Result<()> {
    let length = position
        .checked_sub(input.stream_position()?)
        .ok_or_else(|| invalid("Os registros de movimentação estão fora de ordem."))?;
    copy_bytes(input, output, length)
}

struct TransferCursor<'a, R> {
    input: &'a mut R,
    position: u64,
    end: u64,
    error: Option<io::Error>,
}

impl<'a, R: Read + Seek> TransferCursor<'a, R> {
    fn new(input: &'a mut R, block: Block) -> Option<Self> {
        Some(Self {
            input,
            position: block.offset,
            end: block.offset.checked_add(block.size)?,
            error: None,
        })
    }

    fn remaining(&self) -> u64 {
        self.end - self.position
    }

    fn skip(&mut self, count: u64) -> Option<()> {
        self.position = self
            .position
            .checked_add(count)
            .filter(|&p| p <= self.end)?;
        Some(())
    }

    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let start = self.position;
        self.skip(N as u64)?;
        let mut raw = [0; N];
        if let Err(error) = self
            .input
            .seek(SeekFrom::Start(start))
            .and_then(|_| self.input.read_exact(&mut raw))
        {
            self.error = Some(error);
            return None;
        }
        Some(raw)
    }

    fn word32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.bytes()?))
    }

    fn staff_flags(&mut self, staff_count: u64) -> Option<StaffTransferFlags> {
        let length = staff_count.checked_mul(STAFF_INFO_SIZE)?;
        if length > self.remaining() {
            return None;
        }
        // Read the flags a page at a time to avoid seeking for each member of staff.
        let mut flags = StaffTransferFlags::default();
        let mut start = 0;
        const ROWS: usize = 256;
        while staff_count - start >= ROWS as u64 {
            let chunk = self.bytes::<{ ROWS * STAFF_INFO_SIZE as usize }>()?;
            for (index, row) in chunk
                .as_chunks::<{ STAFF_INFO_SIZE as usize }>()
                .0
                .iter()
                .enumerate()
            {
                flags.read_row(i32::try_from(start + index as u64).ok()?, *row);
            }
            start += ROWS as u64;
        }
        for id in start..staff_count {
            let row = self.bytes::<{ STAFF_INFO_SIZE as usize }>()?;
            flags.read_row(i32::try_from(id).ok()?, row);
        }
        Some(flags)
    }

    fn club_loan_counts(&mut self, clubs: u64) -> Option<Vec<u8>> {
        let start = self.position;
        self.records(clubs, CLUB_INFO_SIZE as u64)?;
        let mut counts = Vec::with_capacity(usize::try_from(clubs).ok()?);
        let read = (|| -> io::Result<()> {
            self.input.seek(SeekFrom::Start(start))?;
            let mut row = [0; CLUB_INFO_SIZE];
            for _ in 0..clubs {
                self.input.read_exact(&mut row)?;
                counts.push(row[0]);
            }
            Ok(())
        })();
        if let Err(error) = read {
            self.error = Some(error);
            return None;
        }
        Some(counts)
    }

    fn work_permits(&mut self, flagged: &HashSet<i32>) -> Option<HashMap<i32, i32>> {
        let count = self.count32()?;
        if count > self.remaining() / WORK_PERMIT_SIZE as u64 {
            return None;
        }
        let mut records = HashMap::new();
        let mut previous = None;
        let mut sorted = true;
        for _ in 0..count {
            let row = self.bytes::<WORK_PERMIT_SIZE>()?;
            let owner = i32_at(&row, 0);
            sorted &= previous.is_none_or(|prior| prior < owner);
            previous = Some(owner);
            if flagged.contains(&owner) {
                records.insert(owner, i32_at(&row, 10));
            }
        }
        // The game uses a binary search on the persisted array.
        if !sorted {
            records.clear();
        }
        Some(records)
    }

    fn count32(&mut self) -> Option<u64> {
        u64::try_from(i32::from_le_bytes(self.bytes()?)).ok()
    }

    fn count16(&mut self) -> Option<u64> {
        u64::try_from(i16::from_le_bytes(self.bytes()?)).ok()
    }

    fn records(&mut self, count: u64, width: u64) -> Option<()> {
        self.skip(count.checked_mul(width)?)
    }

    fn list16(&mut self, width: u64) -> Option<()> {
        let count = self.count16()?;
        self.records(count, width)
    }

    fn installments(
        &mut self,
        clubs: u64,
    ) -> Option<Option<HashMap<i32, Vec<PendingInstallment>>>> {
        let count = self.count16()?;
        if count > self.remaining() / PENDING_INSTALLMENT_SIZE as u64 {
            return None;
        }
        let mut by_club = HashMap::<_, Vec<PendingInstallment>>::new();
        for index in 0..count {
            let offset = self.position;
            let row = self.bytes::<PENDING_INSTALLMENT_SIZE>()?;
            let amount = i64::from(i32_at(&row, 0));
            let buyer = i32_at(&row, 4);
            let seller = i32_at(&row, 8);
            let months = i64::from(row[12] as i8);
            if !(amount >= 0
                && months > 0
                && buyer != seller
                && [buyer, seller]
                    .into_iter()
                    .all(|id| u64::try_from(id).is_ok_and(|id| id < clubs)))
            {
                // Leave other transfer operations available for an unrecognized row.
                self.records(count - index - 1, PENDING_INSTALLMENT_SIZE as u64)?;
                return Some(None);
            }
            let installment = PendingInstallment {
                offset,
                buyer,
                seller,
                amount: amount as i32,
                months: months as u8,
            };
            by_club.entry(buyer).or_default().push(installment);
            by_club.entry(seller).or_default().push(installment);
        }
        Some(Some(by_club))
    }

    fn completed_clauses(
        &mut self,
        layout: TransferLayout,
        table: ClauseTable,
        flags: &HashMap<i32, (u8, u8)>,
    ) -> Option<Option<Vec<CompletedTransferClause>>> {
        let count = self.count32()?;
        let width = COMPLETED_CLAUSE_SIZE as u64;
        if count > self.remaining() / width {
            return None;
        }
        if count > layout.staff {
            self.records(count, width)?;
            return Some(None);
        }
        let valid_club = |id| u64::try_from(id).is_ok_and(|id| id < layout.clubs);
        let mut rows = Vec::new();
        let mut previous = -1;
        let mask = match table {
            ClauseTable::Resale => 8,
            ClauseTable::League => 2,
            ClauseTable::International => 4,
        };
        for index in 0..count {
            let offset = self.position;
            let row = self.bytes::<COMPLETED_CLAUSE_SIZE>()?;
            let (staff, recipient, buyer, terms, valid) = match table {
                ClauseTable::Resale => {
                    let buyer = i32_at(&row, 1);
                    let recipient = i32_at(&row, 5);
                    (
                        i32_at(&row, 9),
                        recipient,
                        Some(buyer),
                        CompletedTransferTerms::ResalePercent(row[0]),
                        valid_club(buyer) && buyer != recipient && (1..=100).contains(&row[0]),
                    )
                }
                ClauseTable::League | ClauseTable::International => {
                    let amount = i32_at(&row, 4);
                    let games = row[8];
                    let terms = match table {
                        ClauseTable::League => {
                            CompletedTransferTerms::LeagueAppearances { amount, games }
                        }
                        _ => CompletedTransferTerms::InternationalAppearances { amount, games },
                    };
                    (
                        i32_at(&row, 0),
                        i32_at(&row, 9),
                        None,
                        terms,
                        amount > 0 && (1..=127).contains(&games),
                    )
                }
            };
            if !valid
                || !valid_club(recipient)
                || staff <= previous
                || !u64::try_from(staff).is_ok_and(|id| id < layout.staff)
            {
                self.records(count - index - 1, width)?;
                return Some(None);
            }
            previous = staff;
            let active = flags.get(&staff).filter(|(value, _)| value & mask != 0);
            rows.push(CompletedTransferClause {
                offset,
                staff,
                recipient,
                buyer,
                terms,
                active: active.is_some(),
                international_baseline: active
                    .filter(|_| matches!(table, ClauseTable::International))
                    .map(|&(_, baseline)| baseline),
            });
        }
        Some(Some(rows))
    }

    fn list32(&mut self, width: u64) -> Option<()> {
        let count = self.count32()?;
        self.records(count, width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payments_respect_counter_and_resale_arithmetic_limits() {
        let terms = TransferConditions {
            international_bonus: 100,
            international_games: 20,
            ..Default::default()
        };
        assert!(terms.validate_caps(235).is_ok());
        assert!(terms.validate_caps(236).is_err());
        assert!(TransferConditions::default().validate_caps(255).is_ok());
        let resale = CompletedTransferTerms::ResalePercent(50);
        assert!(resale.validate_resale(42_949_672).is_ok());
        assert!(resale.validate_resale(42_949_673).is_err());
        assert!(
            CompletedTransferTerms::ResalePercent(17)
                .validate_resale(100_000_000)
                .is_ok()
        );
    }

    #[test]
    fn only_reachable_future_milestones_are_offered() {
        let row = CompletedTransferClause {
            offset: 0,
            staff: 0,
            recipient: 1,
            buyer: None,
            active: true,
            terms: CompletedTransferTerms::InternationalAppearances {
                amount: 10,
                games: 10,
            },
            international_baseline: Some(235),
        };
        assert_eq!(row.milestones(1).collect::<Vec<_>>(), [10, 20]);
        assert!(row.milestones(20).next().is_none());
        assert!(row.validate_caps(row.terms, 237, 234).is_err());
        assert!(row.validate_caps(row.terms, 237, 244).is_ok());
        assert!(row.validate_caps(row.terms, 237, 245).is_err());
        assert!(row.validate_caps(row.terms, 237, 246).is_err());
        let revised = row.terms.with_value(10, Some(20)).unwrap();
        assert!(row.validate_caps(revised, 237, 246).is_ok());
        assert!(row.validate_caps(revised, 237, 255).is_err());
        let league = CompletedTransferClause {
            terms: CompletedTransferTerms::LeagueAppearances {
                amount: 10,
                games: 5,
            },
            international_baseline: None,
            ..row
        };
        assert_eq!(league.milestones(14).collect::<Vec<_>>(), [20, 30, 40, 50]);
        assert!(!league.allows_payment(5, None));
        assert!(!league.allows_payment(10, Some(14)));
        assert!(league.allows_payment(20, Some(14)));
        assert!(row.allows_payment(10, None));
        assert!(!row.allows_payment(20, None));
        assert!(league.milestones(50).next().is_none());
    }

    #[test]
    fn appearance_payments_require_game_milestones() {
        for games in [i32::MIN, 0, 1, 5, 10, 15, 20, 30, 40, 50, 60, 127, 257] {
            let valid = matches!(games, 1 | 10 | 20 | 30 | 40 | 50);
            for league in [false, true] {
                let terms = TransferConditions {
                    league_bonus: if league { 100 } else { 0 },
                    international_bonus: if league { 0 } else { 100 },
                    league_games: games,
                    international_games: games,
                    ..Default::default()
                };
                assert_eq!(terms.validate(500, None).is_ok(), valid);
                assert_eq!(
                    terms
                        .validate(500, Some(TransferConditions::default()))
                        .is_ok(),
                    valid
                );
            }
        }
    }

    #[test]
    fn legacy_payment_can_be_preserved_corrected_or_removed() {
        let original = TransferConditions {
            league_bonus: 100,
            league_games: 5,
            ..Default::default()
        };
        let mut terms = original;
        terms.sell_on_percent = 20;
        assert_eq!(terms.validate(500, Some(original)).unwrap(), terms);
        terms.league_bonus = 200;
        assert!(terms.validate(500, Some(original)).is_err());
        terms.league_games = 20;
        assert_eq!(terms.validate(500, Some(original)).unwrap(), terms);
        terms.league_games = 5;
        terms.league_bonus = 0;
        assert_eq!(
            terms.validate(500, Some(original)).unwrap().league_games,
            10
        );
    }
    use std::io::Cursor;

    #[test]
    fn resolves_interest_agreements_using_the_first_offer_and_the_exchange_counter() {
        let offer = |owner, destination, status, related_slots, exchange_owners| TransferOffer {
            owner,
            destination,
            fee: 0,
            free: false,
            conditions: TransferConditions::default(),
            exchange_owners,
            status,
            position: 0,
            size: 0,
            contract_reference: 0,
            simple: false,
            related_slots,
            substatus: 0,
        };
        let offers = HashMap::from([
            (0, offer(10, 1, 4, vec![0, 5, 6], vec![])),
            (1, offer(12, 2, 4, vec![1], vec![20])),
            (2, offer(13, 2, 1, vec![], vec![21, 21])),
            (3, offer(14, 2, 19, vec![], vec![20, 21, 22])),
            (4, offer(14, 2, 19, vec![], vec![23])),
            (5, offer(10, 1, 19, vec![0, 5], vec![])),
            (6, offer(11, 1, 19, vec![], vec![])),
            (7, offer(15, 1, 4, vec![6], vec![])),
        ]);
        let agreements = InterestAgreements::from_offers(
            &offers,
            HashMap::from([(10, 0), (15, 0), (20, 1), (21, 1), (22, 0)]),
        );
        assert!(agreements.contains(10, None));
        assert!(!agreements.contains(11, None));
        assert!(!agreements.contains(15, None));
        assert!(agreements.contains(20, Some(2)));
        assert!(!agreements.contains(20, Some(3)));
        assert!(!agreements.contains(20, None));
        assert!(!agreements.contains(21, Some(2)));
        assert!(!agreements.contains(22, Some(2)));
        assert!(!agreements.contains(23, Some(2)));

        let agreements = InterestAgreements::from_offers(&offers, HashMap::from([(21, 2)]));
        assert!(agreements.contains(21, Some(2)));
    }

    #[test]
    fn reconciles_installment_reserves_after_monthly_payments() {
        let mut row = PendingInstallment {
            offset: 0,
            buyer: 1,
            seller: 0,
            amount: 350_000,
            months: 8,
        };
        assert_eq!(row.revised_reserve(83_333, 500_000), Some(119_047));
        assert_eq!(row.revised_reserve(83_334, 500_000), None);
        row.months = 7;
        assert_eq!(row.revised_reserve(48_333, 500_000), Some(69_047));
        row.months = 2;
        assert_eq!(row.revised_reserve(0, 500_000), Some(0));
        assert_eq!(installment_reserve(21, 8, 8), 4);
    }

    #[test]
    fn isolates_a_reduced_installment_in_shared_reserves() {
        let target = PendingInstallment {
            offset: 13,
            buyer: 1,
            seller: 2,
            amount: 210_000,
            months: 6,
        };
        let buyer_receipt = PendingInstallment {
            offset: 26,
            buyer: 3,
            seller: 1,
            amount: 170_157,
            months: 10,
        };
        let seller_receipt = PendingInstallment {
            offset: 39,
            buyer: 3,
            seller: 2,
            amount: 124_120,
            months: 10,
        };
        let buyer_rows = [target, buyer_receipt];
        let seller_rows = [target, seller_receipt];
        assert_eq!(target.contribution_in(1, &buyer_rows, 11_514), Some(28_999));
        assert_eq!(
            target.contribution_in(2, &seller_rows, 58_551),
            Some(28_999)
        );
        assert_eq!(target.revised_reserve(28_999, 315_000), Some(43_499));
        assert_eq!(
            target.contribution_in(2, &seller_rows, 58_552),
            Some(29_000)
        );
        let ambiguous = [
            target,
            PendingInstallment {
                months: 7,
                ..buyer_receipt
            },
        ];
        assert_eq!(target.contribution_in(1, &ambiguous, 11_514), None);
    }

    #[test]
    fn resolves_sparse_offer_slots_and_recognizes_agreed_staff() {
        let mut bytes = Vec::new();
        bytes.extend(4_u32.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        let mut offer = [0; OFFER_SIZE];
        offer[8..12].copy_from_slice(&1_i32.to_le_bytes());
        offer[12..16].copy_from_slice(&2_i32.to_le_bytes());
        offer[27..31].copy_from_slice(&150_000_i32.to_le_bytes());
        offer[32..36].copy_from_slice(&3_u32.to_le_bytes());
        offer[36..40].copy_from_slice(&9566_u32.to_le_bytes());
        offer[40..44].copy_from_slice(&(-1_i32).to_le_bytes());
        offer[44] = 19;
        bytes.extend(offer);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(3_u32.to_le_bytes());
        // Empty exchange list and scouting archive with two clubs.
        bytes.extend([0; 2 + 8 + 300 + 10 + 72 + 18 + 8]);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(Date::parse("2001-08-02").unwrap().encode());
        bytes.extend(3_u32.to_le_bytes());
        let staff_info = bytes.len();
        bytes.extend([0; 24 + 2 + 12 + 32 + 2 + 4 + 2]);
        bytes[staff_info + 8] = 0x40;
        bytes[staff_info + 16..staff_info + 18].copy_from_slice(&[0x5d, 1]);
        bytes[staff_info + 23] = 17;
        bytes[staff_info + 24 + 2 + 12 + CLUB_INFO_SIZE] = 125;
        let installments = staff_info + 24;
        bytes[installments..installments + 2].copy_from_slice(&2_i16.to_le_bytes());
        let rows: Vec<_> = [(350_000_i32, 1_i32, 0_i32, 9), (40_000, 0, 1, 2)]
            .into_iter()
            .flat_map(|(amount, buyer, seller, months)| {
                [amount, buyer, seller]
                    .into_iter()
                    .flat_map(i32::to_le_bytes)
                    .chain([months])
            })
            .collect();
        bytes.splice(installments + 2..installments + 2, rows);
        let clauses = installments + 2 + 2 * PENDING_INSTALLMENT_SIZE;
        bytes[clauses..clauses + 4].copy_from_slice(&1_u32.to_le_bytes());
        let resale: Vec<_> = [25]
            .into_iter()
            .chain([1_i32, 0, 2].into_iter().flat_map(i32::to_le_bytes))
            .collect();
        bytes.splice(clauses + 4..clauses + 4, resale);
        let appearances = clauses + 4 + COMPLETED_CLAUSE_SIZE;
        bytes[appearances..appearances + 4].copy_from_slice(&1_u32.to_le_bytes());
        let league: Vec<_> = [2_i32, 50_000]
            .into_iter()
            .flat_map(i32::to_le_bytes)
            .chain([12])
            .chain(0_i32.to_le_bytes())
            .collect();
        bytes.splice(appearances + 4..appearances + 4, league);
        let international = appearances + 4 + COMPLETED_CLAUSE_SIZE;
        bytes[international..international + 4].copy_from_slice(&1_u32.to_le_bytes());
        let caps: Vec<_> = [2_i32, 75_000]
            .into_iter()
            .flat_map(i32::to_le_bytes)
            .chain([10])
            .chain(0_i32.to_le_bytes())
            .collect();
        bytes.splice(international + 4..international + 4, caps);

        let layout = TransferLayout { clubs: 2, staff: 3 };
        let block = Block {
            offset: 0,
            size: bytes.len() as u64,
        };
        let transfer = ReleaseQueue::read(&mut Cursor::new(&bytes), block, 0, layout)
            .unwrap()
            .unwrap();
        let future = transfer.future_deal(2).unwrap();
        assert_eq!(future.destination, 1);
        assert_eq!(future.date.iso(), "2001-08-02");
        assert_eq!(future.fee, 150_000);
        let editable = transfer.editable_future(2).unwrap();
        assert_eq!(editable.contract_reference, 9566);
        assert_eq!(editable.offer_size, OFFER_WITH_SELF_LINK);
        assert!(transfer.has_agreed_deal(1));
        assert!(transfer.has_agreed_deal(2));
        assert!(!transfer.has_agreed_deal(0));
        let rows = transfer.installments(1).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(
            (rows[0].buyer, rows[0].amount, rows[0].months),
            (1, 350_000, 9)
        );
        assert_eq!(
            (rows[1].seller, rows[1].amount, rows[1].months),
            (1, 40_000, 2)
        );
        let clauses_read = transfer.completed_clauses().unwrap();
        assert_eq!(clauses_read.len(), 3);
        assert!(clauses_read[0].active);
        assert!(!clauses_read[1].active);
        assert_eq!(clauses_read[0].international_baseline, None);
        assert_eq!(clauses_read[1].international_baseline, None);
        assert!(clauses_read[2].active);
        assert_eq!(clauses_read[2].international_baseline, Some(17));
        assert_eq!(
            clauses_read[0].terms,
            CompletedTransferTerms::ResalePercent(25)
        );
        assert_eq!(
            (
                clauses_read[0].staff,
                clauses_read[0].recipient,
                clauses_read[0].buyer
            ),
            (2, 0, Some(1))
        );
        assert_eq!(
            clauses_read[1].terms,
            CompletedTransferTerms::LeagueAppearances {
                amount: 50_000,
                games: 12
            }
        );
        assert_eq!(transfer.loan_count_change(1, 2).unwrap(), (16, 125, 127));
        assert!(transfer.loan_count_change(1, 3).is_err());
        assert!(transfer.loan_count_change(2, 1).is_err());
        assert!(
            ReleaseQueue::read(
                &mut Cursor::new(&bytes),
                Block {
                    size: block.size - 1,
                    ..block
                },
                0,
                layout
            )
            .unwrap()
            .is_none()
        );
        bytes[installments + 2 + 12] = 0;
        let transfer = ReleaseQueue::read(&mut Cursor::new(&bytes), block, 0, layout)
            .unwrap()
            .unwrap();
        assert!(transfer.installments(1).is_none());
        assert!(transfer.has_agreed_deal(2));
        bytes[installments + 2 + 12] = 9;
        bytes[clauses + 4] = 101;
        let transfer = ReleaseQueue::read(&mut Cursor::new(&bytes), block, 0, layout)
            .unwrap()
            .unwrap();
        assert!(transfer.completed_clauses().is_none());
        assert_eq!(transfer.installments(1).unwrap().len(), 2);
        assert!(transfer.has_agreed_deal(2));
    }
}
