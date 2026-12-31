//! Remembers how many campaigns have been won, in the user's data folder.

use std::path::{Path, PathBuf};

fn file() -> Option<PathBuf> {
    let dir = |k| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = dir("XDG_DATA_HOME").or_else(|| dir("APPDATA")).or_else(|| Some(dir("HOME")?.join(".local/share")))?;
    Some(base.join("bomber27").join("progress"))
}

fn read(p: &Path) -> usize {
    std::fs::read_to_string(p).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0)
}

fn write(p: &Path, won: usize) -> std::io::Result<()> {
    std::fs::create_dir_all(p.parent().unwrap_or(Path::new(".")))?;
    std::fs::write(p, format!("{won}\n"))
}

pub fn load() -> usize {
    file().map_or(0, |p| read(&p))
}

/// Not being able to save is no reason to stop the game.
pub fn store(won: usize) {
    if let Some(Err(e)) = file().map(|p| write(&p, won)) {
        eprintln!("could not save progress: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_survives_and_a_damaged_file_starts_over() {
        let dir = std::env::temp_dir().join(format!("bomber27-test-{}", std::process::id()));
        let p = dir.join("sub").join("progress");
        assert_eq!(read(&p), 0);
        write(&p, 2).unwrap();
        assert_eq!(read(&p), 2);
        std::fs::write(&p, "nonsense").unwrap();
        assert_eq!(read(&p), 0);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
