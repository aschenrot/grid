use crate::{process::run, validation::check};

fn dirty() -> Result<bool, String> {
    Ok(!run("git", &["status", "--porcelain", "--untracked-files=no"])?.is_empty())
}

pub(crate) fn sync() -> Result<(), String> {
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
    Ok(())
}
