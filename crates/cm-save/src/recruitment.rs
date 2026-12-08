use super::{Abilities, Date, FIELDS, Player, PlayerPosition, Session};
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
};

const MIN_POSITION: i32 = 15;
const YOUTH_MAX_AGE: i16 = 21;
const SHORTLIST_SIZE: usize = 10;

#[derive(Clone, Copy)]
struct Position {
    key: &'static str,
    role: &'static str,
    side: Option<&'static str>,
}

impl Position {
    const fn new(key: &'static str, role: &'static str, side: Option<&'static str>) -> Self {
        Self { key, role, side }
    }

    fn ratings(self) -> (usize, Option<usize>) {
        let index = |key| FIELDS.iter().position(|field| field.key == key).unwrap();
        (index(self.role), self.side.map(index))
    }
}

const GK: Position = Position::new("goalkeeper", "goalkeeper", None);
const DL: Position = Position::new("leftBack", "defender", Some("left_side"));
const DC: Position = Position::new("centreBack", "defender", Some("central"));
const DR: Position = Position::new("rightBack", "defender", Some("right_side"));
const ML: Position = Position::new("leftMidfield", "midfielder", Some("left_side"));
const MC: Position = Position::new("centralMidfield", "midfielder", Some("central"));
const MR: Position = Position::new("rightMidfield", "midfielder", Some("right_side"));
const AML: Position = Position::new("leftAttack", "attacking_midfielder", Some("left_side"));
const AMR: Position = Position::new("rightAttack", "attacking_midfielder", Some("right_side"));
const ST: Position = Position::new("striker", "attacker", Some("central"));

fn formation(key: &str) -> crate::Result<&'static [(Position, usize)]> {
    match key {
        "442" => Ok(&[
            (GK, 1),
            (DL, 1),
            (DC, 2),
            (DR, 1),
            (ML, 1),
            (MC, 2),
            (MR, 1),
            (ST, 2),
        ]),
        "433" => Ok(&[
            (GK, 1),
            (DL, 1),
            (DC, 2),
            (DR, 1),
            (MC, 3),
            (AML, 1),
            (AMR, 1),
            (ST, 1),
        ]),
        _ => Err(crate::invalid("Escolha uma formação de análise.")),
    }
}

pub struct RecruitmentDepth {
    pub position: &'static str,
    pub slots: usize,
    pub starters: Vec<String>,
    pub backups: Vec<String>,
}

pub struct RecruitmentSelection<'a> {
    pub club: Option<i32>,
    pub role: Option<&'a str>,
    pub side: Option<&'a str>,
    pub show_potential: bool,
}

pub struct RecruitmentCandidate<'a> {
    pub id: i32,
    pub name: &'a str,
    pub club: Option<&'a str>,
    pub playing_position: PlayerPosition,
    pub age: Option<i16>,
    pub ca: i16,
    pub pa: Option<i16>,
    pub asking_price: i32,
    pub wage: Option<i32>,
}

pub struct RecruitmentMarket<'a> {
    pub limits: Option<RecruitmentLimits>,
    pub bargains: Vec<RecruitmentCandidate<'a>>,
    pub free_agents: Vec<RecruitmentCandidate<'a>>,
    pub prospects: Vec<RecruitmentCandidate<'a>>,
    pub interest_available: bool,
    pub interest_incomplete: bool,
}

pub struct RecruitmentLimits {
    pub maximum_fee: Option<i64>,
    pub weekly_wage: Option<i32>,
    pub squad_ability: Option<i16>,
}

impl RecruitmentLimits {
    fn paid_cost(&self, fee: i32, wage: i32) -> Option<i64> {
        (fee > 0
            && wage >= 0
            && self
                .maximum_fee
                .is_some_and(|limit| i64::from(fee) <= limit)
            && self.weekly_wage.is_some_and(|limit| wage <= limit))
        .then(|| i64::from(fee) + 52 * i64::from(wage))
    }
}

#[derive(Clone, Copy)]
struct RatedCandidate {
    player_index: usize,
    club: Option<i32>,
    age: Option<i16>,
    ca: i16,
    pa: Option<i16>,
    fee: i32,
    wage: Option<i32>,
    cost: i64,
}

fn value_score(cost: i64, ability: i16, floor: i16) -> i64 {
    cost * 100 / i64::from(10 + ability - floor)
}

