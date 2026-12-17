use std::{env, process::Command};

pub(crate) fn export_benchmarks() -> Result<(), String> {
    let root = env::current_dir().map_err(|e| e.to_string())?;
    let source = root.join("target/grid-statistical");
    if !source.is_dir() {
        return Err("No benchmark measurements found".into());
    }
    let export = root.join("target/benchmark-exports");
    std::fs::create_dir_all(&export).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let destination = export.join(stamp.to_string());
    std::fs::create_dir(&destination).map_err(|e| e.to_string())?;
    let archive = destination.join("profiles.zip");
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
    println!("Exported benchmark archive to {}", destination.display());
    Ok(())
}
