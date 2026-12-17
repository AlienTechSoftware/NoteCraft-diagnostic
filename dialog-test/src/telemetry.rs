// Telemetry: every event goes to probe-log.txt next to the exe, one timestamped line each.
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

static LOG: OnceLock<Mutex<Option<File>>> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();

pub fn log_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join("probe-log.txt")))
        .unwrap_or_else(|| PathBuf::from("probe-log.txt"))
}

/// Truncates the log and writes the start-up header lines.
pub fn init(header: &[String]) {
    let file = OpenOptions::new().create(true).write(true).truncate(true).open(log_path()).ok();
    let _ = LOG.set(Mutex::new(file));
    for h in header {
        log("START", h);
    }
}

/// One line per event: unix ms, elapsed ms since start, category, detail.
pub fn log(cat: &str, detail: impl AsRef<str>) {
    let unix = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let elapsed = START.get_or_init(Instant::now).elapsed().as_millis();
    let line = format!("{unix} +{elapsed:>8}ms {cat:<7} {}\n", detail.as_ref());
    if let Some(m) = LOG.get() {
        if let Ok(mut guard) = m.lock() {
            if let Some(f) = guard.as_mut() {
                let _ = f.write_all(line.as_bytes());
                let _ = f.flush();
            }
        }
    }
}
