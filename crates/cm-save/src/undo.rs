use super::*;

fn store<T: PartialEq>(map: &mut BTreeMap<i32, T>, id: i32, original: T, value: T) {
    if value == original {
        map.remove(&id);
    } else {
        map.insert(id, value);
    }
}

pub(super) fn unknown() -> Error {
    invalid("A alteração selecionada está indisponível. Atualize a revisão.")
}

fn number<T: std::str::FromStr>(value: &str) -> Result<T> {
    value.parse().map_err(|_| unknown())
}

impl Session {
    pub fn undo_field(&mut self, id: i32, key: &str) -> Result<()> {
        if self.undo_quick_squad_player(id, key)? {
            return Ok(());
        }
        let player = self.player(id)?;
        if !player.editable {
            return Err(unknown());
        }
        let parts: Vec<_> = key.splitn(4, ':').collect();
        match parts.as_slice() {
            ["ability", field @ ("ca" | "pa")] => {
                let mut pending = self.pending(player).ok_or_else(unknown)?;
                if *field == "ca" {
                    pending.ca = player.abilities.ca;
                } else {
                    pending.pa = player.abilities.pa;
                }
                self.stage(id, pending)?;
            }
            ["name", slot] => {
                let entries = self.name_edits.get_mut(&id).ok_or_else(unknown)?;
                *entries
                    .get_mut(number::<usize>(slot)?)
                    .ok_or_else(unknown)? = None;
                if entries.iter().all(Option::is_none) {
                    self.name_edits.remove(&id);
                }
            }
            ["concern", bit] => {
                let mask = 1u64.checked_shl(number(bit)?).ok_or_else(unknown)?;
                let current = self
                    .concern_edits
                    .get(&id)
                    .filter(|v| **v & mask != 0)
                    .ok_or_else(unknown)?;
                self.set_concerns(id, *current & !mask);
            }
            ["retirement"] => {
                self.retirement_edits.remove(&id).ok_or_else(unknown)?;
            }
            ["birth"] | ["nations"] | ["nation", _] => {
                let original = IdentityEdit {
                    birth: player.birth,
                    nations: player.nations,
                };
                let previous = *self.identity_edits.get(&id).ok_or_else(unknown)?;
                let mut pending = previous;
                if let ["nation", slot] = parts.as_slice() {
                    let slot: usize = number(slot)?;
                    *pending.nations.get_mut(slot).ok_or_else(unknown)? = original.nations[slot];
                    if pending.nations[0] >= 0
                        && pending.nations[0] == pending.nations[1]
                        && original.nations != pending.nations
                    {
                        return Err(invalid(
                            "Desfaça primeiro a outra alteração de nacionalidade para evitar dois países iguais.",
                        ));
                    }
                } else if key == "nations" {
                    pending.nations = original.nations;
                } else {
                    pending.birth = original.birth;
                }
                if pending.nations != previous.nations
                    && let Some(loan) = self.new_loan_edits.get(&id)
                    && let Some(club) = self.club(loan.destination)
                    && self
                        .validate_loan_nationality(player, club, pending.nations)
                        .is_err()
                {
                    return Err(invalid(
                        "Desfaça primeiro o empréstimo pendente, que depende da nacionalidade editada.",
                    ));
                }
                store(&mut self.identity_edits, id, original, pending);
                if self.call_up_edits.contains_key(&id)
                    && let Err(error) = self.call_up_plan(&self.call_up_edits.clone())
                {
                    self.identity_edits.insert(id, previous);
                    return Err(error);
                }
            }
            ["international", field @ ("caps" | "goals" | "primary_only")] => {
                let original = player.international;
                let previous = *self.international_edits.get(&id).ok_or_else(unknown)?;
                let mut pending = previous;
                match *field {
                    "caps" => pending.caps = original.caps,
                    "goals" => pending.goals = original.goals,
                    _ => pending.primary_only = original.primary_only,
                }
                if (pending.caps, pending.goals) != (original.caps, original.goals)
                    && pending.caps == 0
                    && pending.goals > 0
                {
                    return Err(invalid(
                        "Para desfazer as partidas, desfaça primeiro os gols pela seleção.",
                    ));
                }
                store(&mut self.international_edits, id, original, pending);
                if self.call_up_edits.contains_key(&id)
                    && let Err(error) = self.call_up_plan(&self.call_up_edits.clone())
                {
                    self.international_edits.insert(id, previous);
                    return Err(error);
                }
            }
            ["attribute", field] => {
                let index = FIELDS
                    .iter()
                    .position(|f| f.key == *field)
                    .ok_or_else(unknown)?;
                let edits = self.attribute_edits.get_mut(&id).ok_or_else(unknown)?;
                edits.remove(&index).ok_or_else(unknown)?;
                if edits.is_empty() {
                    self.attribute_edits.remove(&id);
                }
            }
            ["preference", list, slot] => {
                let list: usize = number(list)?;
                let slot: usize = number(slot)?;
                let original = self
                    .preferences
                    .get(&player.preference_id)
                    .ok_or_else(unknown)?
                    .lists;
                let mut pending = *self.preference_edits.get(&id).ok_or_else(unknown)?;
                *pending
                    .get_mut(list)
                    .and_then(|row| row.get_mut(slot))
                    .ok_or_else(unknown)? = original[list][slot];
                let valid = self.prepare_preferences(
                    player,
                    pending.map(|row| row.map(|id| (id != EMPTY).then_some(id))),
                )?;
                self.set_preference_edit(id, original, valid.unwrap_or(original));
            }
            ["preferences", list] => {
                let list: usize = number(list)?;
                let original = self
                    .preferences
                    .get(&player.preference_id)
                    .ok_or_else(unknown)?
                    .lists;
                let mut pending = *self.preference_edits.get(&id).ok_or_else(unknown)?;
                *pending.get_mut(list).ok_or_else(unknown)? = original[list];
                self.set_preference_edit(id, original, pending);
            }
            ["suspension", record] => {
                let edits = self.suspension_edits.get_mut(&id).ok_or_else(unknown)?;
                edits.remove(&number(record)?).ok_or_else(unknown)?;
                if edits.is_empty() {
                    self.suspension_edits.remove(&id);
                }
            }
            ["new_suspension"] => {
                self.new_suspensions.remove(&id).ok_or_else(unknown)?;
            }
            ["squad", field] => self.undo_squad(id, field)?,
            ["contract", field] => self.undo_contract(id, field)?,
            ["history", row, field] => {
                let row: u32 = number(row)?;
                let original = self
                    .pending_career_history(player)
                    .into_iter()
                    .find(|entry| entry.id == row && entry.editable)
                    .ok_or_else(unknown)?
                    .original;
                let mut value = self.history_edits[&id][&row];
                match *field {
                    "starts" => value.starts = original.starts,
                    "substitute_apps" => value.substitute_apps = original.substitute_apps,
                    "goals" => value.goals = original.goals,
                    "assists" => value.assists = original.assists,
                    "yellow_cards" => value.yellow_cards = original.yellow_cards,
                    "red_cards" => value.red_cards = original.red_cards,
                    _ => return Err(unknown()),
                }
                self.stage_career_history(id, &[(row, value)])?;
            }
            ["call_up"] if self.call_up_edits.contains_key(&id) => {
                self.stage_call_up(id, player.national_team)?
            }
            ["loan"] | ["loan", _] => {
                let period = player
                    .contracts
                    .loan
                    .and_then(|loan| loan.loan_period)
                    .ok_or_else(unknown)?;
                let mut pending = self.loan_edits.get(&id).copied().ok_or_else(unknown)?;
                match parts.as_slice() {
                    ["loan"] if pending.recall || pending.end != period.end => {
                        if self
                            .contract_edits
                            .get(&id)
                            .and_then(|raw| Date::decode(raw[33..41].try_into().unwrap()))
                            .is_some_and(|end| period.end > end)
                        {
                            return Err(invalid(
                                "Desfaça primeiro a alteração no término do contrato principal.",
                            ));
                        }
                        pending.end = period.end;
                        pending.recall = false;
                    }
                    ["loan", "wage"] if pending.options.wage_share.is_some() => {
                        pending.options.wage_share = None
                    }
                    ["loan", "cup"] if pending.options.allow_cup_matches.is_some() => {
                        pending.options.allow_cup_matches = None
                    }
                    ["loan", "parent"] if pending.options.allow_parent_matches.is_some() => {
                        pending.options.allow_parent_matches = None
                    }
                    _ => return Err(unknown()),
                }
                store(
                    &mut self.loan_edits,
                    id,
                    LoanEdit::original(period),
                    pending,
                );
            }
            ["release"] => {
                self.release_edits.remove(&id).ok_or_else(unknown)?;
            }
            ["transfer"] => {
                self.transfer_edits.remove(&id).ok_or_else(unknown)?;
            }
            ["scheduled_transfer"] => {
                self.scheduled_transfer_edits
                    .remove(&id)
                    .ok_or_else(unknown)?;
            }
            ["new_loan"] => {
                self.new_loan_edits.remove(&id).ok_or_else(unknown)?;
            }
            _ => return Err(unknown()),
        }
        Ok(())
    }

