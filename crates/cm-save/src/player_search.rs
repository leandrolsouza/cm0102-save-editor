use super::{FIELDS, GOALKEEPER, Player, Session, matches_player_range};
use crate::{
    TransferKind,
    attributes::{Field, relative_rating},
    contracts::ContractRecord,
};

#[path = "scout_rating.rs"]
mod scout_rating;

type Bounds = (Option<i32>, Option<i32>);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayerContractFilters<'a> {
    pub kind: Option<&'a str>,
    pub hours: Option<&'a str>,
    pub agreement: Option<&'a str>,
    pub squad_status: Option<u8>,
    pub transfer_status: Option<u8>,
    pub clauses: [u8; 4],
    pub wage: Bounds,
    pub release_fee: Bounds,
    pub asking_price: Bounds,
}

pub struct PlayerStatRange<'a> {
    pub key: &'a str,
    pub bounds: Bounds,
}

pub struct PlayerSearchField {
    pub key: &'static str,
    pub group: &'static str,
    pub min: i32,
    pub max: i32,
}

const CLUB_REPUTATION: PlayerSearchField = PlayerSearchField {
    key: "club_reputation",
    group: "Reputação",
    min: 0,
    max: 10_000,
};

const SCOUT_RATING: PlayerSearchField = PlayerSearchField {
    key: "scout_rating",
    group: "Geral",
    min: 0,
    max: 100,
};

const SCOUT_THROW_INS: &str = "scout_throw_ins";

