use std::fmt::Display;

pub mod inventory;
pub mod macros;
pub mod map;
pub mod math_helper;
pub mod prelude;

#[derive(Default)]
pub struct PartResult(Option<Box<dyn Display>>);

impl Display for PartResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            Some(r) => write!(f, "{}", r),
            None => write!(f, "Unresolved"),
        }
    }
}

impl PartResult {
    pub fn new(val: impl Display) -> Self {
        Self(Some(Box::new(val.to_string())))
    }

    pub fn resolved(&self) -> Option<String> {
        self.0.as_ref().map(|val| val.to_string())
    }
}

pub trait DualDaySolver
where
    Self: 'static,
{
    #[allow(unused_variables)]
    fn solve_1(&self, input: &str) -> PartResult {
        let _ = input;
        PartResult::default()
    }

    #[allow(unused_variables)]
    fn solve_2(&self, input: &str) -> PartResult {
        PartResult::default()
    }

    fn to_day_solver_impl(self) -> DaySolverImpl
    where
        Self: Sized,
    {
        DaySolverImpl::Dual(Box::new(self))
    }
}

pub trait MonoDaySolver
where
    Self: 'static,
{
    #[allow(unused_variables)]
    fn solve(&self, input: &str) -> (PartResult, PartResult) {
        (PartResult::default(), PartResult::default())
    }

    fn to_day_solver_impl(self) -> DaySolverImpl
    where
        Self: Sized,
    {
        DaySolverImpl::Mono(Box::new(self))
    }
}

pub struct DaySolver {
    pub year: u16,
    pub day: u8,
    pub label: Option<&'static str>,
    pub implementation: DaySolverImpl,
}

pub enum DaySolverImpl {
    Mono(Box<dyn MonoDaySolver>),
    Dual(Box<dyn DualDaySolver>),
}

impl DaySolverImpl {
    /// Solves one part. A mono solver solves both parts and drops the other one.
    pub fn solve_part(&self, part: Part, input: &str) -> PartResult {
        match (self, part) {
            (DaySolverImpl::Mono(s), Part::One) => s.solve(input).0,
            (DaySolverImpl::Mono(s), Part::Two) => s.solve(input).1,
            (DaySolverImpl::Dual(s), Part::One) => s.solve_1(input),
            (DaySolverImpl::Dual(s), Part::Two) => s.solve_2(input),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    One,
    Two,
}

pub struct UnimplementedSolver;

impl MonoDaySolver for UnimplementedSolver {
    fn solve(&self, _input: &str) -> (PartResult, PartResult) {
        (PartResult::default(), PartResult::default())
    }
}
