use std::{
    env,
    path::Path,
    process::{Command, ExitCode},
};

fn run(program: &str, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("{program}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{program} {} failed ({})\n{}{}",
            args.join(" "),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(output.stdout)
}

fn dirty() -> Result<bool, String> {
    Ok(!run("git", &["status", "--porcelain", "--untracked-files=no"])?.is_empty())
}

fn check() -> Result<(), String> {
    run("cargo", &["fmt", "--all"])?;
    run("cargo", &["fmt", "--all", "--", "--check"])?;
    run(
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run(
        "cargo",
        &["test", "--workspace", "--all-features", "--locked"],
    )?;
    run(
        "cargo",
        &[
            "test",
            "--workspace",
            "--all-features",
            "--release",
            "--locked",
        ],
    )?;
    run(
        "cargo",
        &["test", "--workspace", "--no-default-features", "--locked"],
    )?;
    run("cargo", &["test", "--locked"])?;
    run(
        "cargo",
        &[
            "doc",
            "--workspace",
            "--all-features",
            "--no-deps",
            "--locked",
        ],
    )?;
    run(
        "cargo",
        &[
            "run",
            "--locked",
            "--package",
            "cli_dual_grid_demo",
            "--",
            "--seed",
            "42",
        ],
    )?;
    run("git", &["diff", "--check"])?;
    Ok(())
}

fn quick_bench() -> Result<(), String> {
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

// Keep reference measurements on a single, stable full-suite configuration.
fn statistical_bench(args: &[String]) -> Result<(), String> {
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
    let target = Path::new("target").join("grid-statistical");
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
    let marker = target.join("reference-v1.complete");
    let pending = target.join("reference-v1.pending");
    if mode == "baseline" {
        std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        if marker.exists() {
            return Err("Reference already exists. Archive the benchmark directory before creating a new reference.".into());
        }
        // Exclusive creation also rejects interrupted or concurrent baseline runs.
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&pending)
            .map_err(|e| format!("Cannot reserve baseline: {e}"))?;
        command.args(["--save-baseline", "reference-v1"]);
    } else if mode == "compare" {
        if !marker.is_file() || pending.exists() {
            return Err(
                "No completed reference-v1 baseline. Run cargo xtask bench baseline first.".into(),
            );
        }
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
        std::fs::rename(pending, marker).map_err(|e| e.to_string())?;
    }
    Ok(())
}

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
        [task, rest @ ..] if task == "bench" => statistical_bench(rest)?,
        [task] if task == "sync" => {
            if dirty()? {
                return Err(
                    "Tracked working tree is not clean. Commit or stash changes first.".into(),
                );
            }
            run("git", &["symbolic-ref", "--quiet", "HEAD"])?;
            run("git", &["pull", "--ff-only"])?;
            check()?;
            if dirty()? {
                run("git", &["add", "-u"])?;
                run(
                    "git",
                    &["commit", "-m", "style: apply workspace Rust formatting"],
                )?;
            }
            run("git", &["push"])?;
            println!("All checks passed. Repository synchronized.");
        }
        _ => {
            return Err(
                "Usage: cargo xtask <check|sync|bench [quick|fast|standard|full|filter|baseline|compare]>".into(),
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
