mod baseline;
mod benchmark;
mod export;
mod process;
mod sync;
mod validation;

use benchmark::{quick_bench, statistical_bench};
use export::export_benchmarks;
use std::{env, path::Path, process::ExitCode};
use validation::check;

fn execute() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("missing workspace root")?;
    env::set_current_dir(root).map_err(|error| error.to_string())?;
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [task] if task == "check" => {
            check()?;
            println!("All checks passed.");
        }
        [task] if task == "bench" => {
            quick_bench()?;
        }
        [task, mode] if task == "bench" && mode == "quick" => {
            quick_bench()?;
        }
        [task, mode] if task == "bench" && mode == "export" => export_benchmarks()?,
        [task, rest @ ..] if task == "bench" => statistical_bench(rest)?,
        [task] if task == "sync" => sync::sync()?,
        _ => {
            return Err(
                "Usage: cargo xtask <check|sync|bench [quick|fast|standard|full|filter|baseline|compare|export]>".into(),
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
