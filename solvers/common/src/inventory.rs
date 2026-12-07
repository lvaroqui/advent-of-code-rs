use std::{
    collections::{BTreeMap, HashMap},
    fmt::Display,
};

use crate::{DaySolver, DaySolverImpl, Part};

pub use inventory::submit;

type DaySolverBuilder = fn() -> DaySolverImpl;
pub struct RegisteredSolver {
    pub year: u16,
    pub day: u8,
    pub constructor: DaySolverBuilder,
    pub label: Option<&'static str>,
}

inventory::collect!(RegisteredSolver);

/// Registers a solver for the day of the current crate, with an optional label:
/// `register_solver!(Solver)` or `register_solver!(SolverPetgraph, "petgraph")`.
#[macro_export]
macro_rules! register_solver {
    ($constructor:expr) => {
        $crate::register_solver!(@impl $constructor, None);
    };
    ($constructor:expr, $label:literal) => {
        $crate::register_solver!(@impl $constructor, Some($label));
    };
    (@impl $constructor:expr, $label:expr) => {
        $crate::inventory::submit! {
            $crate::inventory::RegisteredSolver {
                year: $crate::inventory::year_and_day(env!("CARGO_PKG_NAME")).0,
                day: $crate::inventory::year_and_day(env!("CARGO_PKG_NAME")).1,
                constructor: || ($constructor).to_day_solver_impl(),
                label: $label,
            }
        }
    };
}

pub use register_solver;

pub struct Example {
    pub part: Part,
    pub input: &'static str,
    pub expected: &'static (dyn Display + Sync),
}

/// Holds the examples of one `register_examples!` call, in source order.
pub struct RegisteredExamples {
    pub year: u16,
    pub day: u8,
    pub examples: &'static [Example],
}

inventory::collect!(RegisteredExamples);

/// Registers the puzzle examples of the day of the current crate, with their expected answers.
/// A part can have several examples.
///
/// ```ignore
/// register_examples!(
///     part_1: EXAMPLE => 11,
///     part_2: include_str!("../example_2.txt") => "4,6,3",
/// );
/// ```
#[macro_export]
macro_rules! register_examples {
    (@part part_1) => { $crate::Part::One };
    (@part part_2) => { $crate::Part::Two };
    ($($part:ident: $input:expr => $expected:expr),* $(,)?) => {
        $crate::inventory::submit! {
            $crate::inventory::RegisteredExamples {
                year: $crate::inventory::year_and_day(env!("CARGO_PKG_NAME")).0,
                day: $crate::inventory::year_and_day(env!("CARGO_PKG_NAME")).1,
                examples: &[$(
                    $crate::inventory::Example {
                        part: $crate::register_examples!(@part $part),
                        input: $input,
                        expected: &$expected,
                    },
                )*],
            }
        }
    };
}

pub use register_examples;

/// Returns the examples registered for this part of the day.
pub fn examples(year: u16, day: u8, part: Part) -> impl Iterator<Item = &'static Example> {
    inventory::iter::<RegisteredExamples>
        .into_iter()
        .filter(move |r| r.year == year && r.day == day)
        .flat_map(|r| r.examples)
        .filter(move |e| e.part == part)
}

const CRATE_NAME_ERROR: &str = "day crate names must look like `year2024_day07`";

/// Reads the year and the day from a day crate name like `year2024_day07`.
///
/// Runs at compile time, so a bad crate name fails the build.
#[doc(hidden)]
pub const fn year_and_day(crate_name: &str) -> (u16, u8) {
    let bytes = crate_name.as_bytes();
    let i = skip_prefix(bytes, 0, b"year");
    let (year, i) = parse_number(bytes, i);
    let i = skip_prefix(bytes, i, b"_day");
    let (day, i) = parse_number(bytes, i);
    if i != bytes.len() || year > u16::MAX as u32 || day > u8::MAX as u32 {
        panic!("{}", CRATE_NAME_ERROR);
    }
    (year as u16, day as u8)
}