fn prospect_potential(
    age: Option<i16>,
    ca: i16,
    pa: Option<i16>,
    squad_ability: i16,
) -> Option<i16> {
    pa.filter(|&pa| {
        age.is_some_and(|age| age <= YOUTH_MAX_AGE)
            && ca >= squad_ability - 30
            && pa >= (squad_ability + 5).min(200)
            && pa - ca >= 8
    })
}

impl Session {
    pub fn recruitment_depth(
        &self,
        club: Option<i32>,
        shape: &str,
    ) -> crate::Result<Vec<RecruitmentDepth>> {
        let positions = formation(shape)?;
        if club.is_some_and(|id| self.club(id).is_none()) {
            return Err(crate::invalid("Selecione um clube do save."));
        }
        let ratings: Vec<_> = positions
            .iter()
            .map(|(position, _)| position.ratings())
            .collect();
        let mut squad: Vec<_> = self
            .players
            .iter()
            .filter(|player| club.is_some_and(|id| self.prepared_player_club(player) == Some(id)))
            .map(|player| (player, self.recruitment_abilities(player).ca))
            .collect();
        squad.sort_unstable_by_key(|(player, ca)| (Reverse(valid_ability(*ca)), player.id));
        let fits: Vec<Vec<bool>> = squad
            .iter()
            .map(|(player, _)| {
                ratings
                    .iter()
                    .map(|&rating| self.recruitment_fit(player, rating))
                    .collect()
            })
            .collect();
        let slots: Vec<_> = positions
            .iter()
            .enumerate()
            .flat_map(|(index, (_, count))| std::iter::repeat_n(index, *count))
            .collect();
        let starters = assign_players(&fits, &slots, &HashSet::new());
        let used = starters.iter().flatten().copied().collect();
        let backups = assign_players(&fits, &slots, &used);
        Ok(positions
            .iter()
            .enumerate()
            .map(|(index, (position, count))| {
                let names = |assignments: &[Option<usize>]| {
                    slots
                        .iter()
                        .zip(assignments)
                        .filter(|&(&slot, _)| slot == index)
                        .filter_map(|(_, &player)| player)
                        .map(|player| squad[player].0.name.clone())
                        .collect()
                };
                RecruitmentDepth {
                    position: position.key,
                    slots: *count,
                    starters: names(&starters),
                    backups: names(&backups),
                }
            })
            .collect())
    }

