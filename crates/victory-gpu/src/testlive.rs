//! Diagnostics: switches flipped while the game runs, to compare two states in
//! one scene. `VICTORY_TEST_LIVE=<file>` holds lines of `name=number`, read
//! again about once a second:
//! - `stand_in=0`: the stand-in for the indirect light puts nothing in;
//! - `old_vram_warning=1`: Streamline's out-of-card-memory warning is taken for
//!   a failure, as before;
//! - `ballast_mb=<MB>`: that much of the card's memory is taken (0: given back).

use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The number the file gives `name`, or none (no file, or not in it).
pub(crate) fn number(name: &str) -> Option<f64> {
    static FILE: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    let path = FILE.get_or_init(|| std::env::var_os("VICTORY_TEST_LIVE").map(Into::into)).as_ref()?;
    static READ: Mutex<Option<(Instant, String)>> = Mutex::new(None);
    let mut read = READ.lock().unwrap_or_else(|e| e.into_inner());
    if read.as_ref().is_none_or(|(at, _)| at.elapsed() >= Duration::from_secs(1)) {
        let before = read.take().map(|(_, text)| text);
        // A file being written just now cannot be read: keep what was there.
        let text = std::fs::read_to_string(path).ok().or_else(|| before.clone()).unwrap_or_default();
        if before.as_deref() != Some(text.as_str()) {
            tracing::warn!("test: live switches now: {}", text.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        *read = Some((Instant::now(), text));
    }
    find(&read.as_ref()?.1, name)
}

fn find(text: &str, name: &str) -> Option<f64> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim().trim_start_matches('\u{feff}') == name).then(|| value.trim().parse().ok()).flatten()
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn lines() {
        let text = "\u{feff}stand_in=0\r\nballast_mb = 1792\nbad\n";
        assert_eq!(super::find(text, "stand_in"), Some(0.0));
        assert_eq!(super::find(text, "ballast_mb"), Some(1792.0));
        assert_eq!(super::find(text, "old_vram_warning"), None);
    }
}
