use super::super::player_search::scout_rating_for;
use super::super::recruitment::YOUTH_MAX_AGE;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerTransformation {
    WorldClass,
    Wonderkid,
}

impl PlayerTransformation {
    pub fn key(self) -> &'static str {
        match self {
            Self::WorldClass => "world_class",
            Self::Wonderkid => "wonderkid",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformationSummary {
    pub role: &'static str,
    pub ca: (i16, i16),
    pub pa: (i16, i16),
    pub scout: (i32, i32),
    pub attributes: Vec<(&'static str, i32, i32)>,
}

const ROLES: [(&str, &[&str]); 8] = [
    (
        "goalkeeper",
        &[
            "handling",
            "reflexes",
            "agility",
            "positioning",
            "one_on_ones",
        ],
    ),
    (
        "sweeper",
        &[
            "marking",
            "tackling",
            "positioning",
            "anticipation",
            "passing",
        ],
    ),
    (
        "defender",
        &["marking", "tackling", "positioning", "heading", "strength"],
    ),
    (
        "defensiveMidfielder",
        &["tackling", "positioning", "passing", "decisions", "stamina"],
    ),
    (
        "midfielder",
        &["passing", "technique", "decisions", "teamwork", "stamina"],
    ),
    (
        "attackingMidfielder",
        &["passing", "technique", "dribbling", "vision", "movement"],
    ),
    (
        "forward",
        &["finishing", "movement", "pace", "dribbling", "technique"],
    ),
    (
        "striker",
        &["finishing", "movement", "pace", "heading", "technique"],
    ),
];

impl Session {
    pub fn preview_player_transformation(
        &mut self,
        player: i32,
        preset: PlayerTransformation,
        reputation: bool,
    ) -> Result<QuickSquadPreview> {
        let club = self
            .player_directory_club(self.player(player)?)
            .unwrap_or(EMPTY);
        self.preview_quick_request(Request {
            club,
            squad: None,
            player: Some(player),
            action: QuickSquadAction::TransformPlayer { preset, reputation },
        })
    }

    pub(super) fn plan_player_transformation(
        &self,
        player: &Player,
        preset: PlayerTransformation,
        reputation: bool,
        preview: &mut QuickSquadPreview,
    ) -> Result<()> {
        if !player.editable {
            return Err(invalid("Este jogador não pode ser transformado."));
        }
        let world_class = preset == PlayerTransformation::WorldClass;
        if !world_class
            && !self
                .player_age(player)
                .is_some_and(|age| age <= YOUTH_MAX_AGE)
        {
            return Err(invalid(
                "Wonderkid exige idade conhecida de até 21 anos na carreira.",
            ));
        }
        let abilities = self.pending(player).unwrap_or(player.abilities);
        let ca = if world_class {
            abilities.ca.max(175)
        } else {
            abilities.ca
        };
        let pa = abilities.pa.max(185).max(ca.min(200));
        let raw = self.effective_raw_attributes(player);
        let keeper = raw(GOALKEEPER);
        let positions = self.player_position(player);
        let (role, keys) = ROLES
            .into_iter()
            .enumerate()
            .filter(|(_, (role, _))| positions.roles.contains(role))
            .map(|(index, role)| (self.position_rating(player, index.min(6)), index, role))
            .filter(|(rating, _, _)| (10..=20).contains(rating))
            .max_by_key(|&(rating, index, _)| (rating, std::cmp::Reverse(index)))
            .map_or(
                ("balanced", &["technique", "decisions", "pace"][..]),
                |(_, _, role)| role,
            );
        let mut add = |field, before, after, target| -> Result<()> {
            let (original, current) = self.quick_values(player, field).ok_or_else(stale_preview)?;
            let target = Value::Number(target);
            if target == current {
                return Ok(());
            }
            if target == original
                || self
                    .quick_squad_batches(player.id)
                    .any(|(_, _, owned, _)| owned == field)
            {
                return Err(invalid(
                    "Desfaça a edição rápida anterior dos campos afetados antes de transformar este jogador.",
                ));
            }
            preview.rows.push(QuickSquadRow {
                player_id: player.id,
                field,
                before,
                after,
                original,
                current,
                target,
                by_matches: false,
                starts_on: None,
                renewal: None,
                suggested: false,
                rival_dislikes: None,
            });
            Ok(())
        };
        add(
            QuickSquadField::Ca,
            abilities.ca.into(),
            ca.into(),
            ca.into(),
        )?;
        add(
            QuickSquadField::Pa,
            abilities.pa.into(),
            pa.into(),
            pa.into(),
        )?;
        let mut targets: Vec<_> = (0..FIELDS.len()).map(&raw).collect();
        let mut attributes = Vec::new();
        for (index, field) in FIELDS.iter().copied().enumerate() {
            let before = field.display(raw(index), abilities.ca, keeper);
            let current = field.display(raw(index), ca, keeper);
            let minimum = if keys.contains(&field.key) {
                if world_class { 18 } else { 15 }
            } else if world_class && reputation && field.key == "world_reputation" {
                8000
            } else {
                current
            };
            if current < minimum
                && let Some(after) = field.copy_value(minimum, raw(index), ca, keeper)
                && after > current
            {
                targets[index] = field.encode(after, raw(index), ca, keeper)?;
                add(
                    QuickSquadField::Attribute(index),
                    before,
                    after,
                    targets[index],
                )?;
            }
            let after = field.display(targets[index], ca, keeper);
            if before != after {
                attributes.push((field.key, before, after));
            }
        }
        preview.transformation = Some(TransformationSummary {
            role,
            ca: (abilities.ca, ca),
            pa: (abilities.pa, pa),
            scout: (
                (scout_rating_for(abilities.ca, raw) * 100.0).round() as i32,
                (scout_rating_for(ca, |index| targets[index]) * 100.0).round() as i32,
            ),
            attributes,
        });
        Ok(())
    }
}
