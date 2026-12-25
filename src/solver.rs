use std::time::{Duration, Instant};

pub trait Solver {
    fn get_row_count(&self) -> usize;
    fn get_labels(&self, row: usize) -> Vec<String>;
    fn execute(&self, row: usize) -> ExecutionResult;
}

pub struct ExecutionResult {
    pub solution: String,
    pub duration: Duration,
}

pub trait RunTimed<Input>: Sync {
    fn run_timed(&self, input: Input) -> ExecutionResult;
}

impl<F, Input, T> RunTimed<Input> for F
where
    F: Fn(Input) -> T + Sync,
    T: ToString,
{
    fn run_timed(&self, input: Input) -> ExecutionResult {
        let start = Instant::now();
        let answer = (self)(input);
        let duration = start.elapsed();

        ExecutionResult {
            solution: answer.to_string(),
            duration,
        }
    }
}

pub type SolverFn<Input> = &'static dyn for<'a> RunTimed<&'a Input>;
