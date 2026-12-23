use super::super::player_search::scout_rating_for;
use super::super::recruitment::YOUTH_MAX_AGE;
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LegendOptions {
    pub ca: bool,
    pub pa: bool,
    pub technical: bool,
    pub goalkeeping: bool,
    pub mental: bool,
    pub physical: bool,
    pub hidden: bool,
    pub positions: bool,
    pub feet: bool,
}

// Valores internos da carreira de referência, incluindo escalas relativas à CA.
// A origem e as diferenças entre carreiras estão em docs/save-format.md.
#[derive(Clone, Copy)]
enum Legend {
    Tsigalko,
    Madeira,
    Samba,
    Saviola,
    Aimar,
    Kerr,
    Bakircioglu,
    Kallstrom,
    West,
    Said,
    Chiotis,
    Frey,
}

impl Legend {
    fn goalkeeping(self) -> Option<[i32; 3]> {
        // Jogo de mãos, um contra um e reflexos na escala interna.
        match self {
            Self::Chiotis => Some([0, 25, 0]),
            Self::Frey => Some([0, -5, 0]),
            _ => None,
        }
    }

    fn role(self) -> &'static str {
        match self {
            Self::Saviola => "forward",
            Self::Aimar | Self::Bakircioglu | Self::Kallstrom => "attackingMidfielder",
            Self::West => "defender",
            Self::Said => "sweeper",
            Self::Chiotis | Self::Frey => "goalkeeper",
            Self::Kerr => "midfielder",
            Self::Tsigalko | Self::Madeira | Self::Samba => "striker",
        }
    }

    fn abilities(self) -> (i16, i16) {
        match self {
            Self::Tsigalko => (70, 142),
            Self::Madeira => (85, 149),
            Self::Samba => (40, 141),
            Self::Saviola | Self::Aimar => (173, 195),
            Self::Kerr => (123, 165),
            Self::Bakircioglu => (140, 158),
            Self::Kallstrom => (149, 171),
            Self::West => (150, 180),
            Self::Said => (125, 141),
            Self::Chiotis => (105, 175),
            Self::Frey => (153, 190),
        }
    }
}

