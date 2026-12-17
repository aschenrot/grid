use crate::{baseline, process::run};
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) fn quick_bench() -> Result<(), String> {
    let output = run(
        "cargo",
        &[
            "bench",
            "--locked",
            "-p",
            "grid_generation",
            "--bench",
            "workspace",
            "--",
            "--measure",
        ],
    )?;
    print!("{}", String::from_utf8_lossy(&output));
    Ok(())
}

fn benchmark_home(root: &Path, mode: &str) -> Result<PathBuf, String> {
    if !root.is_absolute() {
        return Err("Benchmark workspace path must be absolute".into());
    }
    let profile = match mode {
        "fast" | "filter" => "fast",
        "standard" => "standard",
        "full" | "criterion" => "full",
        "baseline" | "compare" | "reference" => "reference",
        _ => return Err("Unknown benchmark profile".into()),
    };
    Ok(root.join("target").join("grid-statistical").join(profile))
}

// Keep reference measurements on a single, stable full-suite configuration.
pub(crate) fn statistical_bench(args: &[String]) -> Result<(), String> {
    let (mode, filter) =
        match args {
            [mode] => (mode.as_str(), None),
            [mode, filter]
                if matches!(
                    mode.as_str(),
                    "fast" | "standard" | "full" | "criterion" | "filter"
                ) =>
            {
                (mode.as_str(), Some(filter.as_str()))
            }
            _ => return Err(
                "Usage: cargo xtask bench <fast|standard|full|filter|baseline|compare> [filter]"
                    .into(),
            ),
        };
    let mut command = Command::new("cargo");
    command.args([
        "bench",
        "--locked",
        "-p",
        "grid_generation",
        "--bench",
        "statistical",
        "--",
    ]);
    // Explicit target directory makes the baseline guard and Criterion agree.
    let target = benchmark_home(&env::current_dir().map_err(|e| e.to_string())?, mode)?;
    println!("Criterion output: {}", target.display());
    command.env("CRITERION_HOME", &target);
    match mode {
        "fast" | "filter" => {
            command.args([
                "--warm-up-time",
                "0.2",
                "--measurement-time",
                "0.5",
                "--sample-size",
                "10",
                "--noplot",
            ]);
            command.env("GRID_BENCH_FAST", "1");
        }
        "standard" => {
            command.args([
                "--warm-up-time",
                "1",
                "--measurement-time",
                "2",
                "--sample-size",
                "30",
                "--noplot",
            ]);
            command.env_remove("GRID_BENCH_FAST");
        }
        "full" | "criterion" | "baseline" | "compare" => {
            command.args([
                "--warm-up-time",
                "3",
                "--measurement-time",
                "5",
                "--sample-size",
                "100",
            ]);
            command.env_remove("GRID_BENCH_FAST");
        }
        _ => return Err("Unknown benchmark profile".into()),
    }
    if mode == "baseline" {
        baseline::reserve(&target)?;
        command.args(["--save-baseline", "reference-v1"]);
    } else if mode == "compare" {
        baseline::require_complete(&target)?;
        command.args(["--baseline", "reference-v1"]);
    } else {
        command.args(["--save-baseline", "exploratory"]);
    }
    if let Some(filter) = filter {
        command.arg(filter);
    } else if mode == "filter" {
        return Err("Specify a filter, for example: cargo xtask bench filter topology".into());
    }
    let status = command.status().map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!("Criterion failed: {status}"));
    }
    if mode == "baseline" {
        baseline::complete(&target)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn benchmark_paths_are_absolute_and_isolated() {
        let root = env::current_dir().unwrap();
        let fast = benchmark_home(&root, "fast").unwrap();
        assert!(fast.is_absolute());
        assert_eq!(fast, root.join("target/grid-statistical/fast"));
        assert_eq!(fast, benchmark_home(&root, "filter").unwrap());
        assert_ne!(fast, benchmark_home(&root, "standard").unwrap());
        assert_ne!(fast, benchmark_home(&root, "full").unwrap());
        assert_ne!(fast, benchmark_home(&root, "baseline").unwrap());
        assert_eq!(
            benchmark_home(&root, "baseline"),
            benchmark_home(&root, "compare")
        );
        assert!(benchmark_home(Path::new("relative"), "fast").is_err());
        assert!(benchmark_home(&root, "../escape").is_err());
    }
}
