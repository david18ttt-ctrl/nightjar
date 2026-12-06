//! Settings changed while the title runs, in every build: `VICTORY_LIVE_FILE=<file>` holds lines of
//! `name=number`, read again at most twice a second (at the start of a frame). The launcher writes it from
//! its F1 menu. Names:
//! - `framegen=0|1`: DLSS Frame Generation off or on (it can only be on if the run started with it,
//!   `VICTORY_FRAMEGEN=1`: Streamline sets it up when the swap chain is made);
//! - `ambient=<share>`: the share of the light estimate used for indirect light (as `VICTORY_AMBIENT`);
//! - `glare=0|1`: the glare passes named in `VICTORY_LIVE_GLARE` (shader hashes) left out (0) or run (1).
//!
//! A name missing from the file (or no file) leaves the setting as the variables set it at the start.

use std::sync::Mutex;
use std::sync::atomic::{AtomicI8, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// -1: not in the file; 0 or 1.
static FRAMEGEN: AtomicI8 = AtomicI8::new(-1);
static GLARE: AtomicI8 = AtomicI8::new(-1);
/// f32 bits; NaN: not in the file.
static AMBIENT: AtomicU32 = AtomicU32::new(f32::NAN.to_bits());
/// Milliseconds since [`start`] at the last read.
static LAST_MS: AtomicU64 = AtomicU64::new(0);

fn start() -> Instant {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    *START.get_or_init(Instant::now)
}

fn path() -> Option<&'static std::path::Path> {
    static FILE: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    FILE.get_or_init(|| std::env::var_os("VICTORY_LIVE_FILE").filter(|v| !v.is_empty()).map(Into::into)).as_deref()
}

/// Reads the file again if half a second has passed (called at the start of every frame).
pub(crate) fn refresh() {
    let Some(path) = path() else { return };
    let now = start().elapsed().as_millis() as u64;
    let last = LAST_MS.load(Relaxed);
    if last != 0 && now.saturating_sub(last) < 500 {
        return;
    }
    LAST_MS.store(now.max(1), Relaxed);
    static TEXT: Mutex<String> = Mutex::new(String::new());
    // A file being written just now cannot be read: what was read before stays.
    let Ok(text) = std::fs::read_to_string(path) else { return };
    let mut before = TEXT.lock().unwrap_or_else(|e| e.into_inner());
    if *before == text {
        return;
    }
    apply(&text);
    tracing::info!("live settings now: {}", text.split_whitespace().collect::<Vec<_>>().join(" "));
    *before = text;
}

fn apply(text: &str) {
    let flag = |v: Option<f64>| v.map_or(-1, |v| i8::from(v != 0.0));
    FRAMEGEN.store(flag(find(text, "framegen")), Relaxed);
    GLARE.store(flag(find(text, "glare")), Relaxed);
    let ambient = find(text, "ambient").map(|v| v as f32).filter(|v| v.is_finite() && *v > 0.0);
    AMBIENT.store(ambient.unwrap_or(f32::NAN).to_bits(), Relaxed);
}

fn find(text: &str, name: &str) -> Option<f64> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim().trim_start_matches('\u{feff}') == name).then(|| value.trim().parse().ok()).flatten()
    })
}

/// `framegen` from the file, if there.
pub(crate) fn framegen() -> Option<bool> {
    match FRAMEGEN.load(Relaxed) {
        -1 => None,
        v => Some(v != 0),
    }
}

/// `glare` from the file, if there.
pub(crate) fn glare() -> Option<bool> {
    match GLARE.load(Relaxed) {
        -1 => None,
        v => Some(v != 0),
    }
}

/// `ambient` from the file, if there.
pub(crate) fn ambient() -> Option<f32> {
    Some(f32::from_bits(AMBIENT.load(Relaxed))).filter(|v| !v.is_nan())
}

/// Shader hashes of the passes `glare` switches (`VICTORY_LIVE_GLARE=<16 hex digits>[,..]`).
pub(crate) fn glare_passes() -> &'static [String] {
    static HASHES: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    HASHES.get_or_init(|| {
        std::env::var("VICTORY_LIVE_GLARE")
            .unwrap_or_default()
            .split(',')
            .map(|h| h.trim().to_ascii_lowercase())
            .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
            .collect()
    })
}

/// Whether the glare passes are left out now: not when the file says `glare=1`; when it says 0 or
/// says nothing (the launcher writes the file before the start, so "nothing" is only a missing file).
pub(crate) fn glare_left_out() -> bool {
    glare() != Some(true)
}

#[cfg(test)]
mod tests {
    #[test]
    fn lines() {
        super::apply("\u{feff}framegen=0\r\nambient = 1.3\nglare=1\nbad\n");
        assert_eq!(super::framegen(), Some(false));
        assert_eq!(super::ambient(), Some(1.3));
        assert_eq!(super::glare(), Some(true));
        super::apply("ambient=0\n");
        assert_eq!(super::framegen(), None);
        assert_eq!(super::ambient(), None);
        assert_eq!(super::glare(), None);
        assert!(super::glare_left_out());
    }
}
