// NoteCraft Diagnostic: a launcher for the real NoteCraft app.
// This window copies NoteCraft's look (its colour band, window buttons, Light/Dark theme and logo,
// from notecraft-assets). It starts the real NoteCraft app as a child process, so NoteCraft's own
// UI and first-run dialog are what gets tested. Every step is logged to probe-log.txt.
#![windows_subsystem = "windows"]

mod telemetry;

use eframe::egui::{self, Color32, Stroke, Visuals, ViewportCommand};
use std::process::{Child, Command};
use std::time::Duration;
use telemetry::log;

const DEFAULT_EXE: &str = r"C:\dev\p-NoteCraft\.repos\artcraft-android\source\notecraft\target\release\notecraft.exe";
const LOGO_64: &[u8] = include_bytes!("../assets/notecraft-64.png");
const LOGO_256: &[u8] = include_bytes!("../assets/notecraft-256.png");

/// NoteCraft's colours, from notecraft-assets shared/brand/colors.md (website tokens).
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Light,
    Dark,
}

struct Pal {
    band: Color32,
    band_text: Color32,
    panel: Color32,
    editor: Color32,
    text: Color32,
    dim: Color32,
    accent: Color32,
    on_accent: Color32,
    close: Color32,
    hover: Color32,
}

fn pal(mode: Mode) -> Pal {
    match mode {
        Mode::Dark => Pal {
            band: Color32::from_rgb(0x5e, 0x4a, 0x7b),
            band_text: Color32::from_rgb(0xec, 0xe8, 0xf5),
            panel: Color32::from_rgb(0x1b, 0x19, 0x22),
            editor: Color32::from_rgb(0x14, 0x12, 0x1a),
            text: Color32::from_rgb(0xec, 0xe8, 0xf5),
            dim: Color32::from_rgb(0xa9, 0xa1, 0xb8),
            accent: Color32::from_rgb(0xb0, 0x85, 0xe8),
            on_accent: Color32::from_rgb(0x14, 0x12, 0x1a),
            close: Color32::from_rgb(196, 43, 28),
            hover: Color32::from_rgb(0x7b, 0x6b, 0x93),
        },
        Mode::Light => Pal {
            band: Color32::from_rgb(0x6e, 0x3f, 0xa6),
            band_text: Color32::WHITE,
            panel: Color32::from_rgb(0xf7, 0xf7, 0xf9),
            editor: Color32::WHITE,
            text: Color32::from_rgb(0x1e, 0x1a, 0x2b),
            dim: Color32::from_rgb(0x5f, 0x58, 0x6e),
            accent: Color32::from_rgb(0x7a, 0x45, 0xb8),
            on_accent: Color32::WHITE,
            close: Color32::from_rgb(196, 43, 28),
            hover: Color32::from_rgb(0x88, 0x62, 0xb6),
        },
    }
}

struct App {
    mode: Mode,
    exe: String,
    child: Option<(u32, Child)>,
    status: String,
}

impl App {
    fn apply_visuals(&self, ctx: &egui::Context) {
        let p = pal(self.mode);
        let mut v = if self.mode == Mode::Dark { Visuals::dark() } else { Visuals::light() };
        v.panel_fill = p.panel;
        v.window_fill = p.panel;
        v.extreme_bg_color = p.editor;
        v.hyperlink_color = p.accent;
        v.selection.bg_fill = p.accent.gamma_multiply(0.4);
        v.selection.stroke = Stroke::new(1.0, p.accent);
        v.widgets.hovered.bg_fill = p.hover.gamma_multiply(0.35);
        v.widgets.hovered.weak_bg_fill = p.hover.gamma_multiply(0.35);
        ctx.set_visuals(v);
    }

    fn set_mode(&mut self, ctx: &egui::Context, mode: Mode) {
        self.mode = mode;
        self.apply_visuals(ctx);
        log("THEME", if mode == Mode::Dark { "dark" } else { "light" });
    }

