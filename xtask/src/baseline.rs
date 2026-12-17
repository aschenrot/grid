use std::{fs, path::Path};

pub(crate) fn reserve(target: &Path) -> Result<(), String> {
    fs::create_dir_all(target).map_err(|e| e.to_string())?;
    if target
        .read_dir()
        .map_err(|e| e.to_string())?
        .next()
        .is_some()
    {
        return Err("Reference already exists. Archive the benchmark directory before creating a new reference.".into());
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target.join("reference-v1.pending"))
        .map_err(|e| format!("Cannot reserve baseline: {e}"))?;
    Ok(())
}

pub(crate) fn require_complete(target: &Path) -> Result<(), String> {
    if !target.join("reference-v1.complete").is_file()
        || target.join("reference-v1.pending").exists()
    {
        return Err(
            "No completed reference-v1 baseline. Run cargo xtask bench baseline first.".into(),
        );
    }
    Ok(())
}

pub(crate) fn complete(target: &Path) -> Result<(), String> {
    if target.join("reference-v1.complete").exists() {
        return Err("Reference completion marker already exists".into());
    }
    fs::rename(
        target.join("reference-v1.pending"),
        target.join("reference-v1.complete"),
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn reference_lifecycle_preserves_existing_data() {
        let path = std::env::temp_dir().join(format!(
            "grid-baseline-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        let temp = Temp(path);
        assert!(require_complete(&temp.0).is_err());
        reserve(&temp.0).unwrap();
        assert!(reserve(&temp.0).is_err());
        assert!(require_complete(&temp.0).is_err());
        fs::write(temp.0.join("measurement"), b"original").unwrap();
        complete(&temp.0).unwrap();
        require_complete(&temp.0).unwrap();
        assert!(reserve(&temp.0).is_err());
        assert!(complete(&temp.0).is_err());
        assert_eq!(fs::read(temp.0.join("measurement")).unwrap(), b"original");
    }
}
