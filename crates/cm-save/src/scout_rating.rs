use std::sync::OnceLock;

use super::{Bounds, FIELDS, GOALKEEPER};

const ROLES: usize = 7;
const CA_WEIGHT: i64 = 25;
const TOTAL_WEIGHTS: [i64; ROLES] = [222, 261, 251, 258, 276, 295, 247];

// GK, defence (including sweeper), DM, M, AM, WB, attack.
// Negative weights indicate attributes scored as 21 minus the value.
const WEIGHTS: [(&str, [i8; ROLES]); 46] = [
    ("acceleration", [4, 9, 4, 7, 7, 12, 14]),
    ("aggression", [3, 5, 8, 3, 5, 7, 7]),
    ("agility", [12, 0, 0, 0, 0, 0, 0]),
    ("anticipation", [6, 10, 6, 8, 8, 6, 15]),
    ("balance", [8, 2, 2, 2, 2, 2, 2]),
    ("bravery", [6, 5, 7, 3, 3, 3, 3]),
    ("consistency", [7, 6, 6, 6, 6, 6, 5]),
    ("crossing", [0, 4, 2, 5, 7, 15, 0]),
    ("decisions", [6, 6, 9, 7, 9, 10, 5]),
    ("dirtiness", [0, -4, -4, -2, -1, -1, 0]),
    ("dribbling", [0, 0, 0, 6, 15, 20, 8]),
    ("finishing", [0, 0, 0, 2, 10, 7, 20]),
    ("flair", [0, 0, 0, 5, 7, 10, 9]),
    ("handling", [20, 0, 0, 0, 0, 0, 0]),
    ("heading", [1, 9, 8, 5, 5, 8, 5]),
    ("important_matches", [4, 6, 6, 6, 6, 6, 6]),
    ("injury_proneness", [-3, -4, -4, -4, -4, -4, -4]),
    ("jumping", [6, 6, 5, 3, 3, 5, 3]),
    ("leadership", [8, 6, 6, 5, 5, 3, 1]),
    ("left_foot", [3, 5, 5, 5, 5, 5, 5]),
    ("long_shots", [0, 0, 0, 0, 11, 0, 7]),
    ("marking", [0, 20, 8, 7, 0, 0, 0]),
    ("movement", [0, 0, 0, 5, 10, 13, 10]),
    ("natural_fitness", [3, 5, 5, 5, 5, 6, 4]),
    ("one_on_ones", [8, 0, 0, 0, 0, 0, 0]),
    ("pace", [0, 10, 6, 6, 9, 9, 13]),
    ("passing", [1, 7, 12, 18, 15, 10, 10]),
    ("positioning", [20, 20, 18, 6, 0, 0, 0]),
    ("reflexes", [20, 0, 0, 0, 0, 0, 0]),
    ("right_foot", [3, 5, 5, 5, 5, 5, 5]),
    ("stamina", [1, 7, 7, 7, 11, 11, 7]),
    ("strength", [4, 6, 6, 6, 6, 8, 6]),
    ("tackling", [6, 20, 13, 4, 0, 0, 0]),
    ("teamwork", [4, 6, 11, 10, 10, 7, 2]),
    ("technique", [0, 0, 0, 6, 7, 9, 4]),
    ("versatility", [0, 3, 4, 3, 3, 3, 3]),
    ("vision", [0, 0, 0, 12, 15, 15, 3]),
    ("work_rate", [0, 6, 15, 15, 2, 10, 2]),
    ("adaptability", [3, 3, 3, 3, 3, 3, 3]),
    ("ambition", [5, 5, 5, 5, 5, 5, 5]),
    ("determination", [6, 6, 6, 6, 6, 6, 6]),
    ("loyalty", [4, 4, 4, 4, 4, 4, 4]),
    ("pressure", [6, 6, 6, 6, 6, 6, 6]),
    ("professionalism", [3, 3, 3, 3, 3, 3, 3]),
    ("sportsmanship", [2, 2, 2, 2, 2, 2, 2]),
    ("temperament", [1, 5, 5, 5, 5, 5, 5]),
];

static FIELD_INDICES: OnceLock<[usize; WEIGHTS.len()]> = OnceLock::new();

pub(super) fn matches_rating(ca: i16, raw: impl Fn(usize) -> i32, (min, max): Bounds) -> bool {
    let (numerator, denominator) = rating(ca, raw);
    min.is_none_or(|min| numerator >= i64::from(min) * denominator)
        && max.is_none_or(|max| numerator <= i64::from(max) * denominator)
}

pub(super) fn percentage(ca: i16, raw: impl Fn(usize) -> i32) -> f64 {
    let (numerator, denominator) = rating(ca, raw);
    numerator as f64 / denominator as f64
}

