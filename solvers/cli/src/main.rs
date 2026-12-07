use std::{
    io::{Read, Write},
    panic::{self, AssertUnwindSafe},
    path::PathBuf,
    time::{Duration, Instant},
};

use anyhow::{bail, Context};
use clap::Parser;
use comfy_table::{modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, Table};
use common::{
    inventory::{self, LabelQuery},
    DaySolver, Part, UnimplementedSolver,
};
#[allow(unused_imports)]
use common::{DaySolverImpl, DualDaySolver, MonoDaySolver};
use maybe_shared::MaybeShared;
use reqwest::blocking::Client;

mod maybe_shared;
mod scaffold_solver;

extern crate imports;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long, num_args = 1.., value_delimiter = ',')]
    label: Option<Vec<String>>,

    /// Check the solvers against the puzzle examples, instead of solving the real input
    #[arg(short, long)]
    test: bool,

    /// Year to solve
    #[arg(short, long, value_parser = clap::value_parser!(u16), num_args = 1.., value_delimiter = ',')]
    year: Option<Vec<u16>>,

    /// Day to solve
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(0..=24), num_args = 1.., value_delimiter = ',')]
    day: Option<Vec<u8>>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let solvers = common::inventory::Solvers::new().map_err(anyhow::Error::msg)?;

    let labels = args
        .label
        .as_ref()
        .map(|v| v.iter().map(|l| l.as_str()).collect::<Vec<_>>());
    let label_query = match labels.as_deref() {
        Some(s) if s.contains(&"all") => LabelQuery::All,
        Some(s) => LabelQuery::Labeled(s),
        None => LabelQuery::DefaultOnly,
    };

    let mut solvers: Vec<_> = solvers
        .query(args.year.as_deref(), args.day.as_deref(), label_query)
        .collect();

    if solvers.is_empty() {
        if let (Some([year]), Some([day]), None) =
            (args.year.as_deref(), args.day.as_deref(), args.label)
        {
            scaffold_solver::scaffold_solver(*year, *day)?;
            solvers.push(DaySolver {
                year: *year,
                day: *day,
                label: None,
                implementation: UnimplementedSolver.to_day_solver_impl(),
            });
        } else {
            bail!("No matching solver found!")
        }
    }

    let results = solvers
        .into_iter()
        .map(|solver| solve(&solver, args.test))
        .collect::<Result<Vec<_>, _>>()?;

    let total_time = results
        .iter()
        .map(|r| match r.stats {
            MaybeShared::Shared(a) => a,
            MaybeShared::Separate(a, b) => a + b,
        })
        .sum::<Duration>();

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_header(vec![
            "Year",
            "Day",
            "Label",
            "First Part",
            "Second Part",
            "Statistics",
        ])
        .add_rows(results.iter().map(|result| {
            [
                result.year.to_string(),
                result.day.to_string(),
                match &result.label {
                    Some(label) => label.to_string(),
                    None => "-".to_string(),
                },
                result.part_1.to_string(),
                result.part_2.to_string(),
                match result.stats {
                    MaybeShared::Shared(stats) => format!("{:?}", stats),
                    MaybeShared::Separate(stats_1, stats_2) => {
                        format!("{:?} ({:?} + {:?})", stats_1 + stats_2, stats_1, stats_2)
                    }
                },
            ]
        }))
        .add_row_if(
            |_, _| results.len() > 1,
            vec!["", "", "", "", "", &format!("{:?}", total_time)],
        );

    println!("{table}");

    let failed = results.iter().map(|r| r.failed).sum::<usize>();
    if failed > 0 {
        bail!("{failed} example(s) failed");
    }

    Ok(())
}