    pub fn recruitment_market<'a>(
        &'a mut self,
        selection: RecruitmentSelection<'_>,
    ) -> crate::Result<RecruitmentMarket<'a>> {
        self.recruitment_market_with_interest(selection, false)
    }

    pub fn recruitment_market_with_interest<'a>(
        &'a mut self,
        selection: RecruitmentSelection<'_>,
        interested_only: bool,
    ) -> crate::Result<RecruitmentMarket<'a>> {
        let interest_rules = self.recruitment_interest_rules();
        let mut market = RecruitmentMarket {
            limits: None,
            bargains: Vec::new(),
            free_agents: Vec::new(),
            prospects: Vec::new(),
            interest_available: false,
            interest_incomplete: false,
        };
        let Some(owner) = selection.club else {
            return Ok(market);
        };
        market.interest_available = interest_rules.is_some()
            && self
                .managed_clubs()
                .next()
                .is_some_and(|club| club.id == owner);
        let limits = self.recruitment_limits(owner)?;
        let Some(squad_ability) = limits.squad_ability else {
            market.limits = Some(limits);
            return Ok(market);
        };

        let bargain_floor = (squad_ability - 5).max(1);
        let free_floor = (squad_ability - 12).max(1);
        let potential_floor = (squad_ability + 5).min(200);
        let mut bargains = Vec::new();
        let mut free_agents = Vec::new();
        let mut prospects = Vec::new();
        for (player_index, player) in self.players.iter().enumerate() {
            let club = self.prepared_player_club(player);
            if club == Some(owner) {
                continue;
            }
            let Abilities { ca, pa } = self.recruitment_abilities(player);
            let Some(ca) = valid_ability(ca).filter(|&ca| ca <= squad_ability + 12) else {
                continue;
            };
            let age = self.recruitment_age(player);
            let prospect = prospect_potential(age, ca, valid_ability(pa), squad_ability);
            if ca < free_floor && prospect.is_none() {
                continue;
            }
            let (fee, wage, cost) = if club.is_none() && self.free_agent_arrival(player).is_some() {
                // Use the club's wage benchmark only for comparing free prospects with paid ones.
                (0, None, 52 * i64::from(limits.weekly_wage.unwrap_or(0)))
            } else {
                if club.is_none()
                    || (ca < bargain_floor && prospect.is_none())
                    || self
                        .release_queue
                        .as_ref()
                        .is_some_and(|(queue, _)| queue.future_deal(player.staff_id).is_some())
                {
                    continue;
                }
                let fee = self
                    .pending_squad_state(player)
                    .and_then(|state| state.asking_price)
                    .unwrap_or(player.asking_price);
                let Some(wage) = self.recruitment_wage(player) else {
                    continue;
                };
                let Some(cost) = limits.paid_cost(fee, wage) else {
                    continue;
                };
                (fee, Some(wage), cost)
            };
            if (selection.role.is_some() || selection.side.is_some())
                && !self
                    .player_position(player)
                    .matches_filters(selection.role, selection.side)
            {
                continue;
            }
            let row = RatedCandidate {
                player_index,
                club,
                age,
                ca,
                pa: prospect,
                fee,
                wage,
                cost,
            };
            if fee == 0 && ca >= free_floor {
                free_agents.push(row);
            } else if fee > 0 && ca >= bargain_floor {
                bargains.push(row);
            }
            if prospect.is_some() {
                prospects.push(row);
            }
        }

        bargains.sort_unstable_by_key(|row| {
            (
                value_score(row.cost, row.ca, bargain_floor),
                row.fee,
                Reverse(row.ca),
                self.players[row.player_index].id,
            )
        });
        free_agents
            .sort_unstable_by_key(|row| (Reverse(row.ca), self.players[row.player_index].id));
        prospects.sort_unstable_by_key(|row| {
            let pa = row.pa.expect("prospect has a potential rating");
            (
                value_score(row.cost, pa, potential_floor),
                Reverse(pa),
                row.fee,
                self.players[row.player_index].id,
            )
        });
        if let Some(rules) = interest_rules.filter(|_| interested_only && market.interest_available)
        {
            let mut decisions = HashMap::new();
            for rows in [&mut bargains, &mut free_agents, &mut prospects] {
                let mut keep = 0;
                for index in 0..rows.len() {
                    if keep == SHORTLIST_SIZE {
                        break;
                    }
                    let id = self.players[rows[index].player_index].id;
                    let decision = match decisions.entry(id) {
                        std::collections::hash_map::Entry::Occupied(entry) => *entry.get(),
                        std::collections::hash_map::Entry::Vacant(entry) => {
                            *entry.insert(self.matches_saved_interest(id, owner, rules)?)
                        }
                    };
                    match decision {
                        Some(true) => {
                            rows.swap(keep, index);
                            keep += 1;
                        }
                        Some(false) => {}
                        None => market.interest_incomplete = true,
                    }
                }
                rows.truncate(keep);
            }
        }
        let candidate = |row: RatedCandidate, show_potential| {
            let player = &self.players[row.player_index];
            RecruitmentCandidate {
                id: player.id,
                name: &player.name,
                club: row
                    .club
                    .and_then(|id| self.club(id))
                    .map(|club| club.name.as_str()),
                playing_position: self.player_position(player),
                age: row.age,
                ca: row.ca,
                pa: if show_potential { row.pa } else { None },
                asking_price: row.fee,
                wage: row.wage,
            }
        };
        market.bargains = bargains
            .into_iter()
            .take(SHORTLIST_SIZE)
            .map(|row| candidate(row, false))
            .collect();
        market.free_agents = free_agents
            .into_iter()
            .take(SHORTLIST_SIZE)
            .map(|row| candidate(row, false))
            .collect();
        market.prospects = prospects
            .into_iter()
            .take(SHORTLIST_SIZE)
            .map(|row| candidate(row, selection.show_potential))
            .collect();
        market.limits = Some(limits);
        Ok(market)
    }

    fn recruitment_limits(&mut self, owner: i32) -> crate::Result<RecruitmentLimits> {
        let maximum_fee = self.recruitment_budget(owner)?.map(|budget| budget / 5);
        let mut abilities = Vec::new();
        let mut wages = Vec::new();
        for player in self
            .players
            .iter()
            .filter(|player| self.prepared_player_club(player) == Some(owner))
        {
            abilities.extend(valid_ability(self.recruitment_abilities(player).ca));
            wages.extend(self.recruitment_wage(player).filter(|&wage| wage > 0));
        }
        abilities.sort_unstable_by_key(|&ca| Reverse(ca));
        let starters = abilities.len().min(11);
        let squad_ability = abilities
            .get(starters / 2)
            .map(|&lower| (lower + abilities[starters.saturating_sub(1) / 2]) / 2);
        wages.sort_unstable();
        let weekly_wage = wages.get(wages.len().saturating_sub(1) * 3 / 4).copied();
        Ok(RecruitmentLimits {
            maximum_fee,
            weekly_wage,
            squad_ability,
        })
    }

    fn recruitment_wage(&self, player: &Player) -> Option<i32> {
        let (original, pending, _) = self.contract_terms(player)?;
        let amount = pending.unwrap_or(original).wage;
        (amount >= 0).then_some(amount)
    }

    fn recruitment_fit(&self, player: &Player, (role, side): (usize, Option<usize>)) -> bool {
        let rating = |index| self.position_rating(player, index);
        (MIN_POSITION..=20).contains(&rating(role))
            && side.is_none_or(|index| (MIN_POSITION..=20).contains(&rating(index)))
    }

    fn recruitment_abilities(&self, player: &Player) -> Abilities {
        self.pending(player).unwrap_or(player.abilities)
    }

    fn recruitment_age(&self, player: &Player) -> Option<i16> {
        let birth = self
            .identity_edits
            .get(&player.id)
            .map_or(player.birth, |identity| identity.birth);
        Date::decode(birth[..8].try_into().unwrap())?.age_at(self.current_date?)
    }
}

