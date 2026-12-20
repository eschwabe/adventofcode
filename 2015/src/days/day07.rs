//! Day 7: Some Assembly Required
//!
//! Each wire has exactly one source, so a wire's signal can be evaluated
//! recursively from its gate, remembering every signal already worked out.

use std::collections::HashMap;

pub fn part1(input: &str) -> Option<String> {
    let circuit = parse(input)?;
    Some(signal(&circuit, "a")?.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let mut circuit = parse(input)?;
    let first = signal(&circuit, "a")?;
    circuit.insert("b", Gate::Direct(Source::Value(first)));
    Some(signal(&circuit, "a")?.to_string())
}

type Circuit<'a> = HashMap<&'a str, Gate<'a>>;

#[derive(Clone, Copy)]
enum Source<'a> {
    Value(u16),
    Wire(&'a str),
}

#[derive(Clone, Copy)]
enum Gate<'a> {
    Direct(Source<'a>),
    Not(Source<'a>),
    And(Source<'a>, Source<'a>),
    Or(Source<'a>, Source<'a>),
    LeftShift(Source<'a>, u32),
    RightShift(Source<'a>, u32),
}

fn parse(input: &str) -> Option<Circuit<'_>> {
    input
        .lines()
        .map(|line| {
            let (gate, wire) = line.split_once(" -> ")?;
            Some((wire.trim_end(), parse_gate(gate)?))
        })
        .collect()
}

fn parse_gate(text: &str) -> Option<Gate<'_>> {
    let words: Vec<&str> = text.split_whitespace().collect();
    Some(match words[..] {
        [x] => Gate::Direct(parse_source(x)?),
        ["NOT", x] => Gate::Not(parse_source(x)?),
        [x, "AND", y] => Gate::And(parse_source(x)?, parse_source(y)?),
        [x, "OR", y] => Gate::Or(parse_source(x)?, parse_source(y)?),
        [x, "LSHIFT", n] => Gate::LeftShift(parse_source(x)?, parse_shift(n)?),
        [x, "RSHIFT", n] => Gate::RightShift(parse_source(x)?, parse_shift(n)?),
        _ => return None,
    })
}

fn parse_source(word: &str) -> Option<Source<'_>> {
    if word.bytes().all(|b| b.is_ascii_lowercase()) {
        Some(Source::Wire(word))
    } else {
        word.parse().ok().map(Source::Value)
    }
}

/// A shift amount, which must be smaller than the 16-bit signal width.
fn parse_shift(word: &str) -> Option<u32> {
    word.parse().ok().filter(|&n| n < u16::BITS)
}

/// The signal on `wire`, or `None` if it never receives one.
fn signal(circuit: &Circuit, wire: &str) -> Option<u16> {
    evaluate(circuit, wire, &mut HashMap::new())
}

fn evaluate<'a>(
    circuit: &Circuit<'a>,
    wire: &str,
    known: &mut HashMap<&'a str, Option<u16>>,
) -> Option<u16> {
    if let Some(&signal) = known.get(wire) {
        return signal;
    }
    let (&wire, &gate) = circuit.get_key_value(wire)?;
    // No signal while in progress, so a loop of gates yields `None` rather
    // than recursing forever.
    known.insert(wire, None);

    let mut read = |source| match source {
        Source::Value(value) => Some(value),
        Source::Wire(wire) => evaluate(circuit, wire, known),
    };
    let signal = match gate {
        Gate::Direct(x) => read(x)?,
        Gate::Not(x) => !read(x)?,
        Gate::And(x, y) => read(x)? & read(y)?,
        Gate::Or(x, y) => read(x)? | read(y)?,
        Gate::LeftShift(x, n) => read(x)? << n,
        Gate::RightShift(x, n) => read(x)? >> n,
    };
    known.insert(wire, Some(signal));
    Some(signal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_signals() {
        let (Some(input), Some(expected)) =
            (crate::example("7-test.txt"), crate::example("7-2-test.txt"))
        else {
            return;
        };
        let circuit = parse(&input).unwrap();
        for line in expected.lines() {
            let (wire, value) = line.split_once(' ').unwrap();
            assert_eq!(signal(&circuit, wire), value.parse().ok(), "wire {wire}");
        }
    }

    #[test]
    fn part2_feeds_a_back_into_b() {
        let circuit = "5 -> b\nb LSHIFT 1 -> a\n";
        assert_eq!(part1(circuit).as_deref(), Some("10"));
        assert_eq!(part2(circuit).as_deref(), Some("20"));
    }

    #[test]
    fn loops_carry_no_signal() {
        let circuit = parse("NOT b -> a\nNOT a -> b\n").unwrap();
        assert_eq!(signal(&circuit, "a"), None);
    }
}
