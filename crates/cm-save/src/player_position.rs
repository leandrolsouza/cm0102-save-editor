use super::{FIELDS, Player, Session};

const MIN_POSITION: i32 = 15;

pub struct PlayerPosition {
    pub roles: Vec<&'static str>,
    pub sides: Vec<&'static str>,
}

impl PlayerPosition {
    pub(super) fn sort_key(&self) -> (Vec<usize>, Vec<usize>) {
        let ranks = |values: &[&str], order: &[&str]| {
            values
                .iter()
                .map(|value| {
                    order
                        .iter()
                        .position(|role| role == value)
                        .unwrap_or(order.len())
                })
                .collect()
        };
        (
            ranks(
                &self.roles,
                &[
                    "goalkeeper",
                    "sweeper",
                    "defender",
                    "defensiveMidfielder",
                    "midfielder",
                    "attackingMidfielder",
                    "forward",
                    "striker",
                ],
            ),
            ranks(&self.sides, &["right", "left", "centre"]),
        )
    }

    pub(super) fn matches_filters(&self, roles: &[&str], sides: &[&str]) -> bool {
        (roles.is_empty() || roles.iter().any(|role| self.roles.contains(role)))
            && (sides.is_empty() || sides.iter().any(|side| self.sides.contains(side)))
    }
}

impl Session {
    pub fn player_position(&self, player: &Player) -> PlayerPosition {
        format_position(std::array::from_fn(|index| {
            self.position_rating(player, index)
        }))
    }

    pub(super) fn position_rating(&self, player: &Player, index: usize) -> i32 {
        self.attribute_edits
            .get(&player.id)
            .and_then(|edits| edits.get(&index))
            .copied()
            .unwrap_or_else(|| FIELDS[index].raw(&player.attributes))
    }

    pub(super) fn fits_position(
        &self,
        player: &Player,
        (role, side): (usize, Option<usize>),
    ) -> bool {
        let fits = |index| (MIN_POSITION..=20).contains(&self.position_rating(player, index));
        fits(role) && side.is_none_or(fits)
    }
}

fn format_position(ratings: [i32; 12]) -> PlayerPosition {
    let [right, left, centre] = ratings[8..11].try_into().unwrap();
    // CM lowers the threshold only when the description would be empty.
    for floor in (10..=MIN_POSITION).rev() {
        let roles = roles_at(ratings, floor);
        if !roles.is_empty() {
            let sides = if ratings[0] >= floor {
                Vec::new()
            } else {
                format_sides(right, left, centre)
            };
            return PlayerPosition { roles, sides };
        }
    }
    PlayerPosition {
        roles: vec!["attackingMidfielder"],
        sides: format_sides(right, left, centre),
    }
}

fn roles_at(ratings: [i32; 12], floor: i32) -> Vec<&'static str> {
    // FIELDS starts with the 12 positional bytes in player.dat, in disk order.
    let [
        keeper,
        sweeper,
        defender,
        defensive,
        midfield,
        attacking,
        attacker,
        _,
        right,
        left,
        _,
        free_role,
    ] = ratings;
    let has_role = |rating| rating >= floor;
    let mut roles = Vec::new();
    for (rating, role) in [
        (keeper, "goalkeeper"),
        (sweeper, "sweeper"),
        (defender, "defender"),
    ] {
        if has_role(rating) {
            roles.push(role);
        }
    }
    if has_role(defensive) {
        roles.push("defensiveMidfielder");
    } else if has_role(attacking) && has_role(midfield) {
        roles.push("attackingMidfielder");
    } else if has_role(midfield) {
        roles.push("midfielder");
    }
    if has_role(attacker) {
        let is_forward = [attacking, right, left, free_role]
            .into_iter()
            .any(has_role);
        roles.push(if is_forward { "forward" } else { "striker" });
    }
    roles
}

fn format_sides(right: i32, left: i32, centre: i32) -> Vec<&'static str> {
    let side_floor = right.max(left).max(centre).clamp(10, 15);
    [(right, "right"), (left, "left"), (centre, "centre")]
        .into_iter()
        .filter_map(|(rating, side)| (rating >= side_floor).then_some(side))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_vinas_positions_and_side_at_the_games_threshold() {
        let position = format_position([1, 1, 20, 17, 14, 1, 1, 20, 1, 20, 5, 1]);
        assert_eq!(position.roles, ["defender", "defensiveMidfielder"]);
        assert_eq!(position.sides, ["left"]);
    }

    #[test]
    fn distinguishes_forwards_and_strikers_and_orders_sides_like_cm() {
        let forward = format_position([1, 1, 1, 1, 16, 18, 20, 1, 17, 15, 20, 1]);
        assert_eq!(forward.roles, ["attackingMidfielder", "forward"]);
        assert_eq!(forward.sides, ["right", "left", "centre"]);
        let striker = format_position([1, 1, 1, 1, 1, 1, 20, 1, 1, 1, 20, 1]);
        assert_eq!(striker.roles, ["striker"]);
        assert_eq!(striker.sides, ["centre"]);
    }

    #[test]
    fn uses_fallback_ratings_only_when_the_description_would_be_empty() {
        let fallback = format_position([1, 1, 14, 13, 1, 20, 1, 1, 13, 10, 1, 1]);
        assert_eq!(fallback.roles, ["defender"]);
        assert_eq!(fallback.sides, ["right"]);
        let mixed = format_position([20, 1, 15, 1, 1, 1, 1, 1, 18, 1, 20, 1]);
        assert_eq!(mixed.roles, ["goalkeeper", "defender"]);
        assert!(mixed.sides.is_empty());
    }
}
