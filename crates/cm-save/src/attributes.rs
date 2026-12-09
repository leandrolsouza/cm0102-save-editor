use crate::{Result, invalid};

#[derive(Clone, Copy)]
enum Location {
    Player(usize),
    Staff(usize),
}

#[derive(Clone, Copy)]
enum Scale {
    General,
    Outfield,
    Goalkeeper,
    OneOnOnes,
}

#[derive(Clone, Copy)]
enum Kind {
    Rating,
    Position,
    Reputation,
    Intrinsic(Scale),
    SignedIntrinsic,
}

#[derive(Clone, Copy)]
pub(crate) struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    location: Location,
    kind: Kind,
}

pub struct AttributeValue {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub original: i32,
    pub value: i32,
    pub raw: Option<i32>,
    pub original_raw: Option<i32>,
    pub minimum: i32,
    pub maximum: i32,
    pub edited: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Attributes {
    pub player: [u8; 60],
    pub staff: [u8; 8],
}

pub(crate) fn relative_rating(raw: i32, ca: i16, reduced: bool) -> i32 {
    // Evaluate the game's polynomial as a rational with denominator 1_200_000.
    let x = 20 * i64::from(raw) + i64::from(ca) * if reduced { 1 } else { 10 } + 2000;
    ((x * x + 2000 * x + 600_000) / 1_200_000).clamp(1, 20) as i32
}

impl Field {
    const fn player(
        key: &'static str,
        label: &'static str,
        group: &'static str,
        offset: usize,
        kind: Kind,
    ) -> Self {
        Self {
            key,
            label,
            group,
            location: Location::Player(offset),
            kind,
        }
    }

    const fn staff(key: &'static str, label: &'static str, offset: usize) -> Self {
        Self {
            key,
            label,
            group: "Personalidade",
            location: Location::Staff(offset),
            kind: Kind::Rating,
        }
    }

    pub(crate) fn raw(self, attributes: &Attributes) -> i32 {
        match self.location {
            Location::Player(offset) if matches!(self.kind, Kind::Reputation) => {
                let start = offset - 9;
                i32::from(u16::from_le_bytes(
                    attributes.player[start..start + 2].try_into().unwrap(),
                ))
            }
            Location::Player(offset) => i32::from(attributes.player[offset - 9] as i8),
            Location::Staff(offset) => i32::from(attributes.staff[offset - 86]),
        }
    }

    pub(crate) fn offset(self, player_start: u64, staff_start: u64) -> Result<u64> {
        match self.location {
            Location::Player(offset) => player_start.checked_add(offset as u64),
            Location::Staff(offset) => staff_start.checked_add(offset as u64),
        }
        .ok_or_else(|| invalid("Posição de atributo fora dos limites do save."))
    }

    pub(crate) fn is_reputation(self) -> bool {
        matches!(self.kind, Kind::Reputation)
    }

    pub(crate) fn display(self, raw: i32, ca: i16, goalkeeper: i32) -> i32 {
        let Kind::Intrinsic(scale) = self.kind else {
            return raw;
        };
        let reduced = match scale {
            Scale::General => false,
            Scale::Outfield => goalkeeper == 20,
            Scale::Goalkeeper => goalkeeper < 15,
            Scale::OneOnOnes => goalkeeper < 14,
        };
        relative_rating(raw, ca, reduced)
    }

    pub(crate) fn scout_display(self, raw: i32, ca: i16, goalkeeper: i32) -> i32 {
        let reduced = match self.kind {
            Kind::Intrinsic(Scale::General) => false,
            Kind::Intrinsic(Scale::Outfield) => goalkeeper >= 15,
            Kind::Intrinsic(Scale::Goalkeeper | Scale::OneOnOnes) => goalkeeper < 15,
            _ => return raw,
        };
        relative_rating(raw, ca, reduced)
    }

    pub(crate) fn value(
        self,
        raw: i32,
        original_raw: i32,
        original: i32,
        ca: i16,
        goalkeeper: i32,
    ) -> AttributeValue {
        let (minimum, maximum) = self.limits();
        AttributeValue {
            key: self.key,
            label: self.label,
            group: self.group,
            original,
            value: self.display(raw, ca, goalkeeper),
            raw: matches!(self.kind, Kind::Intrinsic(_)).then_some(raw),
            original_raw: matches!(self.kind, Kind::Intrinsic(_)).then_some(original_raw),
            minimum,
            maximum,
            edited: raw != original_raw,
        }
    }