fn scout_throw_ins(raw: i32, ca: i16, goalkeeper: i32) -> i32 {
    let ca = (ca as u16).min(i16::MAX as u16) as i16;
    relative_rating(raw, ca, goalkeeper >= 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_throw_ins_on_both_sides_of_the_goalkeeper_threshold() {
        assert_eq!(scout_throw_ins(0, 100, 14), 13);
        assert_eq!(scout_throw_ins(0, 100, 15), 7);
        assert_eq!(scout_throw_ins(-125, 100, 15), 1);
        assert_eq!(scout_throw_ins(125, 100, 14), 20);
        assert_eq!(scout_throw_ins(0, 0, 14), 7);
    }
}

pub fn player_search_fields() -> impl Iterator<Item = PlayerSearchField> {
    FIELDS
        .iter()
        .filter_map(search_field)
        .chain([CLUB_REPUTATION, SCOUT_RATING])
}

fn search_field(field: &Field) -> Option<PlayerSearchField> {
    if field.key == "throw_ins" {
        return Some(PlayerSearchField {
            key: SCOUT_THROW_INS,
            group: field.group,
            min: 1,
            max: 20,
        });
    }
    let (min, max) = field.limits();
    // Only expose fields with a confirmed display scale.
    (min >= 0).then_some(PlayerSearchField {
        key: field.key,
        group: field.group,
        min,
        max,
    })
}

pub(super) struct StatRange {
    field_index: Option<usize>,
    field: PlayerSearchField,
    bounds: Bounds,
}

pub(super) fn resolve_stat_ranges(ranges: &[PlayerStatRange<'_>]) -> Option<Vec<StatRange>> {
    ranges
        .iter()
        .map(|range| {
            let (field_index, field) = if range.key == CLUB_REPUTATION.key {
                (None, CLUB_REPUTATION)
            } else if range.key == SCOUT_RATING.key {
                (None, SCOUT_RATING)
            } else {
                let (index, field) = FIELDS.iter().enumerate().find_map(|(index, field)| {
                    let field = search_field(field)?;
                    (field.key == range.key).then_some((index, field))
                })?;
                (Some(index), field)
            };
            let (min, max) = range.bounds;
            if [min, max]
                .into_iter()
                .flatten()
                .any(|value| !(field.min..=field.max).contains(&value))
            {
                return None;
            }
            Some(StatRange {
                field_index,
                field,
                bounds: range.bounds,
            })
        })
        .collect()
}

impl Session {
    pub fn player_scout_rating(&self, player: &Player) -> f64 {
        let ca = self.pending(player).unwrap_or(player.abilities).ca;
        scout_rating::percentage(ca, self.effective_raw_attributes(player))
    }

    pub(super) fn effective_raw_attributes<'a>(
        &'a self,
        player: &'a Player,
    ) -> impl Fn(usize) -> i32 + 'a {
        let edits = self.attribute_edits.get(&player.id);
        move |index: usize| {
            edits
                .and_then(|edits| edits.get(&index))
                .copied()
                .unwrap_or_else(|| FIELDS[index].raw(&player.attributes))
        }
    }

    pub(super) fn matches_player_stats(
        &self,
        player: &Player,
        club: Option<i32>,
        ca: i16,
        ranges: &[StatRange],
    ) -> bool {
        let raw = self.effective_raw_attributes(player);
        ranges.iter().all(|range| {
            if range.field.key == SCOUT_RATING.key {
                return scout_rating::matches_rating(ca, &raw, range.bounds);
            }
            matches_player_range(range.bounds, || {
                let value = if let Some(index) = range.field_index {
                    if range.field.key == SCOUT_THROW_INS {
                        scout_throw_ins(raw(index), ca, raw(GOALKEEPER))
                    } else {
                        FIELDS[index].display(raw(index), ca, raw(GOALKEEPER))
                    }
                } else {
                    self.club_profiles
                        .prepared_club_reputation(self.club(club?)?)
                };
                (range.field.min..=range.field.max)
                    .contains(&value)
                    .then_some(value)
            })
        })
    }

    pub(super) fn matches_player_contract(
        &self,
        player: &Player,
        filters: PlayerContractFilters<'_>,
    ) -> bool {
        if filters == PlayerContractFilters::default() {
            return true;
        }
        let needs_terms = filters.kind.is_some()
            || filters.hours.is_some()
            || filters.wage != (None, None)
            || filters.release_fee != (None, None)
            || filters.clauses != [0; 4];
        let released = self.release_edits.contains_key(&player.id);
        let contract = (!released).then_some(player.contracts.primary).flatten();
        let raw_terms = needs_terms
            .then(|| {
                contract?.terms.map(|record| {
                    self.contract_edits
                        .get(&player.id)
                        .copied()
                        .unwrap_or(record.raw)
                })
            })
            .flatten();
        let terms = raw_terms.map(ContractRecord::terms);
        let clause_flags = raw_terms
            .as_ref()
            .map(ContractRecord::release_clause_flags)
            .unwrap_or_default();
        filters.kind.is_none_or(|kind| match kind {
            "none" => {
                released
                    || (player.without_club
                        && player.no_loan_link
                        && contract.is_none()
                        && player.contracts.current.is_none())
            }
            "fixed" => terms
                .as_ref()
                .is_some_and(|terms| !terms.trial && !terms.rolling),
            "rolling" => terms.as_ref().is_some_and(|terms| terms.rolling),
            "trial" => terms.as_ref().is_some_and(|terms| terms.trial),
            _ => false,
        }) && filters.hours.is_none_or(|hours| {
            terms.as_ref().is_some_and(|terms| match hours {
                "full" => !terms.part_time && !terms.trial,
                "part" => terms.part_time && !terms.trial,
                _ => false,
            })
        }) && filters
            .agreement
            .is_none_or(|agreement| self.matches_player_agreement(player, agreement))
            && filters.squad_status.is_none_or(|role| {
                contract.is_some()
                    && self
                        .pending_squad_state(player)
                        .unwrap_or_else(|| self.squad_state(player))
                        .squad_status
                        == Some(role)
            })
            && filters.transfer_status.is_none_or(|status| {
                contract.is_some()
                    && self
                        .pending_squad_state(player)
                        .unwrap_or_else(|| self.squad_state(player))
                        .transfer_status
                        == Some(status)
            })
            && filters
                .clauses
                .into_iter()
                .enumerate()
                .all(|(index, condition)| {
                    condition == 0
                        || terms.as_ref().is_some_and(|terms| {
                            let flag = clause_flags[index];
                            !terms.trial
                                && match condition {
                                    1 => flag > 0,
                                    2 => flag == 1,
                                    3 => flag > 1,
                                    _ => false,
                                }
                        })
                })
            && matches_player_range(filters.wage, || {
                let terms = terms.as_ref()?;
                (!terms.trial && terms.wage >= 0).then_some(terms.wage)
            })
            && matches_player_range(filters.release_fee, || {
                let terms = terms.as_ref()?;
                (!terms.trial && terms.release_fee >= 0 && terms.clauses.contains(&true))
                    .then_some(terms.release_fee)
            })
            && matches_player_range(filters.asking_price, || {
                let amount = self
                    .pending_squad_state(player)
                    .unwrap_or_else(|| self.squad_state(player))
                    .asking_price?;
                (!released && amount >= 0).then_some(amount)
            })
    }

    fn matches_player_agreement(&self, player: &Player, filter: &str) -> bool {
        let saved = self.release_queue.as_ref().map(|(queue, _)| queue);
        let planned = self
            .transfer_edits
            .get(&player.id)
            .or_else(|| self.pending_exchange_for(player, None));
        let change = self.scheduled_transfer_edits.get(&player.id);
        let kind = planned.map(|deal| deal.kind).or_else(|| match change {
            Some(change) => change.update.map(|deal| deal.kind),
            None => saved?
                .future_deal(player.staff_id)
                .map(|deal| Self::scheduled_transfer_kind(player, deal)),
        });
        match filter {
            "pre_contract" => kind == Some(TransferKind::PreContract),
            "arranged" => {
                kind.is_some()
                    || (change.is_none()
                        && saved.is_some_and(|queue| queue.has_agreed_deal(player.staff_id)))
            }
            "unarranged" => {
                kind.is_none()
                    && (change.is_some()
                        || saved.is_some_and(|queue| !queue.has_agreed_deal(player.staff_id)))
            }
            _ => false,
        }
    }
}

pub(super) fn scout_rating_for(ca: i16, raw: impl Fn(usize) -> i32) -> f64 {
    scout_rating::percentage(ca, raw)
}
