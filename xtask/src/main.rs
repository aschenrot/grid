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
        [task, mode]
            if task == "bench" && matches!(mode.as_str(), "criterion" | "baseline" | "compare") =>
        {
            if !Path::new("crates/grid_generation/benches/statistical.rs").is_file() {
                return Err("Criterion is not activated; see tools/criterion/README.md".into());
            }
            let mut args = vec![
                "bench",
                "--locked",
                "-p",
                "grid_generation",
                "--bench",
                "statistical",
                "--",
            ];
            match mode.as_str() {
                "baseline" => args.extend(["--save-baseline", "reference"]),
                "compare" => args.extend(["--baseline", "reference"]),
                _ => {}
            }
            let status = Command::new("cargo")
                .args(args)
                .status()
                .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err(format!("Criterion failed: {status}"));
            }
        }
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
                "Usage: cargo xtask <check|sync|bench [quick|criterion|baseline|compare]>".into(),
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
