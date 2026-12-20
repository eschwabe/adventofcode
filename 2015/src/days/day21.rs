//! Day 21: RPG Simulator 20XX
//!
//! The shop allows so few loadouts that every one can be tried. A fight needs no
//! simulation: the player goes first, so they win if they need no more turns to
//! finish the boss than the boss needs to finish them.

const PLAYER_HIT_POINTS: u32 = 100;

/// Something to equip. A set of items is also an `Item`, holding the totals.
#[derive(Clone, Copy)]
struct Item {
    cost: u32,
    damage: u32,
    armor: u32,
}

const NOTHING: Item = item(0, 0, 0);

const WEAPONS: [Item; 5] = [
    item(8, 4, 0),
    item(10, 5, 0),
    item(25, 6, 0),
    item(40, 7, 0),
    item(74, 8, 0),
];

/// Armor is optional, so the first choice is to wear none.
const ARMOR: [Item; 6] = [
    NOTHING,
    item(13, 0, 1),
    item(31, 0, 2),
    item(53, 0, 3),
    item(75, 0, 4),
    item(102, 0, 5),
];

const RINGS: [Item; 6] = [
    item(25, 1, 0),
    item(50, 2, 0),
    item(100, 3, 0),
    item(20, 0, 1),
    item(40, 0, 2),
    item(80, 0, 3),
];

const fn item(cost: u32, damage: u32, armor: u32) -> Item {
    Item {
        cost,
        damage,
        armor,
    }
}

impl Item {
    const fn plus(self, other: Item) -> Item {
        item(
            self.cost + other.cost,
            self.damage + other.damage,
            self.armor + other.armor,
        )
    }
}

struct Fighter {
    hit_points: u32,
    damage: u32,
    armor: u32,
}

impl Fighter {
    fn player(loadout: Item) -> Self {
        Fighter {
            hit_points: PLAYER_HIT_POINTS,
            damage: loadout.damage,
            armor: loadout.armor,
        }
    }

    /// Whether this fighter wins when attacking first.
    fn beats(&self, other: &Fighter) -> bool {
        self.turns_to_defeat(other) <= other.turns_to_defeat(self)
    }

    fn turns_to_defeat(&self, other: &Fighter) -> u32 {
        let hit = self.damage.saturating_sub(other.armor).max(1);
        other.hit_points.div_ceil(hit)
    }
}

pub fn part1(input: &str) -> Option<String> {
    let boss = parse(input)?;
    loadouts()
        .filter(|&loadout| Fighter::player(loadout).beats(&boss))
        .map(|loadout| loadout.cost)
        .min()
        .map(|cost| cost.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let boss = parse(input)?;
    loadouts()
        .filter(|&loadout| !Fighter::player(loadout).beats(&boss))
        .map(|loadout| loadout.cost)
        .max()
        .map(|cost| cost.to_string())
}

/// Read the stats by label, so their order doesn't matter.
fn parse(input: &str) -> Option<Fighter> {
    let stat = |name: &str| {
        input.lines().find_map(|line| {
            let (label, value) = line.split_once(':')?;
            (label.trim() == name).then(|| value.trim().parse().ok())?
        })
    };
    Some(Fighter {
        hit_points: stat("Hit Points")?,
        damage: stat("Damage")?,
        armor: stat("Armor")?,
    })
}

/// The totals of every allowed purchase: one weapon, at most one armor and up to
/// two different rings.
fn loadouts() -> impl Iterator<Item = Item> {
    let ring_sets = ring_sets();
    WEAPONS
        .iter()
        .flat_map(|weapon| ARMOR.iter().map(|armor| weapon.plus(*armor)))
        .flat_map(move |gear| {
            ring_sets
                .clone()
                .into_iter()
                .map(move |rings| gear.plus(rings))
        })
}

/// Every choice of zero, one or two rings.
fn ring_sets() -> Vec<Item> {
    let mut sets = vec![NOTHING];
    for (i, &ring) in RINGS.iter().enumerate() {
        sets.push(ring);
        sets.extend(RINGS[i + 1..].iter().map(|&other| ring.plus(other)));
    }
    sets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_fight() {
        let (Some(boss), Some(player)) = (
            crate::example("21-test.txt"),
            crate::example("21-2-test.txt"),
        ) else {
            return;
        };
        let boss = parse(&boss).expect("valid boss stats");
        let mut player = parse(&player).expect("valid player stats");
        assert_eq!(player.turns_to_defeat(&boss), 4);
        assert!(player.beats(&boss));

        // Two fewer hit points and the boss lands the last blow first.
        player.hit_points -= 2;
        assert!(!player.beats(&boss));
    }

    #[test]
    fn armor_never_blocks_everything() {
        let attacker = Fighter {
            hit_points: 1,
            damage: 8,
            armor: 0,
        };
        let defender = Fighter {
            hit_points: 10,
            damage: 0,
            armor: 300,
        };
        assert_eq!(attacker.turns_to_defeat(&defender), 10);
    }

    #[test]
    fn counts_every_loadout() {
        // 5 weapons, 6 armor choices, and 1 + 6 + 15 ring choices.
        assert_eq!(loadouts().count(), 5 * 6 * 22);
    }
}
