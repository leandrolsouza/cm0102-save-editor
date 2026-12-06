use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickSquadField {
    Fitness,
    Morale,
}

impl QuickSquadField {
    pub fn key(self) -> &'static str {
        match self {
            Self::Fitness => "fitness",
            Self::Morale => "morale",
        }
    }

    fn value(self, state: SquadState) -> Option<i16> {
        match self {
            Self::Fitness => state.fitness,
            Self::Morale => Some(state.morale.into()),
        }
    }

    fn set(self, state: &mut SquadState, value: i16) {
        match self {
            Self::Fitness => state.fitness = Some(value),
            Self::Morale => state.morale = value as u8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickSquadRow {
    pub player_id: i32,
    pub before: i16,
    pub after: i16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickSquadPreview {
    pub id: u32,
    pub rows: Vec<QuickSquadRow>,
    pub skipped: usize,
    pub unchanged: usize,
    pub already_staged: usize,
}

#[derive(Clone, Copy)]
struct Request {
    club: i32,
    squad: Option<u8>,
    field: QuickSquadField,
    minimum: i16,
}

#[derive(Default)]
pub(super) struct QuickSquad {
    next_id: u32,
    preview: Option<(Request, QuickSquadPreview)>,
    batches: BTreeMap<u32, (Request, Vec<QuickSquadRow>)>,
}

impl QuickSquad {
    pub(super) fn clear(&mut self) {
        self.preview = None;
        self.batches.clear();
    }

    pub(super) fn detach_changed_fields(
        &mut self,
        player: i32,
        before: SquadState,
        after: SquadState,
    ) {
        for (request, rows) in self.batches.values_mut() {
            if request.field.value(before) != request.field.value(after) {
                rows.retain(|row| row.player_id != player);
            }
        }
        self.batches.retain(|_, (_, rows)| !rows.is_empty());
    }
}

fn stale_preview() -> Error {
    invalid("O elenco ou as alterações preparadas mudaram. Gere uma nova prévia.")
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

    fn quick_squad_plan(&self, id: u32, request: Request) -> Result<QuickSquadPreview> {
        if self.club(request.club).is_none()
            || request
                .squad
                .is_some_and(|team| !matches!(team, CLUB_FIRST_TEAM | CLUB_RESERVES))
        {
            return Err(invalid("Selecione uma equipe do clube."));
        }
        let valid = match request.field {
            QuickSquadField::Fitness => (0..=10_000).contains(&request.minimum),
            QuickSquadField::Morale => (1..=20).contains(&request.minimum),
        };
        if !valid {
            return Err(invalid("Informe um mínimo válido para a edição rápida."));
        }
        let players =
            self.players_in_squad("", Some(request.club), request.squad, 0, CLUB_ROSTER_SIZE);
        if players.total > CLUB_ROSTER_SIZE {
            return Err(invalid("O elenco excede o limite da edição rápida."));
        }
        let mut preview = QuickSquadPreview {
            id,
            rows: Vec::new(),
            skipped: 0,
            unchanged: 0,
            already_staged: 0,
        };
        for player in players.items {
            let state = self
                .pending_squad_state(player)
                .unwrap_or_else(|| self.squad_state(player));
            let Some(before) = request.field.value(state).filter(|_| player.editable) else {
                preview.skipped += 1;
                continue;
            };
            if before >= request.minimum {
                preview.unchanged += 1;
            } else if self
                .quick_squad_batches(player.id)
                .any(|(_, field, _)| field == request.field)
            {
                preview.already_staged += 1;
            } else {
                preview.rows.push(QuickSquadRow {
                    player_id: player.id,
                    before,
                    after: request.minimum,
                });
            }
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
        self.quick_squad.preview = None;
        let id = self
            .quick_squad
            .next_id
            .checked_add(1)
            .ok_or_else(stale_preview)?;
        let request = Request {
            club,
            squad,
            field,
            minimum,
        };
        let preview = self.quick_squad_plan(id, request)?;
        self.quick_squad.next_id = id;
        self.quick_squad.preview = Some((request, preview.clone()));
        Ok(preview)
    }

    pub fn stage_quick_squad(&mut self, id: u32) -> Result<()> {
        let (request, preview) = self
            .quick_squad
            .preview
            .as_ref()
            .ok_or_else(stale_preview)?;
        if preview.id != id || preview.rows.is_empty() {
            return Err(stale_preview());
        }
        let (request, preview) = (*request, preview.clone());
        if self.quick_squad_plan(id, request)? != preview {
            self.quick_squad.preview = None;
            return Err(stale_preview());
        }
        self.apply_quick_squad(request.field, &preview.rows, false)?;
        self.quick_squad.preview = None;
        self.quick_squad.batches.insert(id, (request, preview.rows));
        Ok(())
    }

    pub fn quick_squad_batches(
        &self,
        player: i32,
    ) -> impl Iterator<Item = (u32, QuickSquadField, &Club)> {
        self.quick_squad
            .batches
            .iter()
            .filter_map(move |(&id, (request, rows))| {
                rows.iter()
                    .any(|row| row.player_id == player)
                    .then(|| {
                        self.club(request.club)
                            .map(|club| (id, request.field, club))
                    })
                    .flatten()
            })
    }

    pub fn undo_quick_squad(&mut self, id: u32) -> Result<()> {
        let (request, rows) = self
            .quick_squad
            .batches
            .get(&id)
            .ok_or_else(undo::unknown)?;
        self.apply_quick_squad(request.field, &rows.clone(), true)
    }

    pub(super) fn undo_quick_squad_player(&mut self, player: i32, key: &str) -> Result<bool> {
        let row = self
            .quick_squad
            .batches
            .values()
            .find_map(|(request, rows)| {
                (request.field.key() == key)
                    .then(|| rows.iter().find(|row| row.player_id == player))
                    .flatten()
                    .map(|row| (request.field, *row))
            });
        if let Some((field, row)) = row {
            self.apply_quick_squad(field, &[row], true)?;
        }
        Ok(row.is_some())
    }

    fn apply_quick_squad(
        &mut self,
        field: QuickSquadField,
        rows: &[QuickSquadRow],
        undo: bool,
    ) -> Result<()> {
        let mut edits = Vec::with_capacity(rows.len());
        for row in rows {
            let player = self.player(row.player_id)?;
            let original = self.squad_state(player);
            let mut state = self.pending_squad_state(player).unwrap_or(original);
            let (current, next) = if undo {
                (row.after, row.before)
            } else {
                (row.before, row.after)
            };
            if !player.editable || field.value(state) != Some(current) {
                return Err(stale_preview());
            }
            field.set(&mut state, next);
            edits.push((player.id, original, state));
        }
        for (player, original, state) in edits {
            self.set_squad_edit(player, original, state);
        }
        Ok(())
    }
}
