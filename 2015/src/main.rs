use std::process::ExitCode;
use std::time::Instant;

use advent::days::DAYS;
use advent::input_path;

const USAGE: &str = "Usage: advent <day> <part> [input_file]\n       advent verify";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args[..] {
        ["verify"] => verify(),
        [day, part] => run(day, part, None),
        [day, part, file] => run(day, part, Some(file)),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run(day: &str, part: &str, file: Option<&str>) -> Result<(), String> {
    let day: usize = day.parse().map_err(|_| USAGE.to_string())?;
    let parts = day
        .checked_sub(1)
        .and_then(|index| DAYS.get(index))
        .ok_or_else(|| format!("Day {day} not implemented yet"))?;
    let index = match part {
        "1" => 0,
        "2" => 1,
        _ => return Err(USAGE.to_string()),
    };
    let solve = parts
        .get(index)
        .ok_or_else(|| format!("Day {day} has no part {part} to solve"))?;
    let path = file.map_or_else(|| input_path(&format!("{day}.txt")), Into::into);
    let input =
        std::fs::read_to_string(&path).map_err(|e| format!("Error: {}: {e}", path.display()))?;
    let answer = solve(&input).ok_or_else(|| format!("Day {day} Part {part}: not solved yet"))?;
    println!("Day {day} Part {part}: {answer}");
    Ok(())
}

/// Run every day against its real input and compare with the accepted answers.
/// Fails on any wrong or missing result.
fn verify() -> Result<(), String> {
    let mut problems = 0;
    for (index, parts) in DAYS.iter().enumerate() {
        let day = index + 1;
        let input = std::fs::read_to_string(input_path(&format!("{day}.txt")));
        let answers =
            std::fs::read_to_string(input_path(&format!("{day}-answers.txt"))).unwrap_or_default();
        for (index, solve) in parts.iter().enumerate() {
            let part = index + 1;
            let start = Instant::now();
            let actual = input.as_ref().ok().and_then(|text| solve(text));
            let elapsed = start.elapsed();
            let expected = answers.lines().nth(index).filter(|line| !line.is_empty());
            let status = match (&actual, expected) {
                (Some(a), Some(e)) if a == e => "pass".to_string(),
                (Some(a), Some(e)) => format!("FAIL: got {a}, expected {e}"),
                (Some(a), None) => format!("MISSING accepted answer (got {a})"),
                (None, _) if input.is_err() => "MISSING input".to_string(),
                (None, _) => "MISSING solution".to_string(),
            };
            if status != "pass" {
                problems += 1;
            }
            println!("Day {day:>2} Part {part}: {status} [{elapsed:.1?}]");
        }
    }
    match problems {
        0 => Ok(()),
        n => Err(format!("{n} part(s) not verified")),
    }
}
