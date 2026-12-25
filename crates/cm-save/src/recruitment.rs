use super::{Abilities, FIELDS, Player, PlayerPosition, Session, valid_ability};
use std::{
    cmp::Reverse,
    collections::{HashMap, HashSet},
};

#[path = "squad_planning.rs"]
mod planning;
pub use planning::{InternalCandidate, PlanPlayer, PlanSection, SquadNeed, SquadPlan};

pub(super) const YOUTH_MAX_AGE: i16 = 21;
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

pub struct AvailabilityIssue {
    pub id: i32,
    pub name: String,
    pub injury_days: Option<i16>,
    pub suspended: bool,
    pub unknown: bool,
}

pub struct SquadReport {
    pub issues: Vec<AvailabilityIssue>,
    pub squad_size: usize,
    pub average_age: Option<f64>,
    pub rows: Vec<RecruitmentDepth>,
}

pub struct DepthPlayer {
    pub role_rating: i32,
    pub side_rating: Option<i32>,
    pub other_positions: Vec<&'static str>,
    pub id: i32,
    pub name: String,
    pub ca: Option<i16>,
}

pub struct RecruitmentDepth {
    pub position: &'static str,
    pub slots: usize,
    pub starters: Vec<DepthPlayer>,
    pub backups: Vec<DepthPlayer>,
    pub alternative: Option<DepthPlayer>,
}

pub struct RecruitmentSelection<'a> {
    /// Use the depth chart ratings instead of the descriptive CM position when set.
    pub tactical_slot: Option<&'a str>,
    pub minimum_ca: Option<i16>,
    pub maximum_age: Option<i16>,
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

fn active_ban(ban: &crate::Suspension, today: Option<crate::date::Date>) -> Option<bool> {
    if ban.value == 0 || (ban.by_matches && ban.value <= u16::from(ban.served)) {
        return Some(false);
    }
    let start = crate::date::Date::parse(&ban.starts_on).ok()?;
    let elapsed = today?.days_since(start);
    Some(elapsed >= 0 && (ban.by_matches || elapsed < i32::from(ban.value)))
}

impl Session {
    fn squad_name(&self, player: &Player) -> String {
        match self.pending_names(player) {
            Some([first, last, ""]) => format!("{first} {last}").trim().to_owned(),
            Some([_, _, common]) => common.to_owned(),
            None => player.name.clone(),
        }
    }

    fn availability_issue(&self, player: &Player) -> Option<AvailabilityIssue> {
        let original = player.fitness.and_then(|record| record.injury);
        let injury_days = self
            .pending_squad_state(player)
            .map_or_else(
                || original.map(|injury| injury.recovery),
                |state| state.injury,
            )
            .map(|injury| injury.full_days);
        let mut unknown = !self.discipline_decoded
            || player
                .fitness
                .is_none_or(|record| record.injury_index != -1 && original.is_none());
        let mut suspended = self.pending_new_suspension(player).is_some();
        for ban in self.suspensions(player) {
            match active_ban(&ban, self.current_date) {
                Some(active) => suspended |= active,
                None => unknown = true,
            }
        }
        (injury_days.is_some() || suspended || unknown).then(|| AvailabilityIssue {
            id: player.id,
            name: self.squad_name(player),
            injury_days,
            suspended,
            unknown,
        })
    }

