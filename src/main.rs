use std::time::Instant;
use clap::{Parser, ValueEnum};
use crate::benchmarks::create_benchmark_state;
use crate::server::{BatchMapping, ServerState};

mod server;
mod benchmarks;

#[derive(ValueEnum, Copy, Clone, Debug)]
enum SolverType {
    #[clap(name = "highs")]
    Highs,
    #[clap(name = "microlp")]
    Microlp,
}

#[derive(Parser)]
struct Opts {
    solver: SolverType,
    benchmark: String,

    #[clap(long)]
    repeats: Option<usize>,
}

fn run(state: &ServerState, solver_type: SolverType) -> BatchMapping {
    match solver_type {
        SolverType::Highs => state.schedule(good_lp::solvers::highs::highs),
        SolverType::Microlp => state.schedule(good_lp::solvers::microlp::microlp),
    }
}

fn main() -> Result<(), String> {
    let opts = Opts::parse();
    let Some(state) = create_benchmark_state(&opts.benchmark) else {
        return Err(format!("Unknown benchmark {}", opts.benchmark));
    };
    if let Some(repeats) = opts.repeats {
        // If repeats are enabled, just print dummy value to avoid compiler optimizing away the loop
        let mut dummy: f64 = 0.0;
        let start = Instant::now();
        for _ in 0..repeats {
            let solution = run(&state, opts.solver);
            dummy += solution.objective;
        }
        let duration = (Instant::now() - start) / repeats as u32;
        println!("Computation took: {:.1} ms", duration.as_secs_f64() * 1000.0);
        println!("{}", dummy);
    } else {
        // If not repeats, run the solver and print the result
        let start = Instant::now();
        let mapping = run(&state, opts.solver);
        println!("Computation took: {:.1} ms", start.elapsed().as_secs_f64() * 1000.0);
        mapping.dump();
    }
    Ok(())
}
