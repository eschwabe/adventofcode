//! Day 15: Science for Hungry People
//!
//! Try every way to split the teaspoons between the ingredients. The last
//! ingredient always takes what is left, so four of them need only about
//! 177,000 recipes.

const TEASPOONS: i64 = 100;
const MEAL_CALORIES: i64 = 500;

/// Capacity, durability, flavor, texture and calories, in input order.
type Properties = [i64; 5];

pub fn part1(input: &str) -> Option<String> {
    let best = best_score(&parse(input)?, TEASPOONS, [0; 5], None)?;
    Some(best.to_string())
}

pub fn part2(input: &str) -> Option<String> {
    let best = best_score(&parse(input)?, TEASPOONS, [0; 5], Some(MEAL_CALORIES))?;
    Some(best.to_string())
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
/// that already has `totals`. If `calories` is given, only cookies with exactly
/// that many count. `None` if no cookie qualifies.
fn best_score(
    ingredients: &[Properties],
    teaspoons: i64,
    totals: Properties,
    calories: Option<i64>,
) -> Option<i64> {
    let (ingredient, rest) = ingredients.split_first()?;
    if rest.is_empty() {
        let [scored @ .., total_calories] = add(totals, ingredient, teaspoons);
        let qualifies = calories.is_none_or(|wanted| wanted == total_calories);
        return qualifies.then(|| score(scored));
    }
    (0..=teaspoons)
        .filter_map(|amount| {
            let totals = add(totals, ingredient, amount);
            best_score(rest, teaspoons - amount, totals, calories)
        })
        .max()
}

fn add(totals: Properties, ingredient: &Properties, amount: i64) -> Properties {
    std::array::from_fn(|i| totals[i] + amount * ingredient[i])
}

/// Product of the scored totals, counting negative ones as zero.
fn score(totals: [i64; 4]) -> i64 {
    totals.iter().map(|&total| total.max(0)).product()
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

    #[test]
    fn part2_example() {
        let Some(input) = crate::example("15-test.txt") else {
            return;
        };
        assert_eq!(part2(&input).as_deref(), Some("57600000"));
    }
}