impl LegendOptions {
    fn source(self, legend: Legend, key: &str, reputation: bool) -> Option<i32> {
        // Colunas na ordem de Legend: Maxim Tsigalko, Tó Madeira, Cherno Samba, Javier Saviola, Pablo Aimar, Mark Kerr,
        // Kennedy Bakircioglu, Kim Källström, Taribo West, Ibrahim Said, Dionisis Chiotis e Sébastien Frey.
        let (enabled, values) = match key {
            "goalkeeper" => (self.positions, [0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 20, 20]),
            "sweeper" => (self.positions, [0, 1, 1, 1, 1, 1, 1, 1, 13, 20, 0, 1]),
            "defender" => (self.positions, [0, 1, 1, 1, 1, 1, 1, 1, 20, 20, 0, 1]),
            "defensive_midfielder" => (self.positions, [0, 1, 1, 1, 1, 1, 1, 11, 8, 16, 0, 1]),
            "midfielder" => (self.positions, [0, 1, 1, 1, 10, 20, 20, 20, 1, 0, 0, 1]),
            "attacking_midfielder" => (self.positions, [0, 1, 1, 1, 20, 1, 20, 20, 1, 0, 0, 1]),
            "attacker" => (self.positions, [20, 20, 20, 20, 1, 1, 18, 17, 1, 10, 0, 1]),
            "wing_back" => (self.positions, [0, 1, 1, 1, 1, 0, 1, 6, 5, 0, 0, 1]),
            "right_side" => (self.positions, [0, 14, 1, 10, 9, 10, 20, 0, 13, 0, 0, 1]),
            "left_side" => (self.positions, [0, 1, 1, 10, 10, 1, 15, 0, 17, 0, 0, 1]),
            "central" => (
                self.positions,
                [20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 0, 1],
            ),
            "free_role" => (self.positions, [0, 14, 1, 15, 15, 0, 20, 0, 1, 0, 0, 1]),
            "left_foot" => (self.feet, [3, 17, 20, 15, 16, 20, 8, 20, 12, 20, 5, 4]),
            "right_foot" => (self.feet, [20, 20, 20, 20, 20, 20, 20, 2, 20, 20, 20, 20]),
            "corners" => (self.technical, [5, 9, 12, 15, 17, 14, 15, 13, 8, 8, 10, 1]),
            "crossing" => (
                self.technical,
                [-35, -88, -50, -30, -31, -27, -17, -21, -32, -68, -53, -26],
            ),
            "dribbling" => (
                self.technical,
                [-23, 29, 5, -6, -12, -32, 3, -21, -17, -33, -53, -26],
            ),
            "finishing" => (
                self.technical,
                [65, 34, 13, -6, -26, -60, -17, -31, -37, -63, -53, -26],
            ),
            "free_kicks" => (self.technical, [7, 19, 9, 11, 18, 13, 14, 15, 4, 7, 5, 6]),
            "heading" => (
                self.technical,
                [-23, -38, 8, -56, -61, -56, -39, -31, -7, -33, -8, -11],
            ),
            "long_shots" => (
                self.technical,
                [-28, -43, 5, -30, -31, -42, -17, -32, -32, -70, -53, -26],
            ),
            "marking" => (
                self.technical,
                [-38, -89, -50, -37, -56, -56, -29, -32, 8, -23, -53, -26],
            ),
            "passing" => (
                self.technical,
                [-23, -48, -10, -20, -17, -22, -7, -7, -37, -38, -8, -21],
            ),
            "penalties" => (
                self.technical,
                [-38, -38, 80, -25, -26, -32, 13, -11, -39, 33, -33, -26],
            ),
            "tackling" => (
                self.technical,
                [-38, -64, -51, -56, -49, -27, -34, -26, 3, 33, -33, -11],
            ),
            "technique" => (
                self.technical,
                [17, 19, 11, 18, 20, 18, 18, 10, 7, 18, 2, 6],
            ),
            "throw_ins" => (
                self.technical,
                [-8, -11, 14, -76, -66, 3, -23, -22, 25, -9, -29, -33],
            ),
            "aggression" => (self.mental, [17, 10, 13, 4, 6, 13, 8, 15, 20, 16, 5, 16]),
            "anticipation" => (
                self.mental,
                [-23, -64, -40, -20, -46, -32, -24, -11, -37, -28, 31, -20],
            ),
            "bravery" => (self.mental, [5, 10, 14, 5, 6, 16, 7, 16, 20, 18, 20, 15]),
            "decisions" => (
                self.mental,
                [-35, -48, -40, -6, -12, -42, -13, -7, -32, -23, 11, -29],
            ),
            "flair" => (self.mental, [18, 12, 18, 20, 19, 13, 16, 8, 11, 17, 5, 1]),
            "leadership" => (self.mental, [4, 20, 7, 10, 14, 11, 3, 8, 14, 14, 8, 14]),
            "movement" => (
                self.mental,
                [52, -43, 0, -1, -17, 38, -3, -31, -27, -38, -53, -26],
            ),
            "positioning" => (
                self.mental,
                [-33, -43, -79, -74, -28, -60, -31, -44, -12, -23, 11, -5],
            ),
            "teamwork" => (self.mental, [7, 9, 17, 17, 19, 20, 12, 13, 15, 16, 12, 3]),
            "vision" => (
                self.mental,
                [37, -38, -51, -25, -17, -37, -19, -2, -39, -61, -53, -26],
            ),
            "work_rate" => (self.mental, [13, 11, 12, 17, 20, 19, 13, 17, 18, 16, 20, 1]),
            "acceleration" => (
                self.physical,
                [17, 15, 16, 20, 17, 17, 16, 12, 15, 15, 15, 8],
            ),
            "agility" => (
                self.physical,
                [12, 14, 13, 20, 17, 17, 16, 12, 9, 17, 19, 18],
            ),
            "balance" => (
                self.physical,
                [18, 14, 16, 11, 7, 18, 11, 11, 18, 15, 12, 14],
            ),
            "jumping" => (
                self.physical,
                [16, 14, 16, 6, 4, 14, 10, 12, 17, 17, 19, 15],
            ),
            "natural_fitness" => (
                self.physical,
                [12, 14, 14, 14, 11, 17, 14, 17, 14, 18, 17, 16],
            ),
            "pace" => (
                self.physical,
                [17, 16, 16, 18, 18, 12, 15, 11, 16, 15, 18, 17],
            ),
            "stamina" => (
                self.physical,
                [14, 17, 12, 17, 13, 18, 17, 15, 19, 17, 17, 15],
            ),
            "strength" => (self.physical, [14, 12, 14, 5, 4, 14, 8, 8, 20, 15, 18, 16]),
            "adaptability" => (self.hidden, [11, 14, 12, 14, 12, 12, 10, 4, 20, 15, 20, 18]),
            "ambition" => (
                self.hidden,
                [11, 17, 20, 18, 18, 20, 17, 17, 16, 20, 18, 18],
            ),
            "determination" => (
                self.hidden,
                [18, 14, 17, 20, 20, 20, 17, 19, 19, 20, 19, 16],
            ),
            "loyalty" => (self.hidden, [17, 12, 10, 19, 18, 10, 15, 15, 14, 5, 19, 13]),
            "pressure" => (self.hidden, [15, 12, 7, 19, 19, 13, 14, 15, 18, 17, 17, 18]),
            "professionalism" => (self.hidden, [14, 13, 11, 12, 20, 20, 12, 14, 7, 13, 15, 16]),
            "sportsmanship" => (self.hidden, [6, 17, 1, 12, 14, 10, 16, 4, 14, 14, 11, 15]),
            "temperament" => (self.hidden, [10, 15, 14, 11, 15, 20, 15, 10, 17, 10, 8, 16]),
            "consistency" => (
                self.hidden,
                [10, 14, 15, 18, 19, 19, 12, 15, 10, 17, 18, 15],
            ),
            "dirtiness" => (self.hidden, [7, 4, 10, 5, 7, 6, 4, 6, 20, 14, 8, 11]),
            "important_matches" => (self.hidden, [7, 15, 15, 20, 17, 16, 12, 13, 11, 18, 11, 16]),
            "injury_proneness" => (self.hidden, [2, 5, 14, 8, 13, 10, 1, 5, 12, 10, 3, 6]),
            "versatility" => (self.hidden, [6, 6, 11, 9, 17, 12, 12, 10, 14, 16, 1, 5]),
            "home_reputation" => (
                reputation,
                [
                    6500, 2250, 3750, 9000, 8750, 4750, 6406, 4600, 5750, 8800, 6000, 6000,
                ],
            ),
            "current_reputation" => (
                reputation,
                [
                    6500, 2250, 3750, 8750, 8500, 4750, 6406, 4600, 5750, 8800, 6000, 7650,
                ],
            ),
            "world_reputation" => (
                reputation,
                [
                    1000, 1000, 2500, 8000, 6500, 2500, 804, 650, 5750, 4000, 1000, 3500,
                ],
            ),
            "handling" => return self.goalkeeping.then_some(legend.goalkeeping()?[0]),
            "one_on_ones" => return self.goalkeeping.then_some(legend.goalkeeping()?[1]),
            "reflexes" => return self.goalkeeping.then_some(legend.goalkeeping()?[2]),
            _ => return None,
        };
        enabled.then_some(values[legend as usize])
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerTransformation {
    WorldClass,
    Wonderkid,
    TsigalkoOriginal(LegendOptions),
    TsigalkoPeak(LegendOptions),
    MadeiraOriginal(LegendOptions),
    MadeiraPeak(LegendOptions),
    SambaOriginal(LegendOptions),
    SambaPeak(LegendOptions),
    SaviolaOriginal(LegendOptions),
    SaviolaPeak(LegendOptions),
    AimarOriginal(LegendOptions),
    AimarPeak(LegendOptions),
    KerrOriginal(LegendOptions),
    KerrPeak(LegendOptions),
    BakirciogluOriginal(LegendOptions),
    BakirciogluPeak(LegendOptions),
    KallstromOriginal(LegendOptions),
    KallstromPeak(LegendOptions),
    WestOriginal(LegendOptions),
    WestPeak(LegendOptions),
    SaidOriginal(LegendOptions),
    SaidPeak(LegendOptions),
    ChiotisOriginal(LegendOptions),
    ChiotisPeak(LegendOptions),
    FreyOriginal(LegendOptions),
    FreyPeak(LegendOptions),
}

impl PlayerTransformation {
    pub fn key(self) -> &'static str {
        match self {
            Self::WorldClass => "world_class",
            Self::Wonderkid => "wonderkid",
            Self::TsigalkoOriginal(_) => "tsigalko_original",
            Self::TsigalkoPeak(_) => "tsigalko_peak",
            Self::MadeiraOriginal(_) => "madeira_original",
            Self::MadeiraPeak(_) => "madeira_peak",
            Self::SambaOriginal(_) => "samba_original",
            Self::SambaPeak(_) => "samba_peak",
            Self::SaviolaOriginal(_) => "saviola_original",
            Self::SaviolaPeak(_) => "saviola_peak",
            Self::AimarOriginal(_) => "aimar_original",
            Self::AimarPeak(_) => "aimar_peak",
            Self::KerrOriginal(_) => "kerr_original",
            Self::KerrPeak(_) => "kerr_peak",
            Self::BakirciogluOriginal(_) => "bakircioglu_original",
            Self::BakirciogluPeak(_) => "bakircioglu_peak",
            Self::KallstromOriginal(_) => "kallstrom_original",
            Self::KallstromPeak(_) => "kallstrom_peak",
            Self::WestOriginal(_) => "west_original",
            Self::WestPeak(_) => "west_peak",
            Self::SaidOriginal(_) => "said_original",
            Self::SaidPeak(_) => "said_peak",
            Self::ChiotisOriginal(_) => "chiotis_original",
            Self::ChiotisPeak(_) => "chiotis_peak",
            Self::FreyOriginal(_) => "frey_original",
            Self::FreyPeak(_) => "frey_peak",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformationSummary {
    pub legend_abilities: Option<(i16, i16)>,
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
        if preset == PlayerTransformation::Wonderkid
            && !self
                .player_age(player)
                .is_some_and(|age| age <= YOUTH_MAX_AGE)
        {
            return Err(invalid(
                "Wonderkid exige idade conhecida de até 21 anos na carreira.",
            ));
        }
        let abilities = self.pending(player).unwrap_or(player.abilities);
        use PlayerTransformation::*;
        let legend = match preset {
            TsigalkoOriginal(options) => Some((Legend::Tsigalko, options, false)),
            TsigalkoPeak(options) => Some((Legend::Tsigalko, options, true)),
            MadeiraOriginal(options) => Some((Legend::Madeira, options, false)),
            MadeiraPeak(options) => Some((Legend::Madeira, options, true)),
            SambaOriginal(options) => Some((Legend::Samba, options, false)),
            SambaPeak(options) => Some((Legend::Samba, options, true)),
            SaviolaOriginal(options) => Some((Legend::Saviola, options, false)),
            SaviolaPeak(options) => Some((Legend::Saviola, options, true)),
            AimarOriginal(options) => Some((Legend::Aimar, options, false)),
            AimarPeak(options) => Some((Legend::Aimar, options, true)),
            KerrOriginal(options) => Some((Legend::Kerr, options, false)),
            KerrPeak(options) => Some((Legend::Kerr, options, true)),
            BakirciogluOriginal(options) => Some((Legend::Bakircioglu, options, false)),
            BakirciogluPeak(options) => Some((Legend::Bakircioglu, options, true)),
            KallstromOriginal(options) => Some((Legend::Kallstrom, options, false)),
            KallstromPeak(options) => Some((Legend::Kallstrom, options, true)),
            WestOriginal(options) => Some((Legend::West, options, false)),
            WestPeak(options) => Some((Legend::West, options, true)),
            SaidOriginal(options) => Some((Legend::Said, options, false)),
            SaidPeak(options) => Some((Legend::Said, options, true)),
            ChiotisOriginal(options) => Some((Legend::Chiotis, options, false)),
            ChiotisPeak(options) => Some((Legend::Chiotis, options, true)),
            FreyOriginal(options) => Some((Legend::Frey, options, false)),
            FreyPeak(options) => Some((Legend::Frey, options, true)),
            WorldClass | Wonderkid => None,
        }
        .map(|(source, options, peak)| {
            let (ca, pa) = source.abilities();
            (source, options, if peak { pa } else { ca })
        });
        let (ca, pa) = if let Some((source, options, reference_ca)) = legend {
            (
                if options.ca {
                    reference_ca
                } else {
                    abilities.ca
                },
                if options.pa {
                    source.abilities().1
                } else {
                    abilities.pa
                },
            )
        } else {
            let ca = if world_class {
                abilities.ca.max(175)
            } else {
                abilities.ca
            };
            (ca, abilities.pa.max(185).max(ca.min(200)))
        };
        let raw = self.effective_raw_attributes(player);
        let old_keeper = raw(GOALKEEPER);
        let keeper = legend
            .and_then(|(source, options, _)| options.source(source, "goalkeeper", reputation))
            .unwrap_or(old_keeper);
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
            let before = field.display(raw(index), abilities.ca, old_keeper);
            let current = field.display(raw(index), ca, keeper);
            let minimum = if keys.contains(&field.key) {
                if world_class { 18 } else { 15 }
            } else if world_class && reputation && field.key == "world_reputation" {
                8000
            } else {
                current
            };
            if let Some((profile, options, reference_ca)) = legend {
                if let Some(source) = options.source(profile, field.key, reputation) {
                    let source_keeper = if profile.goalkeeping().is_some() {
                        20
                    } else {
                        0
                    };
                    let desired = field.display(source, reference_ca, source_keeper);
                    let after = field
                        .copy_value(desired, raw(index), ca, keeper)
                        .ok_or_else(stale_preview)?;
                    if after != current {
                        targets[index] = if field.display(source, ca, keeper) == after {
                            source
                        } else {
                            field.encode(after, raw(index), ca, keeper)?
                        };
                        add(
                            QuickSquadField::Attribute(index),
                            before,
                            after,
                            targets[index],
                        )?;
                    }
                }
            } else if current < minimum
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
            legend_abilities: legend.map(|(source, _, _)| source.abilities()),
            role: legend.map_or(role, |(source, _, _)| source.role()),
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
