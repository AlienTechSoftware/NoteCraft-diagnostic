// NoteCraft Diagnostic: a launcher and support tool for the real NoteCraft app.
// Three tabs: Start / Stop, Debug, and Issue (a support report). The window copies NoteCraft's
// look: its colours, logo, band and theme picker (theme.rs, from crates/ui-egui).
// It starts NoteCraft as a child process, so NoteCraft's own UI is what gets tested.
// Every step is logged to probe-log.txt. Nothing is sent anywhere by this tool.
#![windows_subsystem = "windows"]

mod support;

use diagnostic_core::{telemetry, theme};

use eframe::egui::{self, Color32, Rect, Sense, Stroke, Ui, ViewportCommand, vec2};
use std::process::{Child, Command};
use std::time::Duration;
use support::Issue;
use telemetry::log;
use theme::{Accent, Mode, Theme};

const DEFAULT_EXE: &str = r"C:\dev\p-NoteCraft\.repos\artcraft-android\source\notecraft\target\release\notecraft.exe";
const LOGO_64: &[u8] = include_bytes!("../assets/notecraft-64.png");
const LOGO_256: &[u8] = include_bytes!("../assets/notecraft-256.png");

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Start,
    Debug,
    Issue,
}

struct App {
    theme: Theme,
    exe: String,
    child: Option<(u32, Child)>,
    status: String,
    tab: Tab,
    system_frame: bool,
    version: String,
    debug_lines: Vec<String>,
    issue: Issue,
    report_dir: Option<std::path::PathBuf>,
    shot_rx: Option<std::sync::mpsc::Receiver<std::sync::Arc<egui::ColorImage>>>,
}

impl App {
    fn set_theme(&mut self, ctx: &egui::Context, theme: Theme) {
        if theme != self.theme {
            log("THEME", theme.id());
        }
        self.theme = theme;
        ctx.set_visuals(theme.visuals());
    }