    pub fn recruitment_depth(
        &self,
        club: Option<i32>,
        shape: &str,
        available_only: bool,
    ) -> crate::Result<SquadReport> {
        let positions = formation(shape)?;
        if club.is_some_and(|id| self.club(id).is_none()) {
            return Err(crate::invalid("Selecione um clube do save."));
        }
        let ratings: Vec<_> = positions
            .iter()
            .map(|(position, _)| position.ratings())
            .collect();
        let mut issues = Vec::new();
        let mut squad: Vec<_> = self
            .players
            .iter()
            .filter(|player| club.is_some_and(|id| self.player_directory_club(player) == Some(id)))
            .filter(|player| {
                if let Some(issue) = self.availability_issue(player) {
                    issues.push(issue);
                    !available_only
                } else {
                    true
                }
            })
            .map(|player| (player, self.recruitment_abilities(player).ca))
            .collect();
        squad.sort_unstable_by_key(|(player, ca)| (Reverse(valid_ability(*ca)), player.id));
        let fits: Vec<Vec<bool>> = squad
            .iter()
            .map(|(player, _)| {
                ratings
                    .iter()
                    .map(|&rating| self.fits_position(player, rating))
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
        let rows = positions
            .iter()
            .enumerate()
            .map(|(index, (position, count))| {
                let describe = |candidate: usize| {
                    let (player, ca) = squad[candidate];
                    let (role, side) = ratings[index];
                    DepthPlayer {
                        id: player.id,
                        name: self.squad_name(player),
                        ca: valid_ability(ca),
                        role_rating: self.position_rating(player, role),
                        side_rating: side.map(|field| self.position_rating(player, field)),
                        other_positions: positions
                            .iter()
                            .enumerate()
                            .filter(|(other, _)| *other != index && fits[candidate][*other])
                            .map(|(_, (position, _))| position.key)
                            .collect(),
                    }
                };
                let selected = |assignments: &[Option<usize>]| {
                    slots
                        .iter()
                        .zip(assignments)
                        .filter(|&(&slot, _)| slot == index)
                        .filter_map(|(_, &player)| player)
                        .map(describe)
                        .collect()
                };
                RecruitmentDepth {
                    position: position.key,
                    slots: *count,
                    starters: selected(&starters),
                    backups: selected(&backups),
                    alternative: alternative(&fits, &slots, &used, &backups, index).map(describe),
                }
            })
            .collect();
        let ages = squad
            .iter()
            .filter_map(|(player, _)| self.player_age(player));
        let count = ages.clone().count();
        Ok(SquadReport {
            issues,
            squad_size: squad.len(),
            average_age: (count > 0).then(|| ages.map(f64::from).sum::<f64>() / count as f64),
            rows,
        })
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
        let tactical_ratings = selection
            .tactical_slot
            .map(|key| {
                [GK, DL, DC, DR, ML, MC, MR, AML, AMR, ST]
                    .into_iter()
                    .find(|position| position.key == key)
                    .map(Position::ratings)
                    .ok_or_else(|| crate::invalid("Escolha uma posição do diagnóstico."))
            })
            .transpose()?;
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
        let exchange_staff: HashSet<_> = self
            .transfer_edits
            .values()
            .filter_map(|deal| deal.exchange.map(|exchange| exchange.owner))
            .collect();
        let mut bargains = Vec::new();
        let mut free_agents = Vec::new();
        let mut prospects = Vec::new();
        for (player_index, player) in self.players.iter().enumerate() {
            let club = self.player_directory_club(player);
            if club == Some(owner)
                || player
                    .contracts
                    .primary
                    .is_some_and(|contract| contract.club == owner)
                || self.transfer_edits.contains_key(&player.id)
                || exchange_staff.contains(&player.staff_id)
            {
                continue;
            }
            let Abilities { ca, pa } = self.recruitment_abilities(player);
            let Some(ca) = valid_ability(ca).filter(|&ca| ca <= squad_ability + 12) else {
                continue;
            };
            let age = self.player_age(player);
            if selection.minimum_ca.is_some_and(|min| ca < min)
                || selection
                    .maximum_age
                    .is_some_and(|max| age.is_none_or(|age| age > max))
            {
                continue;
            }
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
            if let Some(ratings) = tactical_ratings {
                if !self.fits_position(player, ratings) {
                    continue;
                }
            } else if (selection.role.is_some() || selection.side.is_some())
                && !self
                    .player_position(player)
                    .matches_filters(selection.role.as_slice(), selection.side.as_slice())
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
            .filter(|player| self.player_directory_club(player) == Some(owner))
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

    fn recruitment_abilities(&self, player: &Player) -> Abilities {
        self.pending(player).unwrap_or(player.abilities)
    }
}

// A backup from another role can also be an alternative, but never fills two slots.
fn alternative(
    fits: &[Vec<bool>],
    slots: &[usize],
    starters: &HashSet<usize>,
    backups: &[Option<usize>],
    role: usize,
) -> Option<usize> {
    (0..fits.len()).find(|candidate| {
        fits[*candidate][role]
            && !starters.contains(candidate)
            && !slots
                .iter()
                .zip(backups)
                .any(|(&slot, backup)| slot == role && *backup == Some(*candidate))
    })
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
    fn active_bans_respect_start_expiry_removal_and_served_matches() {
        let date = |day| crate::date::Date::from_ordinal(2001, day);
        let mut ban = crate::Suspension {
            id: 0,
            authorities: vec![0],
            starts_on: date(10).unwrap().iso(),
            by_matches: false,
            served: 0,
            original: 3,
            value: 3,
            can_remove: true,
        };
        assert_eq!(active_ban(&ban, None), None);
        assert_eq!(active_ban(&ban, date(9)), Some(false));
        assert_eq!(active_ban(&ban, date(10)), Some(true));
        assert_eq!(active_ban(&ban, date(12)), Some(true));
        assert_eq!(active_ban(&ban, date(13)), Some(false));
        ban.by_matches = true;
        assert_eq!(active_ban(&ban, date(13)), Some(true));
        ban.served = 3;
        assert_eq!(active_ban(&ban, date(13)), Some(false));
        ban.value = 0;
        assert_eq!(active_ban(&ban, None), Some(false));
    }

    #[test]
    fn shared_alternative_does_not_fill_a_second_backup_slot() {
        let fits = [vec![true, false], vec![false, true], vec![true, true]];
        let used = HashSet::from([0, 1]);
        let slots = [0, 1];
        let backups = assign_players(&fits, &slots, &used);
        assert_eq!(alternative(&fits, &slots, &used, &backups, 0), None);
        assert_eq!(alternative(&fits, &slots, &used, &backups, 1), Some(2));
        assert_eq!(backups, [Some(2), None]);
    }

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