fn solve(solver: &DaySolver, test: bool) -> anyhow::Result<DayResult> {
    if test {
        return Ok(check_examples(solver));
    }

    let input = get_input(solver.year, solver.day)?;
    let input = input.trim_end();
    let (part_1, part_2, stats) = match &solver.implementation {
        DaySolverImpl::Mono(s) => {
            let ((part_1, part_2), stats) = instrument(|| s.solve(input));
            (part_1, part_2, MaybeShared::Shared(stats))
        }
        DaySolverImpl::Dual(s) => {
            let (part_1, stats_1) = instrument(|| s.solve_1(input));
            let (part_2, stats_2) = instrument(|| s.solve_2(input));

            (part_1, part_2, MaybeShared::Separate(stats_1, stats_2))
        }
    };

    Ok(DayResult {
        day: solver.day,
        year: solver.year,
        label: solver.label,
        part_1: part_1.to_string(),
        part_2: part_2.to_string(),
        failed: 0,
        stats,
    })
}

/// Runs the solver on the examples of its day, and compares its answers with the expected ones.
fn check_examples(solver: &DaySolver) -> DayResult {
    let (part_1, stats_1, failed_1) = check_part(solver, Part::One);
    let (part_2, stats_2, failed_2) = check_part(solver, Part::Two);

    DayResult {
        day: solver.day,
        year: solver.year,
        label: solver.label,
        part_1,
        part_2,
        failed: failed_1 + failed_2,
        stats: MaybeShared::Separate(stats_1, stats_2),
    }
}

/// Checks the examples of one part.
/// Returns one line per example, the total solving time, and the number of failed examples.
fn check_part(solver: &DaySolver, part: Part) -> (String, Duration, usize) {
    let mut lines = Vec::new();
    let mut total = Duration::ZERO;
    let mut failed = 0;

    for example in inventory::examples(solver.year, solver.day, part) {
        let input = example.input.trim_end();
        let (answer, duration) = instrument(|| {
            panic::catch_unwind(AssertUnwindSafe(|| {
                solver.implementation.solve_part(part, input)
            }))
        });
        total += duration;

        let expected = example.expected.to_string();
        lines.push(match answer.map(|a| a.resolved()) {
            Ok(Some(answer)) if answer == expected => format!("✅ {answer}"),
            Ok(answer) => {
                failed += 1;
                let answer = answer.as_deref().unwrap_or("Unresolved");
                format!("❌ {answer} (expected {expected})")
            }
            Err(_) => {
                failed += 1;
                format!("❌ panicked (expected {expected})")
            }
        });
    }

    if lines.is_empty() {
        lines.push("no example".to_string());
    }

    (lines.join("\n"), total, failed)
}

/// Reads the puzzle input, and downloads it from the AoC website on first use.
fn get_input(year: u16, day: u8) -> anyhow::Result<String> {
    let mut path = PathBuf::from("inputs").join(year.to_string());
    std::fs::create_dir_all(&path)?;
    path.push(day.to_string());

    if !path.exists() {
        let client = Client::new();
        let session_key = std::fs::read_to_string("session-key")
            .with_context(|| "could not open `session-key` file")?;
        let mut req = client
            .get(format!(
                "https://adventofcode.com/{}/day/{}/input",
                year, day
            ))
            .header("Cookie", format!("session={}", session_key))
            .send()?
            .error_for_status()
            .with_context(|| format!("could not download input for year {year} day {day}"))?;

        let mut f = std::fs::File::create(&path)?;
        let mut buf = [0; 4096];
        while let Ok(w) = req.read(&mut buf) {
            if w == 0 {
                break;
            }
            f.write_all(&buf[0..w])?;
        }
    }

    Ok(std::fs::read_to_string(path)?)
}

struct DayResult {
    year: u16,
    day: u8,
    label: Option<&'static str>,
    /// Answer of each part, or the result of each example in test mode.
    part_1: String,
    part_2: String,
    /// Number of failed examples in test mode.
    failed: usize,
    stats: MaybeShared<Duration>,
}

fn instrument<T>(f: impl FnOnce() -> T) -> (T, Duration) {
    let n = Instant::now();
    let res = f();
    let duration = n.elapsed();

    (res, duration)
}