    fn start(&mut self, first_use: bool) {
        if self.child.is_some() {
            self.status = "NoteCraft is already running. Stop it first.".into();
            return;
        }
        if self.system_frame {
            match support::set_window_frame(Some("system")) {
                Ok(()) => log("SETTINGS", "window_frame = \"system\" (backup saved)"),
                Err(e) => {
                    log("ERROR", format!("could not set window_frame: {e}"));
                    self.status = format!("Could not change settings.toml: {e}");
                    return;
                }
            }
        }
        if !std::path::Path::new(&self.exe).is_file() {
            log("ERROR", format!("NoteCraft not found: {}", self.exe));
            self.status = format!("NoteCraft was not found at {}. Set the path above.", self.exe);
            return;
        }
        let mut cmd = Command::new(&self.exe);
        if first_use {
            cmd.arg("--first-use");
        }
        // NoteCraft's exe is <checkout>\target\release\notecraft.exe, so run from the checkout root.
        if let Some(root) = std::path::Path::new(&self.exe).parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            cmd.current_dir(root);
        }
        match cmd.spawn() {
            Ok(child) => {
                let pid = child.id();
                log("LAUNCH", format!("pid={pid} first_use={first_use} system_frame={} exe={}", self.system_frame, self.exe));
                self.status = format!(
                    "NoteCraft started (pid {pid}){}{}",
                    if first_use { ", first-time use" } else { "" },
                    if self.system_frame { ", system title bar" } else { "" }
                );
                self.child = Some((pid, child));
            }
            Err(e) => {
                log("ERROR", format!("launch failed: {e} exe={}", self.exe));
                self.status = format!("Could not start NoteCraft: {e}");
            }
        }
    }

    fn stop(&mut self) {
        if let Some((pid, mut child)) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            log("STOP", format!("pid={pid} stopped by user"));
            self.status = format!("Stopped NoteCraft (pid {pid})");
        }
    }

    /// Notices when NoteCraft closes on its own and logs the exit code.
    fn poll(&mut self) {
        let finished = match self.child.as_mut() {
            Some((pid, child)) => match child.try_wait() {
                Ok(Some(code)) => Some((*pid, code.code())),
                _ => None,
            },
            None => None,
        };
        if let Some((pid, code)) = finished {
            log("EXIT", format!("notecraft pid={pid} code={code:?}"));
            self.status = format!("NoteCraft closed (pid {pid}, code {code:?})");
            self.child = None;
        }
    }

    fn refresh_debug(&mut self) {
        self.version = support::notecraft_version(&self.exe);
        let mut lines = Vec::new();
        lines.push(format!("NoteCraft version: {}", support::redact(&self.version)));
        lines.push(format!(
            "window_frame in settings.toml: {}",
            support::read_window_frame().map(|v| format!("\"{v}\"")).unwrap_or_else(|| "not set (NoteCraft's own frame)".into())
        ));
        let settings = support::settings_path().map(|p| p.display().to_string()).unwrap_or_else(|| "APPDATA not set".into());
        lines.push(format!("settings.toml: {}", support::redact(&settings)));
        lines.push(format!("NoteCraft exe: {}", support::redact(&self.exe)));
        lines.push(String::new());
        lines.push("NoteCraft log, start-up and graphics lines:".into());
        match support::notecraft_log_path() {
            Some(p) if p.exists() => {
                let key = support::key_lines(&p);
                if key.is_empty() {
                    lines.push("  (none found)".into());
                }
                lines.extend(key.into_iter().map(|l| format!("  {}", support::redact(&l))));
            }
            _ => lines.push("  notecraft.log not found".into()),
        }
        lines.push(String::new());
        lines.push("Launcher log, last lines:".into());
        lines.extend(support::tail(&telemetry::log_path(), 12).into_iter().map(|l| format!("  {}", support::redact(&l))));
        self.debug_lines = lines;
        log("DEBUG", "refreshed");
    }

    /// NoteCraft's ribbon tab strip: the chosen tab is raised into the panel below it.
    fn tab_strip(&mut self, ui: &mut Ui, t: theme::Tokens) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(6.0);
            for (tab, label) in [(Tab::Start, "Start / Stop"), (Tab::Debug, "Debug"), (Tab::Issue, "Issue")] {
                let font = egui::FontId::proportional(13.5);
                let galley = ui.painter().layout_no_wrap(label.to_string(), font, t.band_text);
                let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 28.0, 30.0), Sense::click());
                let painter = ui.painter_at(rect);
                let selected = self.tab == tab;
                if selected {
                    let top = egui::CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 };
                    painter.rect_filled(Rect::from_min_max(egui::pos2(rect.min.x, rect.min.y + 4.0), rect.max), top, t.panel);
                } else if resp.hovered() {
                    painter.rect_filled(rect.shrink2(vec2(1.0, 4.0)), 3.0, t.band_hover);
                }
                let colour = if selected { t.accent } else { t.band_text };
                let galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(13.5), colour);
                painter.galley(rect.center() - galley.size() / 2.0, galley, colour);
                if resp.clicked() && !selected {
                    self.tab = tab;
                    log("TAB", label);
                    if tab == Tab::Debug {
                        self.refresh_debug();
                    }
                }
            }
        });
    }

    fn start_tab(&mut self, ui: &mut Ui, t: theme::Tokens) {
        ui.label(egui::RichText::new("NoteCraft executable").color(t.muted));
        ui.add(egui::TextEdit::singleline(&mut self.exe).desired_width(f32::INFINITY));
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let first = egui::Button::new(egui::RichText::new("First-time use").color(t.panel).strong()).fill(t.accent);
            if ui.add_sized([170.0, 34.0], first).clicked() {
                log("EVENT", "start first-time use");
                self.start(true);
            }
            if ui.add_sized([150.0, 34.0], egui::Button::new(egui::RichText::new("Start normally").color(t.text))).clicked() {
                log("EVENT", "start normally");
                self.start(false);
            }
            if ui.add_sized([110.0, 34.0], egui::Button::new(egui::RichText::new("Stop").color(t.text))).clicked() {
                log("EVENT", "stop");
                self.stop();
            }
        });
        ui.add_space(12.0);
        ui.checkbox(&mut self.system_frame, "Start with the system title bar (window_frame = \"system\")");
        ui.label(egui::RichText::new("Changes settings.toml. The previous file is kept as settings.toml.diag-bak.").color(t.muted).small());
        if ui.button("Restore settings.toml").clicked() {
            match support::restore_settings() {
                Ok(()) => {
                    log("SETTINGS", "restored from backup");
                    self.status = "settings.toml restored from the backup.".into();
                }
                Err(e) => self.status = e,
            }
        }
        ui.add_space(12.0);
        ui.separator();
        ui.label(egui::RichText::new(&self.status).color(t.text).strong());
        ui.add_space(4.0);
        ui.label(egui::RichText::new(format!("Log: {}", telemetry::log_path().display())).color(t.muted).small());
    }

    fn debug_tab(&mut self, ui: &mut Ui, t: theme::Tokens) {
        ui.horizontal(|ui| {
            if ui.button("Refresh").clicked() {
                self.refresh_debug();
            }
            if ui.button("Open NoteCraft folder").clicked() {
                if let Some(dir) = support::notecraft_dir() {
                    let _ = Command::new("explorer").arg(dir).spawn();
                    log("EVENT", "open NoteCraft folder");
                }
            }
        });
        ui.add_space(8.0);
        if self.debug_lines.is_empty() {
            ui.label(egui::RichText::new("Press Refresh to read NoteCraft's version, settings and log.").color(t.muted));
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for line in &self.debug_lines {
                ui.label(egui::RichText::new(line).color(t.text).monospace().small());
            }
        });
    }

    fn finish_report(&mut self, shot: Option<&egui::ColorImage>) {
        let root = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        match support::write_report(&root, &self.issue, &self.exe, &telemetry::log_path(), shot) {
            Ok(dir) => {
                log("REPORT", format!("folder written {} screenshot={}", dir.display(), shot.is_some()));
                self.status = format!("Report written: {}", dir.display());
                self.report_dir = Some(dir);
            }
            Err(e) => {
                log("ERROR", format!("report failed: {e}"));
                self.status = format!("Could not write the report: {e}");
            }
        }
    }

    fn issue_tab(&mut self, ui: &mut Ui, t: theme::Tokens) {
        ui.label(egui::RichText::new("Report a problem").color(t.text).strong().size(16.0));
        ui.label(
            egui::RichText::new("Nothing is sent automatically. The report is a folder on this PC; you choose what to attach.")
                .color(t.muted)
                .small(),
        );
        ui.add_space(6.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            let f = &mut self.issue;
            for (label, value, rows) in [
                ("Title", &mut f.title, 1),
                ("What happened", &mut f.what, 2),
                ("Steps to reproduce", &mut f.steps, 3),
                ("Expected", &mut f.expected, 1),
                ("Actual", &mut f.actual, 1),
            ] {
                ui.label(egui::RichText::new(label).color(t.muted));
                ui.add(egui::TextEdit::multiline(value).desired_rows(rows).desired_width(f32::INFINITY));
            }
            ui.add_space(6.0);
            ui.checkbox(&mut f.include_screenshot, "Take a screenshot of this window");
            ui.checkbox(&mut f.include_probe_log, "Attach the launcher log (probe-log.txt)");
            ui.checkbox(&mut f.include_notecraft_log, "Attach NoteCraft's log (last 400 lines)");
            ui.checkbox(&mut f.include_settings, "Attach window_frame from settings.toml");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Create report folder").clicked() {
                    if self.issue.include_screenshot {
                        // The image arrives a frame later; ui() writes the report then.
                        let (tx, rx) = std::sync::mpsc::channel();
                        ui.ctx().request_screenshot(move |image| {
                            let _ = tx.send(image);
                        });
                        self.shot_rx = Some(rx);
                        self.status = "Taking a screenshot...".into();
                    } else {
                        self.finish_report(None);
                    }
                }
                if let Some(dir) = self.report_dir.clone() {
                    if ui.button("Open report folder").clicked() {
                        let _ = Command::new("explorer").arg(&dir).spawn();
                        log("EVENT", "open report folder");
                    }
                }
                if ui.button("Open a GitHub issue").clicked() {
                    let url = support::issue_url(&self.issue);
                    let _ = Command::new("explorer").arg(&url).spawn();
                    log("ISSUE", "opened the new-issue page in the browser");
                    self.status = "Opened the GitHub issue page. Attach the report folder there.".into();
                }
            });
            ui.add_space(8.0);
            ui.separator();
            ui.label(egui::RichText::new(&self.status).color(t.text).strong());
        });
    }

    /// NoteCraft's title band: logo, name, the theme button, and the window buttons.
    /// An empty part of the band drags the window.
    fn band(&mut self, ui: &mut Ui, ctx: &egui::Context, t: theme::Tokens) {
        let on = t.on_band();
        let row = ui.max_rect();
        let handle = ui.interact(row, ui.scope_id().with("band-handle"), Sense::click_and_drag());
        if handle.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if handle.double_clicked() {
            let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
        }

        ui.horizontal_centered(|ui| {
            ui.add_space(8.0);
            ui.add(egui::Image::from_bytes("bytes://notecraft-logo-64", LOGO_64).fit_to_exact_size(vec2(18.0, 18.0)));
            ui.add_space(6.0);
            ui.label(egui::RichText::new("NoteCraft Diagnostic").color(on.text).size(12.5));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                for kind in ["Close", "Maximize", "Minimize"] {
                    let (rect, resp) = ui.allocate_exact_size(vec2(46.0, 30.0), Sense::click());
                    let painter = ui.painter_at(rect);
                    if resp.hovered() {
                        let fill = if kind == "Close" { Color32::from_rgb(196, 43, 28) } else { on.row_hover };
                        painter.rect_filled(rect, 0.0, fill);
                    }
                    let c = rect.center();
                    let stroke = Stroke::new(1.0, on.text);
                    match kind {
                        "Close" => {
                            painter.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], stroke);
                            painter.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], stroke);
                        }
                        "Maximize" => {
                            painter.rect_stroke(Rect::from_center_size(c, vec2(10.0, 10.0)), 0.0, stroke, egui::StrokeKind::Inside);
                        }
                        _ => {
                            painter.line_segment([c + vec2(-5.0, 4.0), c + vec2(5.0, 4.0)], stroke);
                        }
                    }
                    if resp.on_hover_text(kind).clicked() {
                        match kind {
                            "Close" => {
                                log("CLOSE", "window close button");
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                            "Maximize" => ctx.send_viewport_cmd(ViewportCommand::Maximized(!max)),
                            _ => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                        }
                    }
                }
                ui.add_space(4.0);
                if let Some(picked) = theme_button(ui, self.theme, on) {
                    self.set_theme(ctx, picked);
                }
            });
        });
    }
}

