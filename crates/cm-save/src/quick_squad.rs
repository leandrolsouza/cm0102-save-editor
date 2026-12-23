use super::*;
use crate::InjuryRecovery;

#[path = "player_transformation.rs"]
mod player_transformation;
pub use player_transformation::{LegendOptions, PlayerTransformation, TransformationSummary};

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
    ContractEnd,
    DislikedClub(usize),
}

impl QuickSquadField {
    pub fn attribute_key(self) -> Option<&'static str> {
        match self {
            Self::Attribute(index) => Some(FIELDS[index].key),
            _ => None,
        }
    }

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
            Self::ContractEnd => "contract:end".into(),
            Self::DislikedClub(slot) => format!("preference:1:{slot}"),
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
pub enum QuickAttributePreset {
    FullBack,
    Striker,
    CentreBack,
    DefensiveMidfielder,
    AttackingMidfielder,
    CentralMidfielder,
    Winger,
    WingBack,
    SecondStriker,
    Sweeper,
    WideMidfielder,
    Goalkeeper,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickPresetFit {
    pub position: (&'static str, i32),
    pub sides: Vec<(&'static str, i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickSuggestionSide {
    Both,
    Right,
    Left,
}

impl QuickAttributePreset {
    fn fields(self) -> &'static [&'static str] {
        match self {
            Self::AttackingMidfielder => &["technique", "work_rate", "positioning", "dribbling"],
            Self::CentralMidfielder => &["movement", "technique", "dribbling", "positioning"],
            Self::Winger => &["dribbling", "technique", "positioning", "passing"],
            Self::WideMidfielder => &["movement", "technique", "dribbling", "teamwork"],
            Self::WingBack => &["positioning", "technique", "dribbling", "teamwork"],
            Self::SecondStriker => &[
                "movement",
                "technique",
                "jumping",
                "dribbling",
                "positioning",
                "passing",
            ],
            Self::Goalkeeper => &[
                "handling",
                "aggression",
                "agility",
                "jumping",
                "positioning",
            ],
            Self::CentreBack => &["positioning", "marking"],
            Self::Sweeper => &["positioning", "marking", "jumping"],
            Self::DefensiveMidfielder => &[
                "positioning",
                "agility",
                "determination",
                "movement",
                "dribbling",
                "passing",
            ],
            Self::FullBack => &[
                "dribbling",
                "positioning",
                "technique",
                "teamwork",
                "stamina",
                "passing",
            ],
            Self::Striker => &[
                "jumping",
                "movement",
                "determination",
                "heading",
                "passing",
                "technique",
                "work_rate",
            ],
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
    AttributePreset(QuickAttributePreset),
    TransformPlayer {
        preset: PlayerTransformation,
        reputation: bool,
    },
    RenewContracts {
        years: u8,
    },
    DestroyRival {
        balance: i32,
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
            Self::Attributes { .. } | Self::AttributePreset(_) => "attributes",
            Self::TransformPlayer { preset, .. } => preset.key(),
            Self::RenewContracts { .. } => "renew_contracts",
            Self::DestroyRival { .. } => "destroy_rival",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Value {
    Number(i32),
    Injury(Option<InjuryRecovery>),
    ContractEnd([u8; 8]),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickContractRenewal {
    pub before: String,
    pub after: String,
    pub wage: i32,
    pub suggested: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickSquadRow {
    pub player_id: i32,
    pub field: QuickSquadField,
    pub before: i32,
    pub after: i32,
    pub by_matches: bool,
    pub starts_on: Option<String>,
    pub renewal: Option<QuickContractRenewal>,
    pub suggested: bool,
    pub rival_dislikes: Option<[i32; 3]>,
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
    pub injury_slots: usize,
    pub transformation: Option<TransformationSummary>,
}

impl QuickSquadPreview {
    fn empty(id: u32) -> Self {
        Self {
            id,
            rows: Vec::new(),
            balance: None,
            skipped: 0,
            unchanged: 0,
            already_staged: 0,
            injury_slots: 0,
            transformation: None,
        }
    }
}

#[derive(Clone, Copy)]
struct Request {
    club: i32,
    squad: Option<u8>,
    player: Option<i32>,
    action: QuickSquadAction,
}

#[derive(Default)]
pub(super) struct QuickSquad {
    next_id: u32,
    preview: Option<(Request, QuickSquadPreview)>,
    batches: BTreeMap<u32, (Request, Vec<QuickSquadRow>)>,
    pub(super) balance_before: BTreeMap<i32, i32>,
    pub(super) rival_balances: BTreeMap<i32, (u32, i32)>,
}

impl QuickSquad {
    pub(super) fn clear(&mut self) {
        self.preview = None;
        self.batches.clear();
        self.balance_before.clear();
        self.rival_balances.clear();
    }

    pub(super) fn detach(&mut self, player: i32, changed: impl Fn(QuickSquadField) -> bool) {
        for (_, rows) in self.batches.values_mut() {
            rows.retain(|row| row.player_id != player || !changed(row.field));
        }
        self.batches.retain(|id, (request, rows)| {
            !rows.is_empty()
                || self
                    .rival_balances
                    .get(&request.club)
                    .is_some_and(|cash| cash.0 == *id)
        });
    }

    pub(super) fn detach_rival_balance(&mut self, club: i32) {
        if let Some((id, _)) = self.rival_balances.remove(&club)
            && self
                .batches
                .get(&id)
                .is_some_and(|(_, rows)| rows.is_empty())
        {
            self.batches.remove(&id);
        }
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

pub(super) fn stale_preview() -> Error {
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
    pub fn quick_attribute_preset_fit(
        &self,
        player: &Player,
        preset: QuickAttributePreset,
        suggestion_side: QuickSuggestionSide,
    ) -> Option<QuickPresetFit> {
        use QuickAttributePreset::*;

        let index = |key: &str| FIELDS.iter().position(|field| field.key == key).unwrap();
        let fit = |role: &'static str, sides: &[&'static str]| {
            let role_index = index(role);
            if !self.fits_position(player, (role_index, None)) {
                return None;
            }
            let qualified: Vec<_> = sides
                .iter()
                .filter_map(|&side| {
                    let side_index = index(side);
                    self.fits_position(player, (role_index, Some(side_index)))
                        .then(|| (side, self.position_rating(player, side_index)))
                })
                .collect();
            (sides.is_empty() || !qualified.is_empty()).then(|| QuickPresetFit {
                position: (role, self.position_rating(player, role_index)),
                sides: qualified,
            })
        };
        let wide = |role| {
            let fit = fit(role, &["right_side", "left_side"])?;
            let required = match suggestion_side {
                QuickSuggestionSide::Both => None,
                QuickSuggestionSide::Right => Some("right_side"),
                QuickSuggestionSide::Left => Some("left_side"),
            };
            required
                .is_none_or(|required| fit.sides.iter().any(|(side, _)| required == *side))
                .then_some(fit)
        };
        let central = |role| fit(role, &["central"]);
        match preset {
            Goalkeeper => fit("goalkeeper", &[]),
            FullBack => wide("defender"),
            WingBack => wide("wing_back").or_else(|| wide("defensive_midfielder")),
            CentreBack => central("defender"),
            Sweeper => fit("sweeper", &[]),
            DefensiveMidfielder => central("defensive_midfielder"),
            CentralMidfielder => central("midfielder"),
            WideMidfielder => wide("midfielder"),
            AttackingMidfielder => central("attacking_midfielder"),
            Winger => wide("attacking_midfielder"),
            SecondStriker => central("attacking_midfielder").or_else(|| central("attacker")),
            Striker => central("attacker"),
        }
    }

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
        if field == ContractEnd {
            let record = player.contracts.primary?.terms?;
            let current = self.contract_edits.get(&player.id).unwrap_or(&record.raw);
            return Some((
                Value::ContractEnd(record.raw[33..41].try_into().unwrap()),
                Value::ContractEnd(current[33..41].try_into().unwrap()),
            ));
        }
        if matches!(field, Fitness | Morale | MatchFitness | Injury) {
            let original = self.squad_state(player);
            return Some((
                field.squad_value(original)?,
                field.squad_value(self.pending_squad_state(player).unwrap_or(original))?,
            ));
        }
        let (saved, current) = match field {
            DislikedClub(slot) => {
                let record = self.preferences.get(&player.preference_id)?;
                if record.owners != 1 {
                    return None;
                }
                let current = self
                    .preference_edits
                    .get(&player.id)
                    .unwrap_or(&record.lists);
                (record.lists[1][slot], current[1][slot])
            }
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

        if let Action::RenewContracts { years } = action {
            if let Some(row) = self.quick_contract_renewal(player, years) {
                preview.rows.push(row);
            } else {
                preview.skipped += 1;
            }
            return;
        }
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
                renewal: None,
                suggested: false,
                rival_dislikes: None,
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
            Action::Cash(_)
            | Action::RenewContracts { .. }
            | Action::DestroyRival { .. }
            | Action::TransformPlayer { .. } => {
                unreachable!()
            }
            Action::AttributePreset(preset) => {
                for (index, definition) in FIELDS.iter().enumerate() {
                    if preset.fields().contains(&definition.key) {
                        add(Field::Attribute(index), None);
                    }
                }
            }
        }
        preview.skipped += usize::from(unavailable);
        preview.already_staged += usize::from(occupied);
        preview.unchanged += usize::from(start == preview.rows.len() && !unavailable && !occupied);
    }

    fn quick_contract_renewal(&self, player: &Player, years: u8) -> Option<QuickSquadRow> {
        let today = self.current_date?;
        if !self.can_change_contract_duration(player)
            || self.release_edits.contains_key(&player.id)
            || self.transfer_edits.contains_key(&player.id)
            || self.new_loan_edits.contains_key(&player.id)
            || self
                .quick_squad_batches(player.id)
                .any(|(_, _, field, _)| field == QuickSquadField::ContractEnd)
        {
            return None;
        }
        let primary = player.contracts.primary?;
        let mut record = primary.terms?;
        if !primary.unflagged_fixed_term()
            || self.prepared_player_club(player) != Some(primary.club)
        {
            return None;
        }
        let (original, current) = self.quick_values(player, QuickSquadField::ContractEnd)?;
        if let Some(&pending) = self.contract_edits.get(&player.id) {
            record.raw = pending;
        }
        let mut terms = ContractRecord::terms(record.raw);
        let end = Date::decode(record.raw[33..41].try_into().unwrap())?;
        if terms.rolling || terms.trial || end < today {
            return None;
        }
        let target_end = end.add_years(years)?;
        let wage = terms.wage;
        let after = target_end.iso();
        terms.ends_on = Some(after.clone());
        let target = record.prepare(terms, Some(today)).ok()?;
        self.validate_pre_contract_expiry(
            player,
            target,
            self.scheduled_transfer_edits.get(&player.id),
        )
        .ok()?;
        Some(QuickSquadRow {
            player_id: player.id,
            field: QuickSquadField::ContractEnd,
            before: 0,
            after: 0,
            by_matches: false,
            starts_on: None,
            renewal: Some(QuickContractRenewal {
                before: end.iso(),
                after,
                wage,
                suggested: today.add_years(1).is_none_or(|limit| end <= limit),
            }),
            suggested: false,
            rival_dislikes: None,
            original,
            current,
            target: Value::ContractEnd(target[33..41].try_into().unwrap()),
        })
    }

    fn plan_destroy_rival(
        &mut self,
        club: i32,
        balance: i32,
        preview: &mut QuickSquadPreview,
    ) -> Result<()> {
        use QuickSquadField::{Fitness, Injury, Morale};
        if self.managed_clubs().any(|managed| managed.id == club) {
            return Err(invalid("Escolha um clube adversário para a edição rápida."));
        }
        preview.balance = self.plan_rival_balance(club, balance);
        let pending_injuries = self
            .squad_edits
            .iter()
            .filter(|&(&id, state)| {
                state.injury.is_some()
                    && self.player(id).is_ok_and(|player| {
                        player.fitness.is_some_and(|record| record.injury.is_none())
                    })
            })
            .count();
        preview.injury_slots = self.vacant_injuries.len().saturating_sub(pending_injuries);
        let injury = self.current_date.and_then(|today| {
            let end = today.add_months(6)?;
            let full_days = i16::try_from(end.days_since(today)).ok()?;
            Some(InjuryRecovery {
                kind: 27,
                full_days,
                light_days: full_days,
            })
        });
        let roster =
            self.players_in_squad("", Some(club), Some(CLUB_FIRST_TEAM), 0, CLUB_ROSTER_SIZE);
        if roster.total > CLUB_ROSTER_SIZE {
            return Err(invalid("O elenco excede o limite da edição rápida."));
        }
        let mut candidates = Vec::new();
        for player in roster.items {
            if !player.editable {
                preview.skipped += 1;
                continue;
            }
            let mut occupied = false;
            for field in [Fitness, Morale, Injury] {
                let Some((original, current)) = self.quick_values(player, field) else {
                    continue;
                };
                let (before, after, target) = match (field, current, injury) {
                    (Fitness, Value::Number(value), _) if value > 1_000 => {
                        (value, 1_000, Value::Number(1_000))
                    }
                    (Morale, Value::Number(value), _) if value > 1 => (value, 1, Value::Number(1)),
                    (Injury, Value::Injury(None), Some(injury))
                        if original == Value::Injury(None)
                            && preview.injury_slots > 0
                            && self.can_add_injury(player) =>
                    {
                        (0, i32::from(injury.full_days), Value::Injury(Some(injury)))
                    }
                    _ => continue,
                };
                if target == original
                    || self
                        .quick_squad_batches(player.id)
                        .any(|(_, _, existing, _)| existing == field)
                {
                    occupied = true;
                    continue;
                }
                let rival_dislikes = if field == Injury {
                    let Some(record) = self
                        .preferences
                        .get(&player.preference_id)
                        .filter(|record| record.owners == 1)
                    else {
                        preview.skipped += 1;
                        continue;
                    };
                    let dislikes = self
                        .preference_edits
                        .get(&player.id)
                        .unwrap_or(&record.lists)[1];
                    if !dislikes.contains(&club)
                        && self.quick_squad_batches(player.id).any(|(_, _, field, _)| {
                            matches!(field, QuickSquadField::DislikedClub(_))
                        })
                    {
                        occupied = true;
                        continue;
                    }
                    let abilities = self.pending(player).unwrap_or(player.abilities);
                    let keeper = self
                        .quick_attribute_preset_fit(
                            player,
                            QuickAttributePreset::Goalkeeper,
                            QuickSuggestionSide::Both,
                        )
                        .is_some();
                    candidates.push((
                        std::cmp::Reverse((abilities.ca, abilities.pa)),
                        player.id,
                        preview.rows.len(),
                        keeper,
                    ));
                    Some(dislikes)
                } else {
                    None
                };
                preview.rows.push(QuickSquadRow {
                    player_id: player.id,
                    field,
                    before,
                    after,
                    by_matches: false,
                    starts_on: None,
                    renewal: None,
                    suggested: field != Injury,
                    rival_dislikes,
                    original,
                    current,
                    target,
                });
            }
            preview.already_staged += usize::from(occupied);
        }
        candidates.sort_unstable();
        preview.injury_slots = preview.injury_slots.min(candidates.len()).min(11);
        let count = preview.injury_slots;
        let keeper = candidates.iter().position(|candidate| candidate.3);
        for (index, &(_, _, row, _)) in candidates.iter().enumerate() {
            preview.rows[row].suggested = index < count || Some(index) == keeper;
        }
        if count > 0 && keeper.is_some_and(|index| index >= count) {
            preview.rows[candidates[count - 1].2].suggested = false;
        }
        Ok(())
    }

    fn quick_squad_plan(&mut self, id: u32, request: Request) -> Result<QuickSquadPreview> {
        use QuickSquadAction::*;
        let mut preview = QuickSquadPreview::empty(id);
        if let TransformPlayer { preset, reputation } = request.action {
            let player = self.player(request.player.ok_or_else(stale_preview)?)?;
            self.plan_player_transformation(player, preset, reputation, &mut preview)?;
            return Ok(preview);
        }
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
            RenewContracts { years } => (1..=89).contains(&years),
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
        if let Cash(credit) = request.action {
            preview.balance = Some(self.plan_quick_balance(request.club, credit)?);
            return Ok(preview);
        }
        if let DestroyRival { balance } = request.action {
            self.plan_destroy_rival(request.club, balance, &mut preview)?;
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
        self.preview_quick_request(Request {
            club,
            squad,
            player: None,
            action,
        })
    }

    fn preview_quick_request(&mut self, request: Request) -> Result<QuickSquadPreview> {
        self.quick_squad.preview = None;
        let id = self
            .quick_squad
            .next_id
            .checked_add(1)
            .ok_or_else(stale_preview)?;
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
        if matches!(request.action, QuickSquadAction::DestroyRival { .. })
            || (matches!(request.action, QuickSquadAction::TransformPlayer { .. })
                && players.is_some())
            || (matches!(request.action, QuickSquadAction::RenewContracts { .. })
                && players.is_none())
        {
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

    pub fn stage_destroy_rival(
        &mut self,
        id: u32,
        selected: &[usize],
        cash: bool,
        slots: &BTreeMap<usize, usize>,
    ) -> Result<()> {
        let (request, preview) = self.quick_squad.preview.clone().ok_or_else(stale_preview)?;
        if !matches!(request.action, QuickSquadAction::DestroyRival { .. })
            || preview.id != id
            || self.quick_squad_plan(id, request)? != preview
            || (selected.is_empty() && !cash)
            || (cash && preview.balance.is_none())
            || selected.len() > preview.rows.len()
        {
            return Err(stale_preview());
        }
        let indices: std::collections::BTreeSet<_> = selected.iter().copied().collect();
        if indices.len() != selected.len()
            || indices
                .last()
                .is_some_and(|&index| index >= preview.rows.len())
        {
            return Err(stale_preview());
        }
        if slots
            .keys()
            .any(|index| !indices.contains(index) || preview.rows[*index].rival_dislikes.is_none())
        {
            return Err(stale_preview());
        }
        let mut rows = Vec::new();
        for index in indices {
            let row = &preview.rows[index];
            rows.push(row.clone());
            let Some(dislikes) = row.rival_dislikes else {
                continue;
            };
            if dislikes.contains(&request.club) {
                if slots.contains_key(&index) {
                    return Err(stale_preview());
                }
                continue;
            }
            let slot = dislikes
                .iter()
                .position(|&id| id == EMPTY)
                .or_else(|| {
                    slots
                        .get(&index)
                        .copied()
                        .filter(|&slot| slot < dislikes.len())
                })
                .ok_or_else(|| invalid("Escolha uma vaga de clubes de que o jogador não gosta."))?;
            if slots.get(&index).is_some_and(|&chosen| chosen != slot) {
                return Err(stale_preview());
            }
            let field = QuickSquadField::DislikedClub(slot);
            let player = self.player(row.player_id)?;
            let (original, current) = self.quick_values(player, field).ok_or_else(stale_preview)?;
            let target = Value::Number(request.club);
            self.validate_quick_dislike(player, slot, request.club)?;
            rows.push(QuickSquadRow {
                player_id: row.player_id,
                field,
                before: dislikes[slot],
                after: request.club,
                by_matches: false,
                starts_on: None,
                renewal: None,
                suggested: false,
                rival_dislikes: None,
                original,
                current,
                target,
            });
        }
        if rows
            .iter()
            .filter(|row| row.field == QuickSquadField::Injury)
            .count()
            > preview.injury_slots
        {
            return Err(invalid(
                "Selecione até 11 alvos elegíveis para lesão e preferência.",
            ));
        }
        self.validate_quick_rows(&rows, false)?;
        if cash && let Some((before, after)) = preview.balance {
            self.stage_club(
                request.club,
                &BTreeMap::from([("balance".into(), after.to_string())]),
            )?;
            self.quick_squad
                .rival_balances
                .insert(request.club, (id, before));
        }
        for row in &rows {
            self.write_quick_row(row, row.target);
        }
        self.quick_squad.batches.insert(id, (request, rows));
        self.quick_squad.preview = None;
        Ok(())
    }

    pub fn quick_squad_batches(
        &self,
        player: i32,
    ) -> impl Iterator<Item = (u32, QuickSquadAction, QuickSquadField, Option<&Club>)> {
        self.quick_squad
            .batches
            .iter()
            .flat_map(move |(&id, (request, rows))| {
                rows.iter()
                    .filter(move |row| row.player_id == player)
                    .map(move |row| (id, request.action, row.field, self.club(request.club)))
            })
    }

    pub fn undo_quick_squad(&mut self, id: u32) -> Result<()> {
        let (request, rows) = self
            .quick_squad
            .batches
            .get(&id)
            .cloned()
            .ok_or_else(undo::unknown)?;
        self.validate_quick_rows(&rows, true)?;
        if let Some(&(batch, before)) = self.quick_squad.rival_balances.get(&request.club)
            && batch == id
        {
            self.stage_club(
                request.club,
                &BTreeMap::from([("balance".into(), before.to_string())]),
            )?;
        }
        for row in &rows {
            self.write_quick_row(row, row.current);
        }
        self.quick_squad.batches.remove(&id);
        Ok(())
    }

    pub(super) fn undo_quick_squad_player(&mut self, player: i32, key: &str) -> Result<bool> {
        let row = self
            .quick_squad
            .batches
            .iter()
            .find_map(|(&id, (request, rows))| {
                rows.iter()
                    .find(|row| row.player_id == player && row.field.review_key() == key)
                    .map(|row| (id, request.action, row.clone()))
            });
        if let Some((id, action, row)) = row {
            if matches!(action, QuickSquadAction::TransformPlayer { .. }) {
                self.undo_quick_squad(id)?;
                return Ok(true);
            }
            let field = row.field;
            self.apply_quick_rows(&[row], true)?;
            self.quick_squad
                .detach(player, |candidate| candidate == field);
            return Ok(true);
        }
        Ok(false)
    }

    fn apply_quick_rows(&mut self, rows: &[QuickSquadRow], undo: bool) -> Result<()> {
        self.validate_quick_rows(rows, undo)?;
        for row in rows {
            self.write_quick_row(row, if undo { row.current } else { row.target });
        }
        Ok(())
    }

    fn validate_quick_rows(&self, rows: &[QuickSquadRow], undo: bool) -> Result<()> {
        // Check every row before changing any staged map.
        for row in rows {
            let player = self.player(row.player_id)?;
            let current = if undo { row.target } else { row.current };
            if !player.editable
                || self.quick_values(player, row.field) != Some((row.original, current))
            {
                return Err(stale_preview());
            }
            if undo && let Value::ContractEnd(end) = row.current {
                self.validate_quick_contract_undo(player, end)?;
            }
            if undo
                && let (QuickSquadField::DislikedClub(slot), Value::Number(previous)) =
                    (row.field, row.current)
            {
                self.validate_quick_dislike(player, slot, previous)?;
            }
        }
        Ok(())
    }

    fn validate_quick_dislike(&self, player: &Player, slot: usize, club: i32) -> Result<()> {
        let original = self.preferences[&player.preference_id].lists;
        let mut lists = self
            .preference_edits
            .get(&player.id)
            .copied()
            .unwrap_or(original);
        lists[1][slot] = club;
        self.prepare_preferences(
            player,
            lists.map(|row| row.map(|id| (id != EMPTY).then_some(id))),
        )?;
        Ok(())
    }

    fn validate_quick_contract_undo(&self, player: &Player, end: [u8; 8]) -> Result<()> {
        let expiry = Date::decode(end).ok_or_else(stale_preview)?;
        let mut terms = *self
            .contract_edits
            .get(&player.id)
            .ok_or_else(stale_preview)?;
        if Date::decode(terms[25..33].try_into().unwrap()).is_none_or(|start| start >= expiry)
            || self
                .new_loan_edits
                .get(&player.id)
                .is_some_and(|loan| loan.end > expiry)
            || self.transfer_edits.get(&player.id).is_some_and(|transfer| {
                transfer.kind == TransferKind::PreContract || transfer.date >= expiry
            })
            || self
                .pending_exchange_for(player, None)
                .is_some_and(|deal| deal.date >= expiry)
        {
            return Err(stale_preview());
        }
        terms[33..41].copy_from_slice(&end);
        self.validate_pre_contract_expiry(
            player,
            terms,
            self.scheduled_transfer_edits.get(&player.id),
        )
    }

    fn write_quick_row(&mut self, row: &QuickSquadRow, target: Value) {
        use QuickSquadField::*;
        let id = row.player_id;
        let player = &self.players[self.player_lookup[&id]];
        match (row.field, row.original, target) {
            (DislikedClub(slot), _, Value::Number(target)) => {
                let original = self.preferences[&player.preference_id].lists;
                let mut lists = self.preference_edits.get(&id).copied().unwrap_or(original);
                lists[1][slot] = target;
                if lists == original {
                    self.preference_edits.remove(&id);
                } else {
                    self.preference_edits.insert(id, lists);
                }
            }
            (ContractEnd, _, Value::ContractEnd(end)) => {
                let original = player.contracts.primary.unwrap().terms.unwrap().raw;
                let mut terms = self.contract_edits.get(&id).copied().unwrap_or(original);
                terms[33..41].copy_from_slice(&end);
                if terms == original {
                    self.contract_edits.remove(&id);
                } else {
                    self.contract_edits.insert(id, terms);
                }
            }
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
