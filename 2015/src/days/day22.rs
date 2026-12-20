//! Day 22: Wizard Simulator 20XX
//!
//! Each spell leads from one state of the fight to another at a cost in mana, so
//! the cheapest win is a shortest path: Dijkstra's algorithm, where a state is the
//! fight as it stands at the start of a player turn.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

const PLAYER_HIT_POINTS: u32 = 50;
const PLAYER_MANA: u32 = 500;

const SHIELD_ARMOR: u32 = 7;
const POISON_DAMAGE: u32 = 3;
const RECHARGE_MANA: u32 = 101;

#[derive(Clone, Copy, Debug)]
enum Spell {
    MagicMissile,
    Drain,
    Shield,
    Poison,
    Recharge,
}

impl Spell {
    const ALL: [Spell; 5] = [
        Spell::MagicMissile,
        Spell::Drain,
        Spell::Shield,
        Spell::Poison,
        Spell::Recharge,
    ];

    const fn cost(self) -> u32 {
        match self {
            Spell::MagicMissile => 53,
            Spell::Drain => 73,
            Spell::Shield => 113,
            Spell::Poison => 173,
            Spell::Recharge => 229,
        }
    }
}

struct Boss {
    hit_points: u32,
    damage: u32,
}

/// The fight between two turns. Hit points stop at zero, and each timer counts the
/// turns its effect has left.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct State {
    hit_points: u32,
    mana: u32,
    boss_hit_points: u32,
    shield: u32,
    poison: u32,
    recharge: u32,
}

impl State {
    fn new(hit_points: u32, mana: u32, boss_hit_points: u32) -> Self {
        State {
            hit_points,
            mana,
            boss_hit_points,
            shield: 0,
            poison: 0,
            recharge: 0,
        }
    }

    fn armor(&self) -> u32 {
        if self.shield > 0 { SHIELD_ARMOR } else { 0 }
    }

    /// Run the active effects, as happens at the start of every turn.
    fn apply_effects(mut self) -> Self {
        if self.poison > 0 {
            self.boss_hit_points = self.boss_hit_points.saturating_sub(POISON_DAMAGE);
        }
        if self.recharge > 0 {
            self.mana += RECHARGE_MANA;
        }
        for timer in [&mut self.shield, &mut self.poison, &mut self.recharge] {
            *timer = timer.saturating_sub(1);
        }
        self
    }

    /// Cast a spell, or `None` if it's too expensive or its effect is still active.
    fn cast(mut self, spell: Spell) -> Option<Self> {
        self.mana = self.mana.checked_sub(spell.cost())?;
        match spell {
            Spell::MagicMissile => {
                self.boss_hit_points = self.boss_hit_points.saturating_sub(4);
            }
            Spell::Drain => {
                self.boss_hit_points = self.boss_hit_points.saturating_sub(2);
                self.hit_points += 2;
            }
            Spell::Shield => start_effect(&mut self.shield, 6)?,
            Spell::Poison => start_effect(&mut self.poison, 6)?,
            Spell::Recharge => start_effect(&mut self.recharge, 5)?,
        }
        Some(self)
    }

    /// The boss's whole turn. It only attacks if it survives the effects.
    fn boss_turn(self, damage: u32) -> Self {
        // A shield still protects on the turn its timer runs out.
        let armor = self.armor();
        let mut next = self.apply_effects();
        if next.boss_hit_points > 0 {
            let hit = damage.saturating_sub(armor).max(1);
            next.hit_points = next.hit_points.saturating_sub(hit);
        }
        next
    }
}

fn start_effect(timer: &mut u32, turns: u32) -> Option<()> {
    (*timer == 0).then(|| *timer = turns)
}

pub fn part1(input: &str) -> Option<String> {
    solve(input, 0)
}

pub fn part2(input: &str) -> Option<String> {
    solve(input, 1)
}

fn solve(input: &str, turn_penalty: u32) -> Option<String> {
    let boss = parse(input)?;
    let start = State::new(PLAYER_HIT_POINTS, PLAYER_MANA, boss.hit_points);
    least_mana_to_win(start, boss.damage, turn_penalty).map(|mana| mana.to_string())
}

/// Read the stats by label, so their order doesn't matter.
fn parse(input: &str) -> Option<Boss> {
    let stat = |name: &str| {
        input.lines().find_map(|line| {
            let (label, value) = line.split_once(':')?;
            (label.trim() == name).then(|| value.trim().parse().ok())?
        })
    };
    Some(Boss {
        hit_points: stat("Hit Points")?,
        damage: stat("Damage")?,
    })
}