/// NoteCraft's theme button: a sun or a moon in the theme's accent, opening the 14-theme grid.
fn theme_button(ui: &mut Ui, current: Theme, on: theme::Tokens) -> Option<Theme> {
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 24.0), Sense::click());
    let painter = ui.painter_at(rect);
    if resp.hovered() {
        painter.rect_filled(rect, 4.0, on.row_hover);
    }
    let c = rect.center();
    let accent = on.accent; // band text colour, as NoteCraft draws it on the band
    if current.mode.is_dark() {
        // A moon: a disc with a bite taken out of it.
        painter.circle_filled(c, 7.0, accent);
        painter.circle_filled(c + vec2(3.0, -2.5), 6.0, on.panel);
    } else {
        // A sun: a disc with rays.
        painter.circle_filled(c, 4.5, accent);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::TAU / 8.0;
            let dir = vec2(a.cos(), a.sin());
            painter.line_segment([c + dir * 7.0, c + dir * 9.5], Stroke::new(1.5, accent));
        }
    }
    let resp = resp.on_hover_text(format!("Theme: {}", current.label()));
    let mut pick: Option<Theme> = None;
    egui::Popup::menu(&resp).show(|ui| {
        theme_grid(ui, current, &mut pick);
    });
    pick
}

fn theme_grid(ui: &mut Ui, current: Theme, pick: &mut Option<Theme>) {
    egui::Grid::new("theme-grid").spacing([6.0, 6.0]).show(ui, |ui| {
        for mode in [Mode::Light, Mode::Dark] {
            ui.label(mode.label());
            for accent in Accent::ALL {
                let theme = Theme { mode, accent };
                if theme_swatch(ui, theme, theme == current).clicked() {
                    *pick = Some(theme);
                    ui.close();
                }
            }
            ui.end_row();
        }
    });
    ui.add_space(4.0);
    ui.label(egui::RichText::new(format!("Accent: {}", current.accent.label())).small());
}