    fn start(&mut self, first_use: bool) {
        if self.child.is_some() {
            self.status = "NoteCraft is already running. Stop it first.".into();
            return;
        }
        let mut cmd = Command::new(&self.exe);
        if first_use {
            cmd.arg("--first-use");
        }
        // NoteCraft's run.cmd starts from its checkout root: exe is <root>\target\release\notecraft.exe.
        if let Some(root) = std::path::Path::new(&self.exe).parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            cmd.current_dir(root);
        }
        match cmd.spawn() {
            Ok(child) => {
                let pid = child.id();
                log("LAUNCH", format!("pid={pid} first_use={first_use} exe={}", self.exe));
                self.status = format!("NoteCraft started (pid {pid}){}", if first_use { ", first-time use" } else { "" });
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

    /// NoteCraft's title band: logo, name, Light/Dark, and the window buttons. Empty band drags the window.
    fn band(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Pal) {
        let row = ui.max_rect();
        let handle = ui.interact(row, ui.scope_id().with("band-handle"), egui::Sense::click_and_drag());
        if handle.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if handle.double_clicked() {
            let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
        }

        ui.horizontal_centered(|ui| {
            ui.add_space(8.0);
            ui.add(egui::Image::from_bytes("bytes://notecraft-logo-64", LOGO_64).fit_to_exact_size(egui::vec2(18.0, 18.0)));
            ui.add_space(6.0);
            ui.label(egui::RichText::new("NoteCraft Diagnostic").color(p.band_text).size(12.5));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                for kind in ["Close", "Maximize", "Minimize"] {
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(46.0, 30.0), egui::Sense::click());
                    let painter = ui.painter_at(rect);
                    if resp.hovered() {
                        let fill = if kind == "Close" { p.close } else { p.hover };
                        painter.rect_filled(rect, 0.0, fill);
                    }
                    let c = rect.center();
                    let stroke = Stroke::new(1.0, p.band_text);
                    match kind {
                        "Close" => {
                            painter.line_segment([c + egui::vec2(-5.0, -5.0), c + egui::vec2(5.0, 5.0)], stroke);
                            painter.line_segment([c + egui::vec2(-5.0, 5.0), c + egui::vec2(5.0, -5.0)], stroke);
                        }
                        "Maximize" => {
                            painter.rect_stroke(egui::Rect::from_center_size(c, egui::vec2(10.0, 10.0)), 0.0, stroke, egui::StrokeKind::Inside);
                        }
                        _ => {
                            painter.line_segment([c + egui::vec2(-5.0, 4.0), c + egui::vec2(5.0, 4.0)], stroke);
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
                let label = if self.mode == Mode::Dark { "Light" } else { "Dark" };
                if ui.add(egui::Button::new(egui::RichText::new(label).color(p.band_text)).frame(false)).clicked() {
                    let next = if self.mode == Mode::Dark { Mode::Light } else { Mode::Dark };
                    self.set_mode(ctx, next);
                }
            });
        });
    }
}

impl eframe::App for App {
    fn logic(&mut self, _ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll();
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let p = pal(self.mode);
        ctx.request_repaint_after(Duration::from_millis(500));

        egui::Panel::top("band")
            .exact_size(30.0)
            .frame(egui::Frame::new().fill(p.band))
            .show(ui, |ui| self.band(ui, &ctx, &p));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin::same(20)))
            .show(ui, |ui| {
                ui.add(egui::Image::from_bytes("bytes://notecraft-logo-256", LOGO_256).fit_to_exact_size(egui::vec2(72.0, 72.0)));
                ui.add_space(6.0);
                ui.label(egui::RichText::new("NoteCraft Diagnostic").color(p.text).strong().size(20.0));
                ui.label(egui::RichText::new("Starts the real NoteCraft app. Its own window and first-run dialog are what gets tested.").color(p.dim));
                ui.add_space(14.0);

                ui.label(egui::RichText::new("NoteCraft executable").color(p.dim));
                ui.add(egui::TextEdit::singleline(&mut self.exe).desired_width(f32::INFINITY));
                ui.add_space(14.0);

                ui.horizontal(|ui| {
                    let first = egui::Button::new(egui::RichText::new("First-time use").color(p.on_accent).strong()).fill(p.accent);
                    if ui.add_sized([180.0, 34.0], first).clicked() {
                        log("EVENT", "start first-time use");
                        self.start(true);
                    }
                    if ui.add_sized([150.0, 34.0], egui::Button::new(egui::RichText::new("Start normally").color(p.text))).clicked() {
                        log("EVENT", "start normally");
                        self.start(false);
                    }
                    if ui.add_sized([120.0, 34.0], egui::Button::new(egui::RichText::new("Stop").color(p.text))).clicked() {
                        log("EVENT", "stop");
                        self.stop();
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Add marker to log").clicked() {
                        log("MARK", "user marker");
                        self.status = "Marker added to the log.".into();
                    }
                    if ui.button("Open log folder").clicked() {
                        let _ = Command::new("explorer").arg(format!("/select,{}", telemetry::log_path().display())).spawn();
                        log("EVENT", "open log folder");
                    }
                });

                ui.add_space(16.0);
                ui.separator();
                ui.label(egui::RichText::new(&self.status).color(p.text).strong());
                ui.label(egui::RichText::new(format!("Log: {}", telemetry::log_path().display())).color(p.dim).small());
            });
    }
}

fn main() -> eframe::Result {
    let exe = std::env::var("NOTECRAFT_EXE").unwrap_or_else(|_| DEFAULT_EXE.to_string());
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
            let app = App { mode: Mode::Light, exe, child: None, status: "Ready.".into() };
            app.apply_visuals(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    );
    log("EXIT", format!("diagnostic result={}", if result.is_ok() { "ok" } else { "error" }));
    result
}
