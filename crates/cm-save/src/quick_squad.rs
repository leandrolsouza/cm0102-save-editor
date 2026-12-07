use super::*;
use crate::InjuryRecovery;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickSquadField {
    Fitness,
    Morale,
    MatchFitness,
    Injury,
    Suspension(u16),
    Ca,
    Pa,
    Attribute(usize),
}

impl QuickSquadField {
    pub fn review_key(self) -> String {
        match self {
            Self::Fitness => "squad:fitness".into(),
            Self::Morale => "squad:morale".into(),
            Self::MatchFitness => "squad:match_fitness".into(),
            Self::Injury => "squad:injury".into(),
            Self::Suspension(id) => format!("suspension:{id}"),
            Self::Ca => "ability:ca".into(),
            Self::Pa => "ability:pa".into(),
            Self::Attribute(index) => format!("attribute:{}", FIELDS[index].key),
        }
    }

    fn squad_value(self, state: SquadState) -> Option<Value> {
        match self {
            Self::Fitness => state.fitness.map(|value| Value::Number(value.into())),
            Self::Morale => Some(Value::Number(state.morale.into())),
            Self::MatchFitness => state.match_fitness.map(|value| Value::Number(value.into())),
            Self::Injury => Some(Value::Injury(state.injury)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickSquadAction {
    Fitness(i16),
    Morale(i16),
    Recover {
        match_fitness: bool,
    },
    Heal,
    ClearSuspensions,
    Cash(i32),
    Abilities {
        ca: Option<i16>,
        pa: Option<i16>,
    },
    Attributes {
        technical: bool,
        mental: bool,
        physical: bool,
        goalkeeping: bool,
    },
}

impl QuickSquadAction {
    pub fn key(self) -> &'static str {
        match self {
            Self::Fitness(_) => "fitness",
            Self::Morale(_) => "morale",
            Self::Recover { .. } => "recover",
            Self::Heal => "heal",
            Self::ClearSuspensions => "suspensions",
            Self::Cash(_) => "cash",
            Self::Abilities { .. } => "abilities",
            Self::Attributes { .. } => "attributes",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Value {
    Number(i32),
    Injury(Option<InjuryRecovery>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickSquadRow {
    pub player_id: i32,
    pub field: QuickSquadField,
    pub before: i32,
    pub after: i32,
    pub by_matches: bool,
    pub starts_on: Option<String>,
    original: Value,
    current: Value,
    target: Value,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickSquadPreview {
    pub id: u32,
    pub rows: Vec<QuickSquadRow>,
    pub balance: Option<(i32, i32)>,
    pub skipped: usize,
    pub unchanged: usize,
    pub already_staged: usize,
}

#[derive(Clone, Copy)]
struct Request {
    club: i32,
    squad: Option<u8>,
    action: QuickSquadAction,
}

#[derive(Default)]
pub(super) struct QuickSquad {
    next_id: u32,
    preview: Option<(Request, QuickSquadPreview)>,
    batches: BTreeMap<u32, (Request, Vec<QuickSquadRow>)>,
    pub(super) balance_before: BTreeMap<i32, i32>,
}

impl QuickSquad {
    pub(super) fn clear(&mut self) {
        self.preview = None;
        self.batches.clear();
        self.balance_before.clear();
    }

    pub(super) fn detach(&mut self, player: i32, changed: impl Fn(QuickSquadField) -> bool) {
        for (_, rows) in self.batches.values_mut() {
            rows.retain(|row| row.player_id != player || !changed(row.field));
        }
        self.batches.retain(|_, (_, rows)| !rows.is_empty());
    }

    pub(super) fn detach_changed_fields(
        &mut self,
        player: i32,
        before: SquadState,
        after: SquadState,
    ) {
        self.detach(player, |field| {
            field.squad_value(before) != field.squad_value(after)
        });
    }
}

fn stale_preview() -> Error {
    invalid("O elenco ou as alterações preparadas mudaram. Gere uma nova prévia.")
}

fn update_field<K: Ord, V: Eq>(
    edits: &mut BTreeMap<i32, BTreeMap<K, V>>,
    player: i32,
    key: K,
    original: V,
    target: V,
) {
    if target != original {
        edits.entry(player).or_default().insert(key, target);
    } else if let Some(fields) = edits.get_mut(&player) {
        fields.remove(&key);
        if fields.is_empty() {
            edits.remove(&player);
        }
    }
}

impl Session {
    pub fn managed_clubs(&self) -> impl Iterator<Item = &Club> {
        self.clubs.iter().filter(|club| {
            u64::try_from(club.manager).is_ok_and(|id| self.human_staff_range.contains(&id))
                && self.person(club.manager).is_some_and(|person| {
                    person.club == Some(club.id) && matches!(person.job, 5 | 12)
                })
        })
    }

    fn quick_values(&self, player: &Player, field: QuickSquadField) -> Option<(Value, Value)> {
        use QuickSquadField::*;
        if matches!(field, Fitness | Morale | MatchFitness | Injury) {
            let original = self.squad_state(player);
            return Some((
                field.squad_value(original)?,
                field.squad_value(self.pending_squad_state(player).unwrap_or(original))?,
            ));
        }
        let (saved, current) = match field {
            Ca => (
                player.abilities.ca.into(),
                self.pending(player).unwrap_or(player.abilities).ca.into(),
            ),
            Pa => (
                player.abilities.pa.into(),
                self.pending(player).unwrap_or(player.abilities).pa.into(),
            ),
            Attribute(index) => {
                let saved = FIELDS[index].raw(&player.attributes);
                (
                    saved,
                    self.attribute_edits
                        .get(&player.id)
                        .and_then(|fields| fields.get(&index))
                        .copied()
                        .unwrap_or(saved),
                )
            }
            Suspension(id) => {
                let saved = player
                    .suspensions
                    .iter()
                    .find(|record| record.id == id)?
                    .total;
                let current = self
                    .suspension_edits
                    .get(&player.id)
                    .and_then(|fields| fields.get(&id))
                    .copied()
                    .unwrap_or(saved);
                (saved.into(), current.into())
            }
            _ => return None,
        };
        Some((Value::Number(saved), Value::Number(current)))
    }

    fn quick_player_rows(
        &self,
        player: &Player,
        action: QuickSquadAction,
        preview: &mut QuickSquadPreview,
    ) {
        use QuickSquadAction as Action;
        use QuickSquadField as Field;

        let start = preview.rows.len();
        let mut unavailable = false;
        let mut occupied = matches!(action, Action::ClearSuspensions)
            && self.new_suspensions.contains_key(&player.id);
        let existing: Vec<_> = self
            .quick_squad_batches(player.id)
            .map(|(_, _, field, _)| field)
            .collect();
        let ca = self.pending(player).unwrap_or(player.abilities).ca;
        let keeper = self
            .attribute_edits
            .get(&player.id)
            .and_then(|fields| fields.get(&GOALKEEPER))
            .copied()
            .unwrap_or_else(|| FIELDS[GOALKEEPER].raw(&player.attributes));
        let mut add = |field, minimum: Option<i32>| {
            let Some((original, current)) = self.quick_values(player, field) else {
                unavailable = true;
                return;
            };
            let (before, after, target) = match (field, current, minimum) {
                (Field::Injury, Value::Injury(Some(injury)), _) => {
                    (i32::from(injury.kind), 0, Value::Injury(None))
                }
                (Field::Injury, _, _) => return,
                (Field::Attribute(index), Value::Number(raw), _) => {
                    let definition = FIELDS[index];
                    let before = definition.display(raw, ca, keeper);
                    let Some(after) = definition.copy_value(20, raw, ca, keeper) else {
                        unavailable = true;
                        return;
                    };
                    if after <= before {
                        return;
                    }
                    let Ok(target) = definition.encode(after, raw, ca, keeper) else {
                        unavailable = true;
                        return;
                    };
                    (before, after, Value::Number(target))
                }
                (Field::Suspension(_), Value::Number(value), _) if value != 0 => {
                    (value, 0, Value::Number(0))
                }
                (_, Value::Number(value), Some(target)) if value < target => {
                    (value, target, Value::Number(target))
                }
                _ => return,
            };
            if !player.editable {
                unavailable = true;
                return;
            }
            if target == original || existing.contains(&field) {
                occupied = true;
                return;
            }
            let suspension = if let Field::Suspension(id) = field {
                let record = player
                    .suspensions
                    .iter()
                    .find(|record| record.id == id)
                    .unwrap();
                if record.validate(0).is_err() {
                    unavailable = true;
                    return;
                }
                Some(record.view(u16::try_from(before).unwrap()))
            } else {
                None
            };
            preview.rows.push(QuickSquadRow {
                player_id: player.id,
                field,
                before,
                after,
                original,
                current,
                target,
                by_matches: suspension.as_ref().is_some_and(|record| record.by_matches),
                starts_on: suspension.map(|record| record.starts_on),
            });
        };
        match action {
            Action::Fitness(minimum) => add(Field::Fitness, Some(minimum.into())),
            Action::Morale(minimum) => add(Field::Morale, Some(minimum.into())),
            Action::Recover { match_fitness } => {
                add(Field::Fitness, Some(10_000));
                add(Field::Morale, Some(20));
                if match_fitness {
                    add(Field::MatchFitness, Some(10_000));
                }
            }
            Action::Heal => add(Field::Injury, None),
            Action::ClearSuspensions => {
                for record in &player.suspensions {
                    add(Field::Suspension(record.id), None);
                }
            }
            Action::Abilities { ca, pa } => {
                for (field, minimum) in [(Field::Ca, ca), (Field::Pa, pa)] {
                    if let Some(minimum) = minimum {
                        add(field, Some(minimum.into()));
                    }
                }
            }
            Action::Attributes {
                technical,
                mental,
                physical,
                goalkeeping,
            } => {
                for (index, definition) in FIELDS.iter().enumerate() {
                    if matches!(definition.group, "Técnicos" if technical)
                        || matches!(definition.group, "Mentais" if mental)
                        || matches!(definition.group, "Físicos" if physical)
                        || matches!(definition.group, "Goleiro" if goalkeeping)
                    {
                        add(Field::Attribute(index), None);
                    }
                }
            }
            Action::Cash(_) => unreachable!(),
        }
        preview.skipped += usize::from(unavailable);
        preview.already_staged += usize::from(occupied);
        preview.unchanged += usize::from(start == preview.rows.len() && !unavailable && !occupied);
    }

    fn quick_squad_plan(&mut self, id: u32, request: Request) -> Result<QuickSquadPreview> {
        use QuickSquadAction::*;
        if self.club(request.club).is_none()
            || request
                .squad
                .is_some_and(|team| !matches!(team, CLUB_FIRST_TEAM | CLUB_RESERVES))
        {
            return Err(invalid("Selecione uma equipe do clube."));
        }
        let valid = match request.action {
            Fitness(minimum) => (0..=10_000).contains(&minimum),
            Morale(minimum) => (1..=20).contains(&minimum),
            Abilities { ca, pa } => {
                (ca.is_some() || pa.is_some())
                    && ca
                        .into_iter()
                        .chain(pa)
                        .all(|value| (1..=200).contains(&value))
            }
            Attributes {
                technical,
                mental,
                physical,
                goalkeeping,
            } => technical || mental || physical || goalkeeping,
            _ => true,
        };
        if !valid {
            return Err(invalid("Informe um mínimo válido para a edição rápida."));
        }
        let mut preview = QuickSquadPreview {
            id,
            rows: Vec::new(),
            balance: None,
            skipped: 0,
            unchanged: 0,
            already_staged: 0,
        };
        if let Cash(credit) = request.action {
            preview.balance = Some(self.plan_quick_balance(request.club, credit)?);
            return Ok(preview);
        }
        let players =
            self.players_in_squad("", Some(request.club), request.squad, 0, CLUB_ROSTER_SIZE);
        if players.total > CLUB_ROSTER_SIZE {
            return Err(invalid("O elenco excede o limite da edição rápida."));
        }
        for player in players.items {
            self.quick_player_rows(player, request.action, &mut preview);
        }
        Ok(preview)
    }

    pub fn preview_quick_squad(
        &mut self,
        club: i32,
        squad: Option<u8>,
        field: QuickSquadField,
        minimum: i16,
    ) -> Result<QuickSquadPreview> {
        let action = match field {
            QuickSquadField::Fitness => QuickSquadAction::Fitness(minimum),
            QuickSquadField::Morale => QuickSquadAction::Morale(minimum),
            _ => return Err(invalid("Informe um mínimo válido para a edição rápida.")),
        };
        self.preview_quick_action(club, squad, action)
    }

    pub fn preview_quick_action(
        &mut self,
        club: i32,
        squad: Option<u8>,
        action: QuickSquadAction,
    ) -> Result<QuickSquadPreview> {
        self.quick_squad.preview = None;
        let id = self
            .quick_squad
            .next_id
            .checked_add(1)
            .ok_or_else(stale_preview)?;
        let request = Request {
            club,
            squad,
            action,
        };
        let preview = self.quick_squad_plan(id, request)?;
        self.quick_squad.next_id = id;
        self.quick_squad.preview = Some((request, preview.clone()));
        Ok(preview)
    }

    pub fn stage_quick_squad(&mut self, id: u32) -> Result<()> {
        self.stage_quick_selection(id, None)
    }

    pub fn stage_quick_selection(&mut self, id: u32, players: Option<&[i32]>) -> Result<()> {
        let (request, preview) = self
            .quick_squad
            .preview
            .as_ref()
            .ok_or_else(stale_preview)?;
        if preview.id != id || (preview.rows.is_empty() && preview.balance.is_none()) {
            return Err(stale_preview());
        }
        let (request, mut preview) = (*request, preview.clone());
        if self.quick_squad_plan(id, request)? != preview {
            self.quick_squad.preview = None;
            return Err(stale_preview());
        }
        if let Some(players) = players {
            if players.is_empty()
                || players.len() > CLUB_ROSTER_SIZE
                || players
                    .iter()
                    .any(|id| !preview.rows.iter().any(|row| row.player_id == *id))
            {
                return Err(invalid(
                    "Selecione jogadores da prévia para preparar a edição rápida.",
                ));
            }
            preview.rows.retain(|row| players.contains(&row.player_id));
        }
        if let Some((before, after)) = preview.balance {
            let initial = self
                .quick_squad
                .balance_before
                .get(&request.club)
                .copied()
                .unwrap_or(before);
            self.stage_club(
                request.club,
                &BTreeMap::from([("balance".into(), after.to_string())]),
            )?;
            self.quick_squad
                .balance_before
                .insert(request.club, initial);
        } else {
            self.apply_quick_rows(&preview.rows, false)?;
            self.quick_squad.batches.insert(id, (request, preview.rows));
        }
        self.quick_squad.preview = None;
        Ok(())
    }

    pub fn quick_squad_batches(
        &self,
        player: i32,
    ) -> impl Iterator<Item = (u32, QuickSquadAction, QuickSquadField, &Club)> {
        self.quick_squad
            .batches
            .iter()
            .flat_map(move |(&id, (request, rows))| {
                rows.iter()
                    .filter(move |row| row.player_id == player)
                    .filter_map(move |row| {
                        self.club(request.club)
                            .map(|club| (id, request.action, row.field, club))
                    })
            })
    }

    pub fn undo_quick_squad(&mut self, id: u32) -> Result<()> {
        let (_, rows) = self
            .quick_squad
            .batches
            .get(&id)
            .ok_or_else(undo::unknown)?;
        self.apply_quick_rows(&rows.clone(), true)?;
        self.quick_squad.batches.remove(&id);
        Ok(())
    }

    pub(super) fn undo_quick_squad_player(&mut self, player: i32, key: &str) -> Result<bool> {
        let row = self.quick_squad.batches.values().find_map(|(_, rows)| {
            rows.iter()
                .find(|row| row.player_id == player && row.field.review_key() == key)
                .cloned()
        });
        if let Some(row) = row {
            let field = row.field;
            self.apply_quick_rows(&[row], true)?;
            self.quick_squad
                .detach(player, |candidate| candidate == field);
            return Ok(true);
        }
        Ok(false)
    }

    fn apply_quick_rows(&mut self, rows: &[QuickSquadRow], undo: bool) -> Result<()> {
        // Check every row before changing any staged map.
        for row in rows {
            let player = self.player(row.player_id)?;
            let current = if undo { row.target } else { row.current };
            if !player.editable
                || self.quick_values(player, row.field) != Some((row.original, current))
            {
                return Err(stale_preview());
            }
        }
        for row in rows {
            self.write_quick_row(row, if undo { row.current } else { row.target });
        }
        Ok(())
    }

    fn write_quick_row(&mut self, row: &QuickSquadRow, target: Value) {
        use QuickSquadField::*;
        let id = row.player_id;
        let player = &self.players[self.player_lookup[&id]];
        match (row.field, row.original, target) {
            (Ca | Pa, _, Value::Number(target)) => {
                let original = player.abilities;
                let mut state = self.pending(player).unwrap_or(original);
                if row.field == Ca {
                    state.ca = target as i16;
                } else {
                    state.pa = target as i16;
                }
                if state == original {
                    self.edits.remove(&id);
                } else {
                    self.edits.insert(id, state);
                }
            }
            (Attribute(index), Value::Number(original), Value::Number(target)) => {
                update_field(&mut self.attribute_edits, id, index, original, target);
            }
            (Suspension(record), Value::Number(original), Value::Number(target)) => {
                update_field(
                    &mut self.suspension_edits,
                    id,
                    record,
                    original as u16,
                    target as u16,
                );
            }
            _ => {
                let original = self.squad_state(player);
                let mut state = self.pending_squad_state(player).unwrap_or(original);
                match (row.field, target) {
                    (Fitness, Value::Number(value)) => state.fitness = Some(value as i16),
                    (Morale, Value::Number(value)) => state.morale = value as u8,
                    (MatchFitness, Value::Number(value)) => {
                        state.match_fitness = Some(value as i16)
                    }
                    (Injury, Value::Injury(value)) => state.injury = value,
                    _ => unreachable!(),
                }
                self.set_squad_edit(id, original, state);
            }
        }
    }
}