/// One swatch in the grid, drawn exactly as NoteCraft draws it.
fn theme_swatch(ui: &mut Ui, theme: Theme, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    let t = theme.tokens();
    let painter = ui.painter_at(rect);
    let c = rect.center();
    painter.circle_filled(c, 10.5, t.panel);
    painter.circle_stroke(c, 10.5, Stroke::new(if selected { 3.0 } else { 1.5 }, t.accent));
    painter.circle_filled(c, 4.5, t.accent);
    if resp.hovered() {
        painter.circle_stroke(c, 12.0, Stroke::new(1.0, ui.style().visuals.text_color()));
    }
    resp.on_hover_text(theme.label())
}

/// Where NoteCraft is, in order: NOTECRAFT_EXE, notecraft.exe beside this launcher, notecraft.exe in
/// the folder above it (the dev checkout layout), then the dev checkout default. The path box in
/// the window can change it at any time.
fn find_notecraft() -> String {
    if let Ok(p) = std::env::var("NOTECRAFT_EXE") {
        return p;
    }
    if let Ok(me) = std::env::current_exe() {
        if let Some(dir) = me.parent() {
            for candidate in [dir.join("notecraft.exe"), dir.join("..").join("notecraft.exe")] {
                if candidate.is_file() {
                    return candidate.display().to_string();
                }
            }
        }
    }
    // The installed release (what a user runs day to day), then the dev checkout default.
    if let Some(pf) = std::env::var_os("ProgramFiles") {
        let installed = std::path::Path::new(&pf).join("NoteCraft").join("notecraft.exe");
        if installed.is_file() {
            return installed.display().to_string();
        }
    }
    DEFAULT_EXE.to_string()
}

