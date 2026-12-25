//! Writing without ever losing what was there: a new file first, then a change of names.

use std::io::Write;
use std::path::{Path, PathBuf};

/// For the test that kills the game in the middle of writing: called when half of a file is there.
pub static HALFWAY: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// The file before the last one written, kept beside it.
pub fn older(path: &Path) -> PathBuf {
    path.with_extension("bak")
}

/// Either the whole new text is there afterwards, or still the whole old one.
pub fn write(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let new = path.with_extension("tmp");
    let mut f = std::fs::File::create(&new)?;
    let (first, rest) = text.as_bytes().split_at(text.len() / 2);
    f.write_all(first)?;
    if let Some(f) = HALFWAY.get() {
        f();
    }
    f.write_all(rest)?;
    f.sync_all()?;
    drop(f);
    if path.exists() {
        // (A copy, not a move: at no moment is there no file.)
        std::fs::copy(path, older(path))?;
    }
    std::fs::rename(&new, path)
}

#[cfg(test)]
pub(crate) fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("knell-test-{}-{name}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_two_are_kept_and_a_half_written_one_does_not_count() {
        let dir = scratch("files");
        let p = dir.join("deep/a.json");
        write(&p, "one").unwrap();
        write(&p, "two").unwrap();
        std::fs::write(p.with_extension("tmp"), "hal").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "two");
        assert_eq!(std::fs::read_to_string(older(&p)).unwrap(), "one");
        std::fs::remove_dir_all(dir).ok();
    }
}