    pub(crate) fn limits(self) -> (i32, i32) {
        match self.kind {
            Kind::Reputation => (0, 10_000),
            Kind::Position => (0, 20),
            Kind::Rating | Kind::Intrinsic(_) => (1, 20),
            Kind::SignedIntrinsic => (-125, 125),
        }
    }

    pub(crate) fn encode(self, value: i32, original: i32, ca: i16, goalkeeper: i32) -> Result<i32> {
        if value == self.display(original, ca, goalkeeper) {
            return Ok(original);
        }
        let (min, max) = self.limits();
        if !(min..=max).contains(&value) {
            return Err(invalid(format!(
                "{} deve ficar entre {min} e {max}.",
                self.label
            )));
        }
        if matches!(self.kind, Kind::Intrinsic(_)) {
            return (-128_i32..=127)
                .filter(|&raw| self.display(raw, ca, goalkeeper) == value)
                .min_by_key(|&raw| raw.abs_diff(original))
                .ok_or_else(|| {
                    invalid(format!(
                        "{} não alcança {value} com a CA e a posição de goleiro escolhidas.",
                        self.label
                    ))
                });
        }
        Ok(value)
    }

    pub(crate) fn copy_value(
        self,
        value: i32,
        original: i32,
        ca: i16,
        goalkeeper: i32,
    ) -> Option<i32> {
        if self.encode(value, original, ca, goalkeeper).is_ok() {
            return Some(value);
        }
        if !matches!(self.kind, Kind::Intrinsic(_)) {
            return None;
        }
        (-128_i32..=127)
            .min_by_key(|&raw| {
                (
                    self.display(raw, ca, goalkeeper).abs_diff(value),
                    raw.abs_diff(original),
                )
            })
            .map(|raw| self.display(raw, ca, goalkeeper))
    }
}

use Kind::{Intrinsic, Position, Rating, Reputation};
use Scale::{General, Goalkeeper, Outfield};

pub(crate) const FIELDS: &[Field] = &[
    Field::player("goalkeeper", "Goleiro", "Posições e pés", 15, Position),
    Field::player("sweeper", "Líbero", "Posições e pés", 16, Position),
    Field::player("defender", "Defesa", "Posições e pés", 17, Position),
    Field::player(
        "defensive_midfielder",
        "Volante",
        "Posições e pés",
        18,
        Position,
    ),
    Field::player("midfielder", "Meio-campo", "Posições e pés", 19, Position),
    Field::player(
        "attacking_midfielder",
        "Meia-atacante",
        "Posições e pés",
        20,
        Position,
    ),
    Field::player("attacker", "Atacante", "Posições e pés", 21, Position),
    Field::player("wing_back", "Ala", "Posições e pés", 22, Position),
    Field::player("right_side", "Lado direito", "Posições e pés", 23, Position),
    Field::player("left_side", "Lado esquerdo", "Posições e pés", 24, Position),
    Field::player("central", "Centro", "Posições e pés", 25, Position),
    Field::player("free_role", "Função livre", "Posições e pés", 26, Position),
    Field::player("left_foot", "Pé esquerdo", "Posições e pés", 48, Rating),
    Field::player("right_foot", "Pé direito", "Posições e pés", 59, Rating),
    Field::player("corners", "Escanteios", "Técnicos", 34, Rating),
    Field::player(
        "crossing",
        "Cruzamento",
        "Técnicos",
        35,
        Intrinsic(Outfield),
    ),
    Field::player("dribbling", "Drible", "Técnicos", 38, Intrinsic(Outfield)),
    Field::player(
        "finishing",
        "Finalização",
        "Técnicos",
        39,
        Intrinsic(Outfield),
    ),
    Field::player("free_kicks", "Cobrança de faltas", "Técnicos", 41, Rating),
    Field::player("heading", "Cabeceio", "Técnicos", 43, Intrinsic(General)),
    Field::player(
        "long_shots",
        "Chutes de longe",
        "Técnicos",
        49,
        Intrinsic(General),
    ),
    Field::player("marking", "Marcação", "Técnicos", 50, Intrinsic(Outfield)),
    Field::player("passing", "Passe", "Técnicos", 55, Intrinsic(General)),
    Field::player("penalties", "Pênaltis", "Técnicos", 56, Intrinsic(General)),
    Field::player("tackling", "Desarme", "Técnicos", 62, Intrinsic(General)),
    Field::player("technique", "Técnica", "Técnicos", 64, Rating),
    Field::player(
        "throw_ins",
        "Arremessos laterais (valor interno)",
        "Técnicos",
        65,
        Kind::SignedIntrinsic,
    ),
    Field::player("aggression", "Agressividade", "Mentais", 28, Rating),
    Field::player(
        "anticipation",
        "Antecipação",
        "Mentais",
        30,
        Intrinsic(General),
    ),
    Field::player("bravery", "Coragem", "Mentais", 32, Rating),
    Field::player("decisions", "Decisão", "Mentais", 36, Intrinsic(General)),
    Field::player("flair", "Imprevisibilidade", "Mentais", 40, Rating),
    Field::player("leadership", "Liderança", "Mentais", 47, Rating),
    Field::player(
        "movement",
        "Movimentação sem bola",
        "Mentais",
        51,
        Intrinsic(Outfield),
    ),
    Field::player(
        "positioning",
        "Posicionamento",
        "Mentais",
        57,
        Intrinsic(General),
    ),
    Field::player("teamwork", "Trabalho em equipe", "Mentais", 63, Rating),
    Field::player("vision", "Criatividade", "Mentais", 67, Intrinsic(Outfield)),
    Field::player("work_rate", "Índice de trabalho", "Mentais", 68, Rating),
    Field::player("acceleration", "Aceleração", "Físicos", 27, Rating),
    Field::player("agility", "Agilidade", "Físicos", 29, Rating),
    Field::player("balance", "Equilíbrio", "Físicos", 31, Rating),
    Field::player("jumping", "Impulsão", "Físicos", 46, Rating),
    Field::player("natural_fitness", "Forma natural", "Físicos", 52, Rating),
    Field::player("pace", "Velocidade", "Físicos", 54, Rating),
    Field::player("stamina", "Resistência", "Físicos", 60, Rating),
    Field::player("strength", "Força", "Físicos", 61, Rating),
    Field::player(
        "handling",
        "Jogo de mãos",
        "Goleiro",
        42,
        Intrinsic(Goalkeeper),
    ),
    Field::player(
        "one_on_ones",
        "Um contra um",
        "Goleiro",
        53,
        Intrinsic(Scale::OneOnOnes),
    ),
    Field::player("reflexes", "Reflexos", "Goleiro", 58, Intrinsic(Goalkeeper)),
    Field::staff("adaptability", "Adaptabilidade", 86),
    Field::staff("ambition", "Ambição", 87),
    Field::staff("determination", "Determinação", 88),
    Field::staff("loyalty", "Lealdade", 89),
    Field::staff("pressure", "Pressão", 90),
    Field::staff("professionalism", "Profissionalismo", 91),
    Field::staff("sportsmanship", "Espírito esportivo", 92),
    Field::staff("temperament", "Temperamento", 93),
    Field::player("consistency", "Consistência", "Ocultos", 33, Rating),
    Field::player("dirtiness", "Deslealdade em campo", "Ocultos", 37, Rating),
    Field::player(
        "important_matches",
        "Jogos importantes",
        "Ocultos",
        44,
        Rating,
    ),
    Field::player(
        "injury_proneness",
        "Propensão a lesões",
        "Ocultos",
        45,
        Rating,
    ),
    Field::player("versatility", "Versatilidade", "Ocultos", 66, Rating),
    Field::player("home_reputation", "Nacional", "Reputação", 9, Reputation),
    Field::player("current_reputation", "Atual", "Reputação", 11, Reputation),
    Field::player(
        "world_reputation",
        "Internacional",
        "Reputação",
        13,
        Reputation,
    ),
];

pub(crate) const GOALKEEPER: usize = 0;

#[cfg(test)]
mod copy_tests {
    use super::*;

    #[test]
    fn copies_the_nearest_display_value_when_the_destination_cannot_reach_the_source() {
        let field = FIELDS
            .iter()
            .copied()
            .find(|field| field.key == "crossing")
            .unwrap();
        let target = field.copy_value(1, -30, 200, 0).unwrap();
        assert!(target > 1);
        let raw = field.encode(target, -30, 200, 0).unwrap();
        assert_eq!(field.display(raw, 200, 0), target);
        for raw in -128..=127 {
            assert!(field.display(raw, 200, 0) >= target);
        }
        let direct = FIELDS
            .iter()
            .copied()
            .find(|field| field.key == "pace")
            .unwrap();
        assert_eq!(direct.copy_value(12, 7, 20, 20), Some(12));
        assert_eq!(direct.copy_value(0, 7, 20, 20), None);
    }
}
