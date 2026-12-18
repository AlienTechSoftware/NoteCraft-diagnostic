// Support helpers: NoteCraft's settings and logs, the report folder, and the GitHub issue link.
// Nothing here sends anything. Reports are written to disk; the issue link only opens a browser page.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const ISSUES_URL: &str = "https://github.com/AlienTechSoftware/NoteCraft-diagnostic/issues/new";

/// NoteCraft's per-user folder: %APPDATA%\NoteCraft.
pub fn notecraft_dir() -> Option<PathBuf> {
    std::env::var("APPDATA").ok().map(|a| PathBuf::from(a).join("NoteCraft"))
}

pub fn settings_path() -> Option<PathBuf> {
    notecraft_dir().map(|d| d.join("settings.toml"))
}

fn backup_path() -> Option<PathBuf> {
    settings_path().map(|p| p.with_extension("toml.diag-bak"))
}

/// The top-level `window_frame` value in settings.toml, if present.
pub fn read_window_frame() -> Option<String> {
    let text = fs::read_to_string(settings_path()?).ok()?;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            break;
        }
        if let Some(rest) = t.strip_prefix("window_frame") {
            let value = rest.trim_start().strip_prefix('=')?.trim().trim_matches('"');
            return Some(value.to_string());
        }
    }
    None
}

/// Sets `window_frame` at the top level of settings.toml, or removes it when `value` is None.
/// The file is copied to settings.toml.diag-bak first, so restore_settings() can undo it.
pub fn set_window_frame(value: Option<&str>) -> Result<(), String> {
    let path = settings_path().ok_or("APPDATA is not set")?;
    let text = fs::read_to_string(&path).unwrap_or_default();
    if path.exists() {
        fs::copy(&path, backup_path().ok_or("no backup path")?).map_err(|e| e.to_string())?;
    }
    let line = value.map(|v| format!("window_frame = \"{v}\""));
    let mut out: Vec<String> = Vec::new();
    let mut placed = false;
    let mut in_top = true;
    for raw in text.lines() {
        let t = raw.trim();
        if t.starts_with('[') && !placed {
            if let Some(l) = &line {
                out.push(l.clone());
            }
            placed = true;
        }
        if t.starts_with('[') {
            in_top = false;
        }
        if in_top && t.starts_with("window_frame") {
            if !placed {
                if let Some(l) = &line {
                    out.push(l.clone());
                }
                placed = true;
            }
            continue;
        }
        out.push(raw.to_string());
    }
    if !placed {
        if let Some(l) = &line {
            out.push(l.clone());
        }
    }
    let mut body = out.join("\n");
    body.push('\n');
    fs::write(&path, body).map_err(|e| e.to_string())
}

/// Puts back the settings.toml saved before the last change made by this launcher.
pub fn restore_settings() -> Result<(), String> {
    let backup = backup_path().ok_or("no backup path")?;
    let path = settings_path().ok_or("APPDATA is not set")?;
    if !backup.exists() {
        return Err("No backup yet. The launcher makes one before it changes settings.".into());
    }
    fs::copy(&backup, &path).map(|_| ()).map_err(|e| e.to_string())
}

pub fn notecraft_log_path() -> Option<PathBuf> {
    notecraft_dir().map(|d| d.join("notecraft.log"))
}

/// The last `n` lines of a text file, or an empty list.
pub fn tail(path: &Path, n: usize) -> Vec<String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<String> = text.lines().map(|l| l.to_string()).collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].to_vec()
}

/// NoteCraft's start-up and graphics lines: what decides the window frame and the renderer.
pub fn key_lines(path: &Path) -> Vec<String> {
    const KEYS: [&str; 6] = ["start:", "adapter", "present mode", "window ready", "privacy welcome", "PANIC"];
    let text = fs::read_to_string(path).unwrap_or_default();
    let mut found: Vec<String> = text.lines().filter(|l| KEYS.iter().any(|k| l.contains(k))).map(|l| l.to_string()).collect();
    let start = found.len().saturating_sub(12);
    found.drain(..start);
    found
}

/// Removes the user name from a text, so reports do not carry it.
pub fn redact(text: &str) -> String {
    match std::env::var("USERNAME") {
        Ok(user) if !user.is_empty() => text.replace(&user, "<user>"),
        _ => text.to_string(),
    }
}

