//! Day 19: Medicine for Rudolph
//!
//! Apply each replacement at every place it matches and count the distinct
//! results.
//!
//! For part 2, each replacement turns one atom into a sequence of atoms, so the
//! replacements form a context-free grammar and building the medicine means
//! parsing it. A CYK parse finds the fewest steps from every atom to every
//! stretch of the medicine, shortest stretches first, so the answer is a true
//! minimum rather than the result of a greedy search.

use std::collections::{HashMap, HashSet};

pub fn part1(input: &str) -> Option<String> {
    let (replacements, medicine) = parse(input)?;
    Some(
        one_step_molecules(&replacements, medicine)
            .len()
            .to_string(),
    )
}

pub fn part2(input: &str) -> Option<String> {
    let (replacements, medicine) = parse(input)?;
    let mut grammar = Grammar::new(&replacements)?;
    Some(grammar.fewest_steps(START, medicine)?.to_string())
}

/// The molecule that fabrication begins with.
const START: &str = "e";

/// Splits the input into its `(from, to)` replacements and the medicine molecule.
fn parse(input: &str) -> Option<(Vec<(&str, &str)>, &str)> {
    let mut lines = input.lines().map(str::trim).filter(|line| !line.is_empty());
    let medicine = lines.next_back()?;
    let replacements = lines
        .map(|line| line.split_once(" => "))
        .collect::<Option<_>>()?;
    Some((replacements, medicine))
}

/// Every distinct molecule that a single replacement can turn `molecule` into.
fn one_step_molecules(replacements: &[(&str, &str)], molecule: &str) -> HashSet<String> {
    replacements
        .iter()
        .flat_map(|&(from, to)| {
            molecule.match_indices(from).map(move |(at, _)| {
                let (before, after) = (&molecule[..at], &molecule[at + from.len()..]);
                format!("{before}{to}{after}")
            })
        })
        .collect()
}

/// Splits a molecule into atoms, each starting at a capital letter.
fn atoms(molecule: &str) -> Vec<&str> {
    let mut atoms = Vec::new();
    let mut rest = molecule;
    while let Some(first) = rest.chars().next() {
        let end = rest[first.len_utf8()..]
            .find(|c: char| c.is_ascii_uppercase())
            .map_or(rest.len(), |at| at + first.len_utf8());
        let (atom, tail) = rest.split_at(end);
        atoms.push(atom);
        rest = tail;
    }
    atoms
}

type Symbol = usize;

/// A rule that makes `parent` from two neighbouring symbols.
struct Pair {
    right: Symbol,
    parent: Symbol,
    steps: usize,
}

/// The symbols that can produce one stretch of the medicine, with the fewest
/// steps each needs. Only a few symbols fit any stretch, so a list is enough.
type Cell = Vec<(Symbol, usize)>;

/// The replacements, with longer results broken up so that every rule makes one
/// or two symbols: `A => BCD` becomes `A => B x` (one step) and `x => CD` (free).
#[derive(Default)]
struct Grammar {
    ids: HashMap<String, Symbol>,
    /// `(parent, child)` for replacements that swap one atom for another.
    singles: Vec<(Symbol, Symbol)>,
    /// Two-symbol rules, indexed by their left symbol.
    pairs: Vec<Vec<Pair>>,
}

impl Grammar {
    /// Assumes, as in the real input, that replacements only ever act on whole
    /// atoms. Returns `None` if some `from` is not a single atom, or also matches
    /// inside a different atom (as H would in He).
    fn new(replacements: &[(&str, &str)]) -> Option<Self> {
        let all_atoms: HashSet<&str> = replacements
            .iter()
            .flat_map(|&(from, to)| [atoms(from), atoms(to)].concat())
            .collect();

        let mut grammar = Self::default();
        for &(from, to) in replacements {
            let acts_on_whole_atoms = atoms(from).len() == 1
                && all_atoms
                    .iter()
                    .all(|&atom| atom == from || !atom.contains(from));
            if !acts_on_whole_atoms {
                return None;
            }
            grammar.add_rule(from, to)?;
        }
        Some(grammar)
    }