fn valid_ability(value: i16) -> Option<i16> {
    (1..=200).contains(&value).then_some(value)
}

fn assign_players(
    fits: &[Vec<bool>],
    slots: &[usize],
    used: &HashSet<usize>,
) -> Vec<Option<usize>> {
    let mut assignments = vec![None; slots.len()];
    for player in 0..fits.len() {
        if !used.contains(&player) {
            assign_slot(
                player,
                fits,
                slots,
                &mut assignments,
                &mut vec![false; slots.len()],
            );
        }
    }
    assignments
}

fn assign_slot(
    player: usize,
    fits: &[Vec<bool>],
    slots: &[usize],
    assignments: &mut [Option<usize>],
    seen: &mut [bool],
) -> bool {
    for (index, &slot) in slots.iter().enumerate() {
        if seen[index] || !fits[player][slot] {
            continue;
        }
        seen[index] = true;
        if assignments[index].is_none_or(|other| assign_slot(other, fits, slots, assignments, seen))
        {
            assignments[index] = Some(player);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paid_opportunities_require_known_costs_within_both_limits() {
        let mut limits = RecruitmentLimits {
            maximum_fee: Some(75_000),
            weekly_wage: Some(800),
            squad_ability: Some(70),
        };
        assert_eq!(limits.paid_cost(75_000, 800), Some(116_600));
        assert_eq!(limits.paid_cost(75_001, 800), None);
        assert_eq!(limits.paid_cost(75_000, 801), None);
        assert_eq!(limits.paid_cost(0, 700), None);
        assert_eq!(limits.paid_cost(10_000, -1), None);
        limits.maximum_fee = None;
        assert_eq!(limits.paid_cost(10_000, 700), None);
        limits.maximum_fee = Some(75_000);
        limits.weekly_wage = None;
        assert_eq!(limits.paid_cost(10_000, 700), None);
    }

    #[test]
    fn a_versatile_player_fills_one_slot_after_reassignment() {
        let fits = [vec![true, true], vec![true, false], vec![true, true]];
        let starters = assign_players(&fits, &[0, 1], &HashSet::new());
        assert_eq!(starters, [Some(1), Some(0)]);
        let backups = assign_players(&fits, &[0, 1], &starters.into_iter().flatten().collect());
        assert_eq!(backups, [Some(2), None]);
    }
}