impl eframe::App for App {
    fn logic(&mut self, _ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let t = self.theme.tokens();
        ctx.request_repaint_after(Duration::from_millis(500));

        let got = self.shot_rx.as_ref().and_then(|rx| rx.try_recv().ok());
        if let Some(image) = got {
            self.shot_rx = None;
            self.finish_report(Some(image.as_ref()));
        }

        egui::Panel::top("band")
            .exact_size(30.0)
            .frame(egui::Frame::new().fill(t.band))
            .show(ui, |ui| self.band(ui, &ctx, t));

        egui::Panel::top("tabs")
            .exact_size(30.0)
            .frame(egui::Frame::new().fill(t.band))
            .show(ui, |ui| self.tab_strip(ui, t));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(t.panel).inner_margin(egui::Margin::same(16)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Image::from_bytes("bytes://notecraft-logo-64", LOGO_64).fit_to_exact_size(vec2(44.0, 44.0)));
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("NoteCraft Diagnostic").color(t.text).strong().size(18.0));
                        ui.label(
                            egui::RichText::new("Starts the real NoteCraft app, and collects what you need to report a problem.")
                                .color(t.muted)
                                .small(),
                        );
                    });
                });
                match self.tab {
                    Tab::Start => self.start_tab(ui, t),
                    Tab::Debug => self.debug_tab(ui, t),
                    Tab::Issue => self.issue_tab(ui, t),
                }
            });
    }
}

fn main() -> eframe::Result {
    let exe = find_notecraft();
    telemetry::init(&[
        format!("NoteCraft Diagnostic v{}", env!("CARGO_PKG_VERSION")),
        format!("os={} arch={}", std::env::consts::OS, std::env::consts::ARCH),
        format!("pid={} notecraft_exe={exe}", std::process::id()),
        format!("log={}", telemetry::log_path().display()),
    ]);
    std::panic::set_hook(Box::new(|info| log("PANIC", info.to_string())));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([640.0, 380.0])
            .with_min_inner_size([520.0, 320.0])
            .with_decorations(false)
            .with_title("NoteCraft Diagnostic")
            .with_icon(eframe::icon_data::from_png_bytes(LOGO_256).unwrap_or_default()),
        ..Default::default()
    };
    let result = eframe::run_native(
        "NoteCraft Diagnostic",
        options,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            let theme = Theme::DEFAULT;
            cc.egui_ctx.set_visuals(theme.visuals());
            Ok(Box::new(App {
                theme,
                exe,
                child: None,
                status: "Ready.".into(),
                tab: Tab::Start,
                system_frame: false,
                version: String::new(),
                debug_lines: Vec::new(),
                issue: Issue { include_probe_log: true, include_notecraft_log: true, include_settings: true, include_screenshot: true, ..Default::default() },
                report_dir: None,
                shot_rx: None,
            }))
        }),
    );
    log("EXIT", format!("diagnostic result={}", if result.is_ok() { "ok" } else { "error" }));
    result
}
