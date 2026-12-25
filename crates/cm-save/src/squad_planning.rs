use super::{Player, Session, YOUTH_MAX_AGE, formation, valid_ability};
use crate::contracts::ContractRecord;
use crate::date::Date;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

const PAGE_SIZE: usize = 15;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlanSection {
    Development,
    Contracts,
    Advice,
}

pub struct InternalCandidate {
    pub id: i32,
    pub name: String,
    pub ca: i16,
    pub linked_team: Option<String>,
    pub loan_end: Option<String>,
}

pub struct SquadNeed {
    pub internal: Option<InternalCandidate>,
    pub position: &'static str,
    pub reason: &'static str,
    pub minimum_ca: Option<i16>,
    pub maximum_age: Option<i16>,
}

pub struct SquadPlan {
    pub needs: Vec<SquadNeed>,
    pub retirements: [usize; 2],
    pub ages: [usize; 5],
    pub payroll: i64,
    pub top_three: i64,
    pub missing_wages: usize,
    pub savings: Option<i64>,
    pub missing_expiries: usize,
    pub expiring: Option<usize>,
    pub total: usize,
    pub start: usize,
    pub players: Vec<PlanPlayer>,
}

pub struct PlanPlayer {
    pub id: i32,
    pub name: String,
    pub age: Option<i16>,
    pub ca: Option<i16>,
    pub pa: Option<i16>,
    pub position: Option<&'static str>,
    pub starter: bool,
    pub underused: bool,
    pub retirement: (&'static str, Option<String>),
    pub successor: Option<(i32, String)>,
    pub prospect: bool,
    pub wage: Option<i32>,
    pub expiry: Option<String>,
    pub expiring: bool,
    pub release_fee: Option<i32>,
    pub clause_flags: [u8; 4],
    pub contract_kind: Option<&'static str>,
    pub loan_end: Option<String>,
    pub lent_out: bool,
    pub linked_team: Option<String>,
    pub surplus: bool,
}

fn age_group(age: Option<i16>) -> usize {
    match age {
        Some(..=YOUTH_MAX_AGE) => 0,
        Some(22..=26) => 1,
        Some(27..=31) => 2,
        Some(_) => 3,
        None => 4,
    }
}

fn due_soon(today: Option<Date>, expiry: Option<&str>) -> bool {
    let Some(today) = today else { return false };
    let Some(end) = expiry.and_then(|date| Date::parse(date).ok()) else {
        return false;
    };
    end >= today && today.add_months(6).is_some_and(|limit| end <= limit)
}

impl Session {
    pub fn squad_plan(
        &self,
        club: i32,
        shape: &str,
        section: PlanSection,
        reveal: bool,
        start: usize,
    ) -> crate::Result<SquadPlan> {
        let depth = self.recruitment_depth(Some(club), shape, false)?;
        let positions = formation(shape)?;
        let mut assigned = HashMap::new();
        let mut starters = HashSet::new();
        let mut backup_ca = Vec::new();
        for row in &depth.rows {
            for player in &row.starters {
                assigned.insert(player.id, row.position);
                starters.insert(player.id);
            }
            for player in &row.backups {
                assigned.insert(player.id, row.position);
                backup_ca.extend(player.ca);
            }
        }
        let development = section == PlanSection::Development;
        let mut ages = [0; 5];
        let mut players = Vec::new();
        let link = self.linked_team(club);
        for player in &self.players {
            let roster = self.player_directory_club(player);
            let member = roster == Some(club);
            let primary = player.contracts.primary;
            let owns = primary.is_some_and(|contract| contract.club == club);
            if !member && (development || !owns) {
                continue;
            }
            let loaned =
                player.contracts.loan.is_some() || self.new_loan_edits.contains_key(&player.id);
            let lent_out = !member && owns && loaned;
            // Linked reserves have their own squad, but the parent keeps the contract.
            let linked_team = link
                .filter(|link| {
                    !loaned
                        && !development
                        && if link.is_senior {
                            owns && roster == Some(link.partner)
                        } else {
                            member && primary.is_some_and(|c| c.club == link.partner)
                        }
                })
                .and_then(|link| self.club(link.partner));
            if !member && !lent_out && linked_team.is_none() {
                continue;
            }
            let age = self.player_age(player);
            if member {
                ages[age_group(age)] += 1;
            }
            let abilities = self.recruitment_abilities(player);
            let ca = valid_ability(abilities.ca);
            let pa = (development && reveal)
                .then(|| valid_ability(abilities.pa))
                .flatten();
            let prospect = age_group(age) == 0 && ca.zip(pa).is_some_and(|(ca, pa)| pa - ca >= 8);
            let starter = starters.contains(&player.id);
            let position = assigned.get(&player.id).copied();
            let status = self.pending_squad_state(player).map_or_else(
                || primary.map(|c| (c.role >> 4) & 7),
                |state| state.squad_status,
            );
            let underused = starter && owns && !loaned && matches!(status, Some(4..=7));
            let surplus = member
                && !loaned
                && owns
                && position.is_none()
                && age.is_some_and(|age| age > YOUTH_MAX_AGE)
                && !backup_ca.is_empty()
                && ca.is_some_and(|ca| {
                    i64::from(ca) * (backup_ca.len() as i64)
                        < backup_ca.iter().copied().map(i64::from).sum::<i64>()
                });
            let mut row = PlanPlayer {
                id: player.id,
                name: self.squad_name(player),
                age,
                ca,
                pa,
                position,
                starter,
                underused,
                retirement: self.retirement(player),
                successor: None,
                prospect,
                wage: None,
                expiry: None,
                expiring: false,
                release_fee: None,
                clause_flags: [0; 4],
                contract_kind: None,
                loan_end: None,
                lent_out,
                linked_team: linked_team.map(|team| team.name.clone()),
                surplus,
            };
            if linked_team.is_some() && !owns {
                row.wage = Some(0);
                row.contract_kind = Some("parent");
            } else if !development {
                self.plan_contract(player, owns, loaned, &mut row);
            }
            players.push(row);
        }

        if section != PlanSection::Contracts {
            let mut veterans: Vec<_> = players
                .iter()
                .enumerate()
                .filter(|(_, p)| p.starter && age_group(p.age) == 3)
                .collect();
            veterans.sort_by_key(|(_, p)| (Reverse(p.age), p.id));
            let (indices, slots): (Vec<_>, Vec<_>) = veterans
                .into_iter()
                .filter_map(|(i, p)| {
                    positions
                        .iter()
                        .position(|(pos, _)| Some(pos.key) == p.position)
                        .map(|slot| (i, slot))
                })
                .unzip();
            let mut candidates: Vec<_> = players
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    age_group(p.age) == 0 && !p.starter && !p.lent_out && p.ca.is_some()
                })
                .filter_map(|(i, p)| {
                    let player = self.player(p.id).ok()?;
                    (self.player_directory_club(player) == Some(club)
                        && player.contracts.loan.is_none()
                        && !self.new_loan_edits.contains_key(&p.id))
                    .then_some((i, player))
                })
                .collect();
            candidates.sort_by_key(|(i, p)| (Reverse(players[*i].ca), p.id));
            let fits: Vec<_> = candidates
                .iter()
                .map(|(_, p)| {
                    positions
                        .iter()
                        .map(|(pos, _)| self.fits_position(p, pos.ratings()))
                        .collect()
                })
                .collect();
            for (i, matched) in
                indices
                    .into_iter()
                    .zip(super::assign_players(&fits, &slots, &HashSet::new()))
            {
                players[i].successor = matched.map(|j| {
                    let p = &players[candidates[j].0];
                    (p.id, p.name.clone())
                });
            }
        }
        let mut needs = Vec::new();
        if section == PlanSection::Advice {
            let starter_ca: Vec<_> = depth
                .rows
                .iter()
                .flat_map(|row| &row.starters)
                .filter_map(|p| p.ca)
                .collect();
            let mean =
                |ca: &[i16]| (!ca.is_empty()).then(|| ca.iter().sum::<i16>() / ca.len() as i16);
            for row in &depth.rows {
                let gap = if row.starters.len() < row.slots {
                    Some(("starter", mean(&starter_ca)))
                } else if row.backups.len() < row.slots {
                    Some(("backup", mean(&backup_ca)))
                } else {
                    None
                };
                if let Some((reason, minimum_ca)) = gap {
                    needs.push(SquadNeed {
                        internal: None,
                        position: row.position,
                        reason,
                        minimum_ca,
                        maximum_age: None,
                    });
                }
                if players.iter().any(|p| {
                    p.position == Some(row.position)
                        && p.starter
                        && age_group(p.age) == 3
                        && p.successor.is_none()
                }) {
                    needs.push(SquadNeed {
                        internal: None,
                        position: row.position,
                        reason: "successor",
                        minimum_ca: None,
                        maximum_age: Some(YOUTH_MAX_AGE),
                    });
                }
            }
            needs.sort_by_key(|need| match need.reason {
                "starter" => 0,
                "backup" => 1,
                _ => 2,
            });
            // The player still belongs to another squad. Keep the vacancy and search link.
            let mut options = players
                .iter()
                .filter_map(|p| {
                    if !p.lent_out && p.linked_team.is_none() {
                        return None;
                    }
                    let player = self.player(p.id).ok()?;
                    if player.contracts.primary?.club != club
                        || self.transfer_edits.contains_key(&p.id)
                        || self.pending_exchange_for(player, None).is_some()
                        || self.future_transfer(player).is_some()
                    {
                        return None;
                    }
                    if p.lent_out {
                        let end = Date::parse(p.loan_end.as_deref()?).ok()?;
                        if end < self.current_date?
                            || (p.contract_kind != Some("rolling")
                                && Date::parse(p.expiry.as_deref()?).ok()? <= end)
                        {
                            return None;
                        }
                    }
                    Some((p, player, p.ca?))
                })
                .collect::<Vec<_>>();
            options.sort_by_key(|(p, _, ca)| (p.lent_out, Reverse(*ca), p.id));
            for need in &mut needs {
                let Some((position, _)) =
                    positions.iter().find(|(pos, _)| pos.key == need.position)
                else {
                    continue;
                };
                let ratings = position.ratings();
                if let Some(i) = options.iter().position(|(p, player, ca)| {
                    need.minimum_ca.is_none_or(|min| *ca >= min)
                        && need
                            .maximum_age
                            .is_none_or(|max| p.age.is_some_and(|age| age <= max))
                        && self.fits_position(player, ratings)
                }) {
                    let (p, _, ca) = options.remove(i);
                    need.internal = Some(InternalCandidate {
                        id: p.id,
                        name: p.name.clone(),
                        ca,
                        linked_team: p.linked_team.clone(),
                        loan_end: p.loan_end.clone(),
                    });
                }
            }
        }
        let mut wages: Vec<_> = players
            .iter()
            .filter_map(|row| row.wage.map(i64::from))
            .collect();
        wages.sort_unstable_by_key(|wage| Reverse(*wage));
        let surplus: Vec<_> = players.iter().filter(|row| row.surplus).collect();
        let savings = if !surplus.is_empty() && surplus.iter().all(|p| p.wage.is_none()) {
            None
        } else {
            Some(
                surplus
                    .iter()
                    .filter_map(|row| row.wage.map(i64::from))
                    .sum(),
            )
        };
        let missing_expiries = players
            .iter()
            .filter(|row| {
                row.contract_kind.is_none()
                    || (row.contract_kind == Some("fixed") && row.expiry.is_none())
            })
            .count();
        let expiring = self
            .current_date
            .and_then(|today| today.add_months(6))
            .filter(|_| {
                missing_expiries == 0
                    || players
                        .iter()
                        .any(|p| p.contract_kind == Some("fixed") && p.expiry.is_some())
            })
            .map(|_| players.iter().filter(|p| p.expiring).count());
        let retirements = ["announced", "forecast"]
            .map(|key| players.iter().filter(|p| p.retirement.0 == key).count());
        let missing_wages = players.len() - wages.len();
        match section {
            PlanSection::Development => players.sort_by_key(|row| {
                (
                    row.retirement.0 != "announced",
                    row.retirement.0 != "forecast",
                    row.retirement.1.clone(),
                    !row.underused,
                    !row.prospect,
                    row.age.is_none(),
                    row.age,
                    Reverse(row.ca),
                    row.id,
                )
            }),
            PlanSection::Contracts => players.sort_by_cached_key(|row| {
                (
                    !row.expiring,
                    row.expiring.then(|| row.expiry.clone()),
                    Reverse(row.wage),
                    row.id,
                )
            }),
            PlanSection::Advice => {
                players.retain(|row| row.expiring || row.underused || row.surplus);
                players.sort_by_key(|row| {
                    (
                        !row.expiring,
                        !row.underused,
                        row.expiry.clone(),
                        Reverse(row.wage),
                        row.id,
                    )
                });
            }
        }
        let total = players.len();
        let start = (start / PAGE_SIZE).min(total.saturating_sub(1) / PAGE_SIZE) * PAGE_SIZE;
        Ok(SquadPlan {
            needs,
            retirements,
            ages,
            payroll: wages.iter().sum(),
            top_three: wages.iter().take(3).sum(),
            missing_wages,
            savings,
            missing_expiries,
            expiring,
            total,
            start,
            players: players.into_iter().skip(start).take(PAGE_SIZE).collect(),
        })
    }

    fn plan_contract(&self, player: &Player, owns: bool, loaned: bool, row: &mut PlanPlayer) {
        let raw = self.live_contract_bytes(player);
        let terms = raw.map(ContractRecord::terms);
        let wage = terms
            .as_ref()
            .map(|terms| terms.wage)
            .filter(|&wage| wage >= 0);
        row.wage = if loaned {
            let share = if let Some(loan) = self.pending_new_loan(player) {
                row.loan_end = Some(loan.end);
                Some(loan.wage_share)
            } else if let Some(loan) = self.loan_contract(player) {
                row.loan_end = Some(loan.pending_end.unwrap_or(loan.ends_on));
                loan.pending_options.wage_share.or(loan.wage_share)
            } else {
                None
            };
            if owns {
                wage.zip(share)
                    .and_then(|(salary, contribution)| salary.checked_sub(contribution))
                    .filter(|&cost| cost >= 0)
            } else {
                share
            }
        } else if owns {
            wage
        } else {
            None
        };
        if loaned && !owns {
            row.contract_kind = Some("borrowed");
        }
        if owns && let Some(terms) = terms {
            row.contract_kind = Some(if terms.trial {
                "trial"
            } else if terms.rolling {
                "rolling"
            } else {
                "fixed"
            });
            if terms.trial {
                row.expiry = terms.ends_on;
                return;
            }
            row.clause_flags = raw
                .as_ref()
                .map(ContractRecord::release_clause_flags)
                .unwrap_or_default();
            if !terms.rolling {
                row.expiry = terms.ends_on;
                row.expiring = due_soon(self.current_date, row.expiry.as_deref());
            }
            row.release_fee = (terms.clauses.contains(&true) && terms.release_fee >= 0)
                .then_some(terms.release_fee);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_calendar_months_include_the_last_valid_day() {
        let today = Date::parse("2023-08-31").ok();
        assert!(due_soon(today, Some("2024-02-29")));
        assert!(!due_soon(today, Some("2024-03-01")));
        assert!(!due_soon(today, Some("2023-08-30")));
        assert!(!due_soon(None, Some("2023-09-15")));
        assert!(!due_soon(today, None));
    }

    #[test]
    fn age_bands_keep_unknown_separate() {
        assert_eq!(
            [
                Some(21),
                Some(22),
                Some(26),
                Some(27),
                Some(31),
                Some(32),
                None
            ]
            .map(age_group),
            [0, 1, 1, 2, 2, 3, 4]
        );
    }
}
