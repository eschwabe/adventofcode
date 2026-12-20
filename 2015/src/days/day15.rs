//! Day 15: Science for Hungry People
//!
//! Try every way to split the teaspoons between the ingredients. The last
//! ingredient always takes what is left, so four of them need only about
//! 177,000 recipes.

const TEASPOONS: i64 = 100;

/// Capacity, durability, flavor, texture and calories, in input order.
type Properties = [i64; 5];

pub fn part1(input: &str) -> Option<String> {
    let best = best_score(&parse(input)?, TEASPOONS, [0; 5])?;
    Some(best.to_string())
}

pub fn part2(_input: &str) -> Option<String> {
    None
}

fn parse(input: &str) -> Option<Vec<Properties>> {
    input.lines().map(parse_ingredient).collect()
}

fn parse_ingredient(line: &str) -> Option<Properties> {
    let (_name, properties) = line.split_once(':')?;
    let values: Option<Vec<i64>> = properties
        .split(',')
        .map(|property| property.split_whitespace().last()?.parse().ok())
        .collect();
    values?.try_into().ok()
}

/// Best score from adding exactly `teaspoons` of `ingredients` to a cookie
/// that already has `totals`, or `None` if there are no ingredients.
fn best_score(ingredients: &[Properties], teaspoons: i64, totals: Properties) -> Option<i64> {
    let (ingredient, rest) = ingredients.split_first()?;
    if rest.is_empty() {
        return Some(score(&add(totals, ingredient, teaspoons)));
    }
    (0..=teaspoons)
        .filter_map(|amount| best_score(rest, teaspoons - amount, add(totals, ingredient, amount)))
        .max()
}

fn add(totals: Properties, ingredient: &Properties, amount: i64) -> Properties {
    std::array::from_fn(|i| totals[i] + amount * ingredient[i])
}

/// Product of everything except calories, counting negative totals as zero.
fn score([scored @ .., _calories]: &Properties) -> i64 {
    scored.iter().map(|&total| total.max(0)).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let Some(input) = crate::example("15-test.txt") else {
            return;
        };
        assert_eq!(part1(&input).as_deref(), Some("62842880"));
    }
}