    fn add_rule(&mut self, from: &str, to: &str) -> Option<()> {
        let mut parent = self.atom_symbol(from);
        let parts: Vec<Symbol> = atoms(to)
            .into_iter()
            .map(|atom| self.atom_symbol(atom))
            .collect();
        let (&last, init) = parts.split_last()?;
        let Some((&second_last, leading)) = init.split_last() else {
            self.singles.push((parent, last));
            return Some(());
        };

        // Only the first rule of the chain counts as a step.
        let mut steps = 1;
        for &left in leading {
            let right = self.new_symbol();
            self.pairs[left].push(Pair {
                right,
                parent,
                steps,
            });
            parent = right;
            steps = 0;
        }
        self.pairs[second_last].push(Pair {
            right: last,
            parent,
            steps,
        });
        Some(())
    }

    fn atom_symbol(&mut self, atom: &str) -> Symbol {
        if let Some(&symbol) = self.ids.get(atom) {
            return symbol;
        }
        let symbol = self.new_symbol();
        self.ids.insert(atom.to_string(), symbol);
        symbol
    }

    fn new_symbol(&mut self) -> Symbol {
        self.pairs.push(Vec::new());
        self.pairs.len() - 1
    }

    /// Fewest replacements that turn the atom `start` into `molecule`, or `None`
    /// if it can't be made.
    fn fewest_steps(&mut self, start: &str, molecule: &str) -> Option<usize> {
        let start = self.atom_symbol(start);
        let molecule: Vec<Symbol> = atoms(molecule)
            .into_iter()
            .map(|atom| self.atom_symbol(atom))
            .collect();
        let count = molecule.len();

        // cells[first][last] covers the atoms from `first` to `last` inclusive.
        let mut cells = vec![vec![Cell::new(); count]; count];
        for first in (0..count).rev() {
            for last in first..count {
                let mut cell = Cell::new();
                if first == last {
                    cell.push((molecule[first], 0));
                }
                for split in first..last {
                    self.combine(&cells[first][split], &cells[split + 1][last], &mut cell);
                }
                self.apply_singles(&mut cell);
                cells[first][last] = cell;
            }
        }
        steps_for(cells.first()?.last()?, start)
    }

    /// Adds to `cell` every symbol that makes something in `left` followed by
    /// something in `right`.
    fn combine(&self, left: &Cell, right: &Cell, cell: &mut Cell) {
        for &(left_symbol, left_steps) in left {
            for pair in &self.pairs[left_symbol] {
                if let Some(right_steps) = steps_for(right, pair.right) {
                    improve(cell, pair.parent, left_steps + right_steps + pair.steps);
                }
            }
        }
    }

    /// Follows one-for-one replacements until none of them helps any more.
    fn apply_singles(&self, cell: &mut Cell) {
        let mut improved = true;
        while improved {
            improved = false;
            for &(parent, child) in &self.singles {
                if let Some(steps) = steps_for(cell, child) {
                    improved |= improve(cell, parent, steps + 1);
                }
            }
        }
    }
}

fn steps_for(cell: &Cell, symbol: Symbol) -> Option<usize> {
    cell.iter()
        .find(|&&(candidate, _)| candidate == symbol)
        .map(|&(_, steps)| steps)
}

/// Records `steps` for `symbol` if it beats what the cell has, and says whether
/// it did.
fn improve(cell: &mut Cell, symbol: Symbol, steps: usize) -> bool {
    match cell.iter_mut().find(|(candidate, _)| *candidate == symbol) {
        Some((_, best)) if *best <= steps => false,
        Some((_, best)) => {
            *best = steps;
            true
        }
        None => {
            cell.push((symbol, steps));
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        for (file, expected) in [("19-test.txt", "4"), ("19-2-test.txt", "7")] {
            let Some(input) = crate::example(file) else {
                return;
            };
            assert_eq!(part1(&input).as_deref(), Some(expected), "{file}");
        }
    }

    #[test]
    fn part2_examples() {
        for (file, expected) in [("19-3-test.txt", "3"), ("19-4-test.txt", "6")] {
            let Some(input) = crate::example(file) else {
                return;
            };
            assert_eq!(part2(&input).as_deref(), Some(expected), "{file}");
        }
    }

    #[test]
    fn takes_the_shortest_route() {
        // Three steps through Q and R, or one directly.
        let input = "e => Q\nQ => R\nR => AlBC\ne => AlBC\n\nAlBC\n";
        assert_eq!(part2(input).as_deref(), Some("1"));
        assert_eq!(part2("e => A\n\nB\n"), None);
    }
}
