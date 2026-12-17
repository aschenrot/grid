use crate::{process::run, validation::check};

fn dirty() -> Result<bool, String> {
    Ok(!run("git", &["status", "--porcelain", "--untracked-files=no"])?.is_empty())
}

pub(crate) fn sync() -> Result<(), String> {
    if dirty()? {
        return Err("Tracked working tree is not clean. Commit or stash changes first.".into());
    }
    run("git", &["symbolic-ref", "--quiet", "HEAD"])?;
    let before = run("git", &["rev-parse", "HEAD"])?;
    run("git", &["pull", "--ff-only"])?;
    let before = String::from_utf8(before).map_err(|e| e.to_string())?;
    let changed = run(
        "git",
        &[
            "diff",
            "--name-only",
            before.trim(),
            "HEAD",
            "--",
            "xtask",
            ".cargo",
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain",
            "rust-toolchain.toml",
        ],
    )?;
    if !changed.is_empty() {
        return Err("Synchronization pulled tooling or build configuration changes. Run cargo xtask sync again to rebuild the tool before validation or push.".into());
    }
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
    Ok(())
}