    fn undo_squad(&mut self, id: i32, field: &str) -> Result<()> {
        let player = self.player(id)?;
        let original = self.squad_state(player);
        let mut pending = self.pending_squad_state(player).ok_or_else(unknown)?;
        match field {
            "club_team" => pending.club_team = original.club_team,
            "morale" => pending.morale = original.morale,
            "fitness" => pending.fitness = original.fitness,
            "match_fitness" => pending.match_fitness = original.match_fitness,
            "shirt_number" => pending.shirt_number = original.shirt_number,
            "squad_status" => pending.squad_status = original.squad_status,
            "transfer_status" => pending.transfer_status = original.transfer_status,
            "asking_price" => pending.asking_price = original.asking_price,
            "injury" => pending.injury = original.injury,
            "full_days" | "light_days" => {
                let before = original.injury.ok_or_else(unknown)?;
                let injury = pending.injury.as_mut().ok_or_else(unknown)?;
                if field == "full_days" {
                    injury.full_days = before.full_days;
                } else {
                    injury.light_days = before.light_days;
                }
                if *injury != before {
                    player
                        .fitness
                        .and_then(|fitness| fitness.injury)
                        .ok_or_else(unknown)?
                        .days_bytes(*injury)?;
                }
            }
            _ => return Err(unknown()),
        }
        self.set_squad_edit(id, original, pending);
        Ok(())
    }