/// The player loses `turn_penalty` hit points at the start of each of their turns,
/// before any effects apply.
///
/// The search always ends: only Drain restores hit points, and it wears the boss
/// down too, so no fight lasts forever.
fn least_mana_to_win(start: State, boss_damage: u32, turn_penalty: u32) -> Option<u32> {
    let mut queue = BinaryHeap::from([Reverse((0, start))]);
    let mut seen = HashSet::new();

    while let Some(Reverse((spent, mut state))) = queue.pop() {
        if !seen.insert(state) {
            continue;
        }
        state.hit_points = state.hit_points.saturating_sub(turn_penalty);
        if state.hit_points == 0 {
            continue;
        }
        // States come out cheapest first, so the first win is the best one.
        let state = state.apply_effects();
        if state.boss_hit_points == 0 {
            return Some(spent);
        }
        for spell in Spell::ALL {
            let Some(next) = state.cast(spell) else {
                continue;
            };
            let next = next.boss_turn(boss_damage);
            if next.hit_points > 0 {
                queue.push(Reverse((spent + spell.cost(), next)));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOSS_DAMAGE: u32 = 8;

    /// Replay a fight's log, checking the state at the start of every turn.
    /// Returns the starting state and the mana spent.
    fn replay(log: &str) -> (State, u32) {
        let turns: Vec<&str> = log.trim().split("\n\n").collect();
        let [hit_points, _, mana, boss] = stats(turns[0]);
        let start = State::new(hit_points, mana, boss);

        let mut state = start;
        let mut spent = 0;
        for turn in turns {
            let shown = [
                state.hit_points,
                state.armor(),
                state.mana,
                state.boss_hit_points,
            ];
            assert_eq!(shown, stats(turn), "{turn}");

            if turn.starts_with("-- Player") {
                let spell = spell_cast(turn);
                state = state.apply_effects().cast(spell).expect("a legal spell");
                spent += spell.cost();
            } else {
                state = state.boss_turn(BOSS_DAMAGE);
            }
        }
        assert_eq!(state.boss_hit_points, 0);
        assert!(state.hit_points > 0);
        (start, spent)
    }

    /// Player hit points, armor and mana, then boss hit points.
    fn stats(turn: &str) -> [u32; 4] {
        let numbers: Vec<u32> = turn
            .lines()
            .filter(|line| line.starts_with("- "))
            .flat_map(str::split_whitespace)
            .filter_map(|word| word.parse().ok())
            .collect();
        numbers.try_into().expect("four stats")
    }

    fn spell_cast(turn: &str) -> Spell {
        let (_, cast) = turn.split_once("Player casts ").expect("a spell");
        let name = cast.split([',', '.']).next().unwrap().replace(' ', "");
        Spell::ALL
            .into_iter()
            .find(|spell| format!("{spell:?}") == name)
            .expect("a known spell")
    }

    #[test]
    fn replays_first_example() {
        let Some(log) = crate::example("22-test.txt") else {
            return;
        };
        let (start, spent) = replay(&log);
        // No cheaper set of spells does enough damage in time.
        assert_eq!(least_mana_to_win(start, BOSS_DAMAGE, 0), Some(spent));
    }

    #[test]
    fn replays_second_example() {
        let Some(log) = crate::example("22-2-test.txt") else {
            return;
        };
        let (start, spent) = replay(&log);
        assert!(least_mana_to_win(start, BOSS_DAMAGE, 0).is_some_and(|least| least <= spent));
    }

    #[test]
    fn effects_restart_only_once_they_end() {
        let mut state = State::new(10, 1000, 100);
        state.poison = 2;
        let state = state.apply_effects();
        assert!(state.cast(Spell::Poison).is_none());
        assert!(state.apply_effects().cast(Spell::Poison).is_some());
    }

    #[test]
    fn turn_penalty_kills_before_effects_apply() {
        // Poison is about to finish the boss, if the player lives to see it.
        let mut state = State::new(1, 0, POISON_DAMAGE);
        state.poison = 1;
        assert_eq!(least_mana_to_win(state, BOSS_DAMAGE, 0), Some(0));
        assert_eq!(least_mana_to_win(state, BOSS_DAMAGE, 1), None);
    }

    #[test]
    fn no_win_without_mana() {
        assert_eq!(least_mana_to_win(State::new(50, 52, 1), 1, 0), None);
    }
}