fn rating(ca: i16, raw: impl Fn(usize) -> i32) -> (i64, i64) {
    // The Scout reads CA as an unsigned word.
    let ca = ca as u16;
    let conversion_ca = ca.min(i16::MAX as u16) as i16;
    let goalkeeper = raw(GOALKEEPER);
    let [
        sweeper,
        defender,
        defensive,
        midfield,
        attacking,
        attack,
        wing_back,
        right,
        left,
    ] = std::array::from_fn(|index| raw(index + 1) >= 15);
    let eligible = [
        goalkeeper >= 15,
        defender || sweeper,
        defensive,
        midfield,
        attacking,
        (midfield || attacking || wing_back) && (left || right),
        attack,
    ];
    if !eligible.contains(&true) {
        return (0, 1);
    }

    let indices = FIELD_INDICES.get_or_init(|| {
        WEIGHTS.map(|(key, _)| FIELDS.iter().position(|field| field.key == key).unwrap())
    });
    let mut totals = [i64::from(ca) * CA_WEIGHT; ROLES];
    for (index, (_, weights)) in indices.iter().copied().zip(WEIGHTS) {
        let value = FIELDS[index].scout_display(raw(index), conversion_ca, goalkeeper);
        for ((sum, weight), eligible) in totals.iter_mut().zip(weights).zip(eligible) {
            if eligible {
                let weighted_value = if weight < 0 { 21 - value } else { value };
                // Put CA / 200 and attributes / 20 on the same denominator.
                *sum += 10 * i64::from(weighted_value) * i64::from(weight.unsigned_abs());
            }
        }
    }

    totals
        .into_iter()
        .zip(TOTAL_WEIGHTS)
        .zip(eligible)
        .filter(|(_, eligible)| *eligible)
        .map(|((total, weights), _)| (100 * total, 200 * weights))
        .fold((0, 1), |best, score| {
            if score.0 * best.1 > best.0 * score.1 {
                score
            } else {
                best
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attributes::Attributes;

    #[test]
    fn matches_the_classic_scout_on_reference_records() {
        let scores = [
            43.175675675676,
            45.574712643678,
            48.067796610169,
            51.215139442231,
            51.016949152542,
            61.811594202899,
            68.265765765766,
            63.243243243243,
            70.459770114943,
            62.5,
            64.342629482072,
            0.0,
            63.003875968992,
            68.198380566802,
        ];
        let throw_ins = [3, 7, 9, 8, 15, 19, 14, 17, 6, 2, 11, 14, 17, 20];
        for (seed, expected) in scores.into_iter().enumerate() {
            let mut attributes = Attributes {
                player: [0; 60],
                staff: [0; 8],
            };
            let ca = (50 + seed * 12) as i16;
            for offset in 27..69 {
                attributes.player[offset - 9] = ((offset * 7 + seed * 11) % 20 + 1) as u8;
            }
            for offset in 86..94 {
                attributes.staff[offset - 86] = ((offset * 3 + seed * 5) % 20 + 1) as u8;
            }
            attributes.player[15 - 9] = if seed % 3 == 0 { 15 } else { 14 };
            attributes.player[15 + seed % 7 - 9] = 20;
            if seed % 2 == 0 {
                attributes.player[22 - 9] = 20;
                attributes.player[23 - 9] = 20;
            }
            if seed >= 11 {
                attributes.player[15 - 9..27 - 9].fill(0);
            }
            if seed == 12 {
                attributes.player[19 - 9] = 20;
            }
            if seed == 13 {
                attributes.player[21 - 9] = 20;
            }
            for (i, offset) in [
                30, 35, 36, 38, 39, 42, 43, 49, 50, 51, 53, 55, 56, 57, 58, 62, 65, 67,
            ]
            .into_iter()
            .enumerate()
            {
                attributes.player[offset - 9] = (((seed * 17 + i * 13) % 170) as i32 - 85) as u8;
            }
            let raw = |index: usize| FIELDS[index].raw(&attributes);
            if seed == 9 {
                assert!(matches_rating(ca, raw, (Some(62), Some(63))));
                assert!(!matches_rating(ca, raw, (None, Some(62))));
            }
            let (numerator, denominator) = rating(ca, raw);
            let actual = numerator as f64 / denominator as f64;
            assert!(
                (actual - expected).abs() < 1e-9,
                "record {seed}: {actual} != {expected}"
            );
            let throw_in = i32::from(attributes.player[65 - 9] as i8);
            assert_eq!(
                super::super::scout_throw_ins(throw_in, ca, raw(GOALKEEPER)),
                throw_ins[seed]
            );
        }
    }
}
