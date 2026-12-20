//! Day 12: JSAbacusFramework.io
//!
//! Parse the JSON into a tree with a small recursive descent parser, then sum
//! the numbers recursively. Part 2 prunes any object that directly holds "red".

pub fn part1(input: &str) -> Option<String> {
    Some(sum(&parse(input)?, None).to_string())
}

pub fn part2(input: &str) -> Option<String> {
    Some(sum(&parse(input)?, Some("red")).to_string())
}

enum Json<'a> {
    Number(i64),
    Text(&'a str),
    Array(Vec<Json<'a>>),
    /// Only the values: the keys never affect the answer.
    Object(Vec<Json<'a>>),
}

/// Sum of all numbers, leaving out objects that have `ignored` as a property value.
fn sum(json: &Json, ignored: Option<&str>) -> i64 {
    let is_ignored = |value: &Json| matches!(value, Json::Text(text) if Some(*text) == ignored);
    match json {
        Json::Number(n) => *n,
        Json::Text(_) => 0,
        Json::Object(values) if values.iter().any(is_ignored) => 0,
        Json::Array(items) | Json::Object(items) => {
            items.iter().map(|item| sum(item, ignored)).sum()
        }
    }
}

/// Parse a whole document.
///
/// Covers only the JSON the puzzle uses: integers, strings, arrays and objects.
/// It relies on there being no whitespace between tokens and no escapes in
/// strings, which the puzzle doesn't promise; anything else gives `None`.
fn parse(input: &str) -> Option<Json<'_>> {
    let (json, rest) = parse_value(input.trim_end())?;
    rest.is_empty().then_some(json)
}

// Each parser below returns what it read and the text that follows it.

fn parse_value(text: &str) -> Option<(Json<'_>, &str)> {
    match text.chars().next()? {
        '[' => {
            let (items, rest) = parse_list(&text[1..], ']', parse_value)?;
            Some((Json::Array(items), rest))
        }
        '{' => {
            let (values, rest) = parse_list(&text[1..], '}', parse_member)?;
            Some((Json::Object(values), rest))
        }
        '"' => {
            let (string, rest) = parse_string(text)?;
            Some((Json::Text(string), rest))
        }
        _ => {
            let end = text
                .find(|c: char| c != '-' && !c.is_ascii_digit())
                .unwrap_or(text.len());
            let (number, rest) = text.split_at(end);
            Some((Json::Number(number.parse().ok()?), rest))
        }
    }
}

/// Comma-separated items up to `close`; the opening bracket is already consumed.
fn parse_list(
    mut text: &str,
    close: char,
    parse_item: fn(&str) -> Option<(Json<'_>, &str)>,
) -> Option<(Vec<Json<'_>>, &str)> {
    let mut items = Vec::new();
    if let Some(rest) = text.strip_prefix(close) {
        return Some((items, rest));
    }
    loop {
        let (item, rest) = parse_item(text)?;
        items.push(item);
        if let Some(rest) = rest.strip_prefix(close) {
            return Some((items, rest));
        }
        text = rest.strip_prefix(',')?;
    }
}

/// The value of a `"key":value` pair.
fn parse_member(text: &str) -> Option<(Json<'_>, &str)> {
    let (_, rest) = parse_string(text)?;
    parse_value(rest.strip_prefix(':')?)
}

fn parse_string(text: &str) -> Option<(&str, &str)> {
    let (string, rest) = text.strip_prefix('"')?.split_once('"')?;
    (!string.contains('\\')).then_some((string, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each line of the example file is an input and its expected answer.
    fn check_examples(name: &str, solve: fn(&str) -> Option<String>) {
        let Some(examples) = crate::example(name) else {
            return;
        };
        for line in examples.lines() {
            let (input, expected) = line.split_once(' ').expect("input and expected answer");
            assert_eq!(solve(input).as_deref(), Some(expected), "input {input}");
        }
    }

    #[test]
    fn part1_examples() {
        check_examples("12-test.txt", part1);
    }

    #[test]
    fn part2_examples() {
        check_examples("12-2-test.txt", part2);
    }
}