/// NoteCraft's `--version` output, or why it is not known.
pub fn notecraft_version(exe: &str) -> String {
    match Command::new(exe).arg("--version").output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if text.is_empty() { "no output from --version".into() } else { text }
        }
        Err(e) => format!("not found ({e})"),
    }
}

/// What the user typed in the Issue tab.
#[derive(Default, Clone)]
pub struct Issue {
    pub title: String,
    pub what: String,
    pub steps: String,
    pub expected: String,
    pub actual: String,
    pub include_probe_log: bool,
    pub include_notecraft_log: bool,
    pub include_settings: bool,
    pub include_screenshot: bool,
}

/// Writes a report folder beside the launcher: REPORT.md plus the logs the user ticked.
pub fn write_report(root: &Path, issue: &Issue, notecraft_exe: &str, probe: &Path, shot: Option<&eframe::egui::ColorImage>) -> Result<PathBuf, String> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dir = root.join("reports").join(format!("report-{stamp}"));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if let Some(img) = shot {
        let [w, h] = img.size();
        let rgba = image::RgbaImage::from_raw(w as u32, h as u32, img.as_raw().to_vec()).ok_or_else(|| "screenshot had the wrong size".to_string())?;
        rgba.save(dir.join("screenshot.png")).map_err(|e| e.to_string())?;
    }

    let frame = read_window_frame().unwrap_or_else(|| "not set (NoteCraft default)".into());
    let mut md = String::new();
    md.push_str(&format!("# {}\n\n", if issue.title.trim().is_empty() { "Problem report" } else { issue.title.trim() }));
    if shot.is_some() {
        md.push_str("Screenshot: screenshot.png (the launcher window when the report was made)\n\n");
    }
    md.push_str(&format!("## What happened\n\n{}\n\n", issue.what.trim()));
    md.push_str(&format!("## Steps\n\n{}\n\n", issue.steps.trim()));
    md.push_str(&format!("## Expected\n\n{}\n\n", issue.expected.trim()));
    md.push_str(&format!("## Actual\n\n{}\n\n", issue.actual.trim()));
    md.push_str("## Environment\n\n");
    md.push_str(&format!("- Launcher: {}\n", env!("CARGO_PKG_VERSION")));
    md.push_str(&format!("- OS: {} {}\n", std::env::consts::OS, std::env::consts::ARCH));
    md.push_str(&format!("- NoteCraft: {}\n", redact(&notecraft_version(notecraft_exe))));
    md.push_str(&format!("- window_frame: {frame}\n"));
    md.push_str("\nThe files in this folder are the only data included. Nothing was sent.\n");
    fs::write(dir.join("REPORT.md"), md).map_err(|e| e.to_string())?;

    if issue.include_probe_log {
        let text = fs::read_to_string(probe).unwrap_or_else(|_| "probe-log.txt not found\n".into());
        fs::write(dir.join("probe-log.txt"), redact(&text)).map_err(|e| e.to_string())?;
    }
    if issue.include_notecraft_log {
        let lines = notecraft_log_path().map(|p| tail(&p, 400)).unwrap_or_default();
        let text = if lines.is_empty() { "notecraft.log not found\n".into() } else { lines.join("\n") + "\n" };
        fs::write(dir.join("notecraft-log-tail.txt"), redact(&text)).map_err(|e| e.to_string())?;
    }
    if issue.include_settings {
        let text = format!("window_frame = {}\n", read_window_frame().map(|v| format!("\"{v}\"")).unwrap_or_else(|| "(not set)".into()));
        fs::write(dir.join("settings-summary.txt"), text).map_err(|e| e.to_string())?;
    }
    Ok(dir)
}

/// The GitHub "new issue" page, with the title and a short body filled in. The user attaches the report.
pub fn issue_url(issue: &Issue) -> String {
    let title = if issue.title.trim().is_empty() { "Problem report".to_string() } else { issue.title.trim().to_string() };
    let mut body = format!("{}\n\nSteps:\n{}\n\nExpected: {}\nActual: {}\n\nAttach the report folder created by NoteCraft Diagnostic (reports/report-…). ",
        issue.what.trim(), issue.steps.trim(), issue.expected.trim(), issue.actual.trim());
    if body.len() > 1500 {
        let cut = (0..=1500).rev().find(|&i| body.is_char_boundary(i)).unwrap_or(0);
        body.truncate(cut);
        body.push_str("…");
    }
    format!("{ISSUES_URL}?title={}&body={}", encode(&title), encode(&body))
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