const fn skip_prefix(bytes: &[u8], start: usize, prefix: &[u8]) -> usize {
    let mut i = 0;
    while i < prefix.len() {
        if start + i >= bytes.len() || bytes[start + i] != prefix[i] {
            panic!("{}", CRATE_NAME_ERROR);
        }
        i += 1;
    }
    start + prefix.len()
}

const fn parse_number(bytes: &[u8], start: usize) -> (u32, usize) {
    let mut i = start;
    let mut number = 0u32;
    while i < bytes.len() && bytes[i].is_ascii_digit() && i - start < 9 {
        number = number * 10 + (bytes[i] - b'0') as u32;
        i += 1;
    }
    if i == start {
        panic!("{}", CRATE_NAME_ERROR);
    }
    (number, i)
}

type YearSolverMap = BTreeMap<u16, DaySolverMap>;

#[derive(Debug, Default)]
struct DaySolvers {
    default: Option<DaySolverBuilder>,
    labeled: HashMap<&'static str, DaySolverBuilder>,
}

type DaySolverMap = BTreeMap<u8, DaySolvers>;

pub struct Solvers {
    years: YearSolverMap,
}

#[derive(Debug, Clone, Copy)]
pub enum LabelQuery<'a> {
    DefaultOnly,
    Labeled(&'a [&'a str]),
    All,
}

impl Solvers {
    pub fn new() -> Result<Self, String> {
        let mut years = BTreeMap::new();
        for solver in inventory::iter::<RegisteredSolver> {
            let year = years.entry(solver.year).or_insert_with(BTreeMap::new);
            let day = year.entry(solver.day).or_insert_with(DaySolvers::default);

            match solver.label {
                Some(label) => {
                    if label == "all" {
                        return Err(format!(
                            "Forbidden label for year {} day {}: `{}`",
                            solver.year, solver.day, label
                        ));
                    }

                    if day.labeled.insert(label, solver.constructor).is_some() {
                        return Err(format!(
                            "Attempted to register two solvers for year {} day {} with label `{}`",
                            solver.year, solver.day, label
                        ));
                    }
                }
                None => {
                    if day.default.is_some() {
                        return Err(format!(
                            "Attempted to register two default solvers for year {} day {}",
                            solver.year, solver.day
                        ));
                    }

                    day.default = Some(solver.constructor);
                }
            }

            if true {};
        }

        Ok(Solvers { years })
    }

    pub fn query<'a>(
        &'a self,
        years_query: Option<&'a [u16]>,
        days_query: Option<&'a [u8]>,
        label_query: LabelQuery<'a>,
    ) -> impl Iterator<Item = DaySolver> + 'a {
        self.years
            .iter()
            .filter(move |(year, _)| years_query.map(|y| y.contains(year)).unwrap_or(true))
            .flat_map(move |(year, days)| {
                let year = *year;
                days.iter()
                    .filter(move |(day, _)| days_query.map(|d| d.contains(day)).unwrap_or(true))
                    .flat_map(move |(day, solvers)| {
                        let day = *day;
                        match label_query {
                            LabelQuery::DefaultOnly => {
                                if let Some(default) = solvers.default {
                                    vec![(None, default())]
                                } else {
                                    vec![]
                                }
                            }
                            LabelQuery::Labeled(labels) => solvers
                                .labeled
                                .iter()
                                .filter(|(label, _)| labels.contains(label))
                                .map(|(label, c)| (Some(*label), c()))
                                .collect::<Vec<_>>(),

                            LabelQuery::All => solvers
                                .default
                                .as_ref()
                                .map(|c| (None, c()))
                                .into_iter()
                                .chain(solvers.labeled.iter().map(|(label, c)| (Some(*label), c())))
                                .collect::<Vec<_>>(),
                        }
                        .into_iter()
                        .map(move |(label, implementation)| DaySolver {
                            day,
                            year,
                            label,
                            implementation,
                        })
                    })
            })
    }
}
