use std::{
    env,
    path::{Path, PathBuf},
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

fn export_benchmarks() -> Result<(), String> {
    let root = env::current_dir().map_err(|e| e.to_string())?;
    // Include legacy locations without moving or deleting any measurements.
    let paths = [
        root.join("target/criterion"),
        root.join("target/grid-statistical"),
        root.join("crates/grid_generation/target/grid-statistical"),
    ];
    let export = root.join("target/benchmark-exports");
    std::fs::create_dir_all(&export).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let destination = export.join(stamp.to_string());
    std::fs::create_dir(&destination).map_err(|e| e.to_string())?;
    let mut count = 0;
    for (source, name) in paths
        .iter()
        .zip(["legacy-full", "profiles", "legacy-relative"])
    {
        if !source.is_dir() {
            continue;
        }
        let archive = destination.join(format!("{name}.zip"));
        let status = Command::new("tar")
            .arg("-a")
            .arg("-c")
            .arg("-f")
            .arg(&archive)
            .arg("-C")
            .arg(source.parent().ok_or("Missing source parent")?)
            .arg(source.file_name().ok_or("Missing source name")?)
            .status()
            .map_err(|e| format!("Archive creation requires tar with ZIP support: {e}"))?;
        if !status.success() {
            return Err(format!("Archive failed: {status}"));
        }
        count += 1;
    }
    if count == 0 {
        return Err("No benchmark measurements found".into());
    }
    println!("Exported {count} archives to {}", destination.display());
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
    let marker = target.join("reference-v1.complete");
    let pending = target.join("reference-v1.pending");
    if mode == "baseline" {
        std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
        if marker.exists()
            || target
                .read_dir()
                .map_err(|e| e.to_string())?
                .next()
                .is_some()
        {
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
        [task, mode] if task == "bench" && mode == "export" => export_benchmarks()?,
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
