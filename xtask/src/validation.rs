use crate::process::run;

pub(crate) fn check() -> Result<(), String> {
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
            "test",
            "-p",
            "grid_prelude",
            "--no-default-features",
            "--locked",
        ],
    )?;
    run(
        "cargo",
        &[
            "test",
            "-p",
            "grid_prelude",
            "--features",
            "glam",
            "--locked",
        ],
    )?;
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