    fn undo_contract(&mut self, id: i32, field: &str) -> Result<()> {
        let player = self.player(id)?;
        let record = player
            .contracts
            .primary
            .and_then(|contract| contract.terms)
            .ok_or_else(unknown)?;
        let original = ContractRecord::terms(record.raw);
        let mut terms = ContractRecord::terms(*self.contract_edits.get(&id).ok_or_else(unknown)?);
        if original.trial {
            if field != "end" {
                return Err(unknown());
            }
            self.contract_edits.remove(&id);
            return Ok(());
        }
        match field {
            "type" => terms.part_time = original.part_time,
            "duration" => terms.rolling = original.rolling,
            "wage" => terms.wage = original.wage,
            "start" => terms.starts_on.clone_from(&original.starts_on),
            "end" => terms.ends_on.clone_from(&original.ends_on),
            "fee" => terms.release_fee = original.release_fee,
            "clauses" => {
                terms.clauses = original.clauses;
                terms.release_fee = original.release_fee;
            }
            "bonus0" | "bonus1" | "bonus2" => {
                let slot: usize = number(&field[5..])?;
                terms.bonuses[slot] = original.bonuses[slot];
            }
            "clause0" | "clause1" | "clause2" | "clause3" => {
                let slot: usize = number(&field[6..])?;
                terms.clauses[slot] = original.clauses[slot];
            }
            _ => return Err(unknown()),
        }
        let pending = record.prepare(terms, self.current_date)?;
        let expiry = Date::decode(pending[33..41].try_into().unwrap());
        if field == "end" {
            let loan_end = self.loan_edits.get(&id).map(|loan| loan.end).or_else(|| {
                player
                    .contracts
                    .loan
                    .and_then(|loan| loan.loan_period)
                    .map(|loan| loan.end)
            });
            if loan_end.is_some_and(|loan| expiry.is_some_and(|end| loan > end)) {
                return Err(invalid(
                    "Desfaça primeiro a alteração no término do empréstimo.",
                ));
            }
            if self
                .transfer_edits
                .get(&id)
                .is_some_and(|transfer| expiry.is_none_or(|end| transfer.date >= end))
            {
                return Err(invalid(
                    "Desfaça primeiro a transferência pendente, que deve ocorrer antes do fim do contrato.",
                ));
            }
        }
        if self.new_loan_edits.get(&id).is_some_and(|loan| {
            expiry.is_none_or(|end| loan.end > end) || loan.wage_share > i32_at(&pending, 0)
        }) {
            return Err(invalid(
                "Desfaça primeiro o novo empréstimo, que depende destes termos do contrato.",
            ));
        }
        if self
            .loan_edits
            .get(&id)
            .and_then(|loan| loan.options.wage_share)
            .is_some_and(|share| share > i32_at(&pending, 0))
        {
            return Err(invalid(
                "Desfaça primeiro a alteração na contribuição semanal do empréstimo.",
            ));
        }
        store(&mut self.contract_edits, id, record.raw, pending);
        Ok(())
    }
}
