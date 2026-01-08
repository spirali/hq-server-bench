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

    if let Some(repeats) = opts.repeats {
        // If repeats are enabled, just print dummy value to avoid compiler optimizing away the loop
        // let mut dummy: f64 = 0.0;
        // for _ in 0..repeats {
        //     let solution = run_solver(&state, opts.solver);
        //     if let Some(solution) = solution {
        //         dummy += solution.objective;
        //     }
        // }
        // println!("dummy {}", dummy);
    } else {
        // If not repeats, run the solver and print the result
        let Some(state) = create_benchmark_state(&opts.benchmark) else {
            return Err(format!("Unknown benchmark {}", opts.benchmark));
        };
        let mapping = run(&state, opts.solver);
        mapping.dump();
    }
    Ok(())
}
