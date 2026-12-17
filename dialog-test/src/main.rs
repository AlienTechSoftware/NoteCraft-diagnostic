// NoteCraft Diagnostic: the main test window.
// Custom header (switchable to the native title bar), a diagnostics panel with switches, and a
// Tests menu. The first-time use dialog is a separate test (first_time.rs), opened from the menu.
// Telemetry goes to probe-log.txt next to the exe (telemetry.rs).
#![windows_subsystem = "windows"]

mod first_time;
mod telemetry;
mod theme;

use eframe::egui::{self, RichText, Sense, ViewportCommand, WindowLevel};
use first_time::FirstTime;
use std::process::Command;
use std::time::{Duration, Instant};
use telemetry::log;
use theme::{pal, Pal, Theme};

const TABS: [&str; 7] = ["File", "Home", "Insert", "Draw", "History", "Review", "View"];

struct App {
    theme: Theme,
    custom_header: bool,
    always_on_top: bool,
    resizable: bool,
    continuous: bool,
    renderer: String,         // renderer this process runs with
    pending_renderer: String, // renderer selected in the diagnostics panel
    first_time: FirstTime,
    tab: usize,
    last_rects: String,
    // perf telemetry
    last_perf: Instant,
    frames: u32,
    dt_sum_ms: f64,
    dt_max_ms: f64,
}

impl App {
    fn set_theme(&mut self, t: Theme) {
        self.theme = t;
        log("THEME", t.name());
    }

    fn open_first_time(&mut self) {
        self.first_time.start();
    }

    fn tests_menu(&mut self, ui: &mut egui::Ui, p: &Pal) {
        ui.menu_button(RichText::new("Tests").color(p.dim), |ui| {
            if ui.button("First-time use dialog").clicked() {
                self.open_first_time();
                ui.close();
            }
        });
    }

    fn diagnostics(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, p: &Pal) {
        ui.label(RichText::new("Diagnostics").color(p.text).strong().size(15.0));
        ui.add_space(6.0);

        let (inner, scale) = ctx.input(|i| (i.viewport().inner_rect, i.pixels_per_point));
        ui.label(RichText::new(format!("renderer: {}", self.renderer)).color(p.dim));
        ui.label(RichText::new(format!("inner: {}", inner.map(|r| format!("{:.0}x{:.0}", r.width(), r.height())).unwrap_or_default())).color(p.dim));
        ui.label(RichText::new(format!("scale: {scale:.2}")).color(p.dim));
        ui.add_space(10.0);

        if ui.checkbox(&mut self.custom_header, "Custom header").changed() {
            ctx.send_viewport_cmd(ViewportCommand::Decorations(!self.custom_header));
            log("SETTING", format!("custom_header={} (decorations={})", self.custom_header, !self.custom_header));
        }
        if ui.checkbox(&mut self.always_on_top, "Always on top").changed() {
            let level = if self.always_on_top { WindowLevel::AlwaysOnTop } else { WindowLevel::Normal };
            ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
            log("SETTING", format!("always_on_top={}", self.always_on_top));
        }
        if ui.checkbox(&mut self.resizable, "Resizable").changed() {
            ctx.send_viewport_cmd(ViewportCommand::Resizable(self.resizable));
            log("SETTING", format!("resizable={}", self.resizable));
        }
        if ui.checkbox(&mut self.continuous, "Continuous repaint").changed() {
            log("SETTING", format!("continuous_repaint={}", self.continuous));
        }
        ui.add_space(8.0);

        if ui.button(if self.theme == Theme::Dark { "Switch to Light" } else { "Switch to Dark" }).clicked() {
            self.set_theme(self.theme.toggled());
        }
        if ui.button("Run first-time dialog").clicked() {
            self.open_first_time();
        }
        if ui.button("Add marker to log").clicked() {
            log("MARK", "user marker");
        }
        if ui.button("Open log folder").clicked() {
            let _ = Command::new("explorer").arg(format!("/select,{}", telemetry::log_path().display())).spawn();
            log("EVENT", "open log folder");
        }

        ui.add_space(10.0);
        ui.label(RichText::new("Renderer (restarts app)").color(p.dim));
        ui.horizontal(|ui| {
            ui.radio_value(&mut self.pending_renderer, "wgpu".to_string(), "wgpu");
            ui.radio_value(&mut self.pending_renderer, "glow".to_string(), "glow");
        });
        if self.pending_renderer != self.renderer && ui.button("Restart with selected renderer").clicked() {
            log("RESTART", format!("{} -> {}", self.renderer, self.pending_renderer));
            if let Ok(exe) = std::env::current_exe() {
                let _ = Command::new(exe).args(["--renderer", &self.pending_renderer]).spawn();
            }
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (outer, inner, max, scale, close_req) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.inner_rect, v.maximized, i.pixels_per_point, v.close_requested())
        });
        let rects = format!("outer={outer:?} inner={inner:?} maximized={max:?} scale={scale:.2}");
        if rects != self.last_rects {
            log("RECT", &rects);
            self.last_rects = rects;
        }
        if close_req {
            log("CLOSE", "close requested");
        }

        // Frame timing, once every 5 s.
        let dt_ms = ctx.input(|i| i.stable_dt) as f64 * 1000.0;
        self.frames += 1;
        self.dt_sum_ms += dt_ms;
        self.dt_max_ms = self.dt_max_ms.max(dt_ms);
        if self.last_perf.elapsed() >= Duration::from_secs(5) {
            let avg = self.dt_sum_ms / self.frames.max(1) as f64;
            log(
                "PERF",
                format!("frames={} avg_ms={:.2} max_ms={:.2} fps={:.1}", self.frames, avg, self.dt_max_ms, 1000.0 / avg.max(0.001)),
            );
            self.frames = 0;
            self.dt_sum_ms = 0.0;
            self.dt_max_ms = 0.0;
            self.last_perf = Instant::now();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let p = pal(self.theme);

        if self.continuous {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        if ctx.input(|i| i.pointer.primary_clicked()) {
            let pos = ctx.input(|i| i.pointer.interact_pos());
            log("CLICK", format!("pointer={pos:?}"));
        }

        // Custom header: drag, double-click to maximize, Tests menu, window buttons, theme toggle.
        if self.custom_header {
            egui::Panel::top("title")
                .exact_size(30.0)
                .frame(egui::Frame::new().fill(p.header).inner_margin(egui::Margin::symmetric(8, 0)))
                .show(ui, |ui| {
                    let band = ui.max_rect();
                    let drag = ui.interact(band, ui.scope_id().with("drag"), Sense::click_and_drag());
                    if drag.double_clicked() {
                        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
                        log("HEADER", format!("double-click maximize={}", !max));
                    } else if drag.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                        log("HEADER", "drag start");
                    }
                    ui.horizontal_centered(|ui| {
                        ui.label(RichText::new("NoteCraft").color(p.text).strong());
                        ui.add_space(8.0);
                        ui.label(RichText::new("Diagnostic").color(p.dim));
                        ui.add_space(8.0);
                        self.tests_menu(ui, &p);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new(RichText::new("X").color(p.text)).frame(false)).clicked() {
                                log("CLOSE", "header X clicked");
                                ctx.send_viewport_cmd(ViewportCommand::Close);
                            }
                            let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                            if ui.add(egui::Button::new(RichText::new(if max { "R" } else { "[]" }).color(p.text)).frame(false)).clicked() {
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
                                log("HEADER", format!("maximize={}", !max));
                            }
                            if ui.add(egui::Button::new(RichText::new("-").color(p.text)).frame(false)).clicked() {
                                log("HEADER", "minimize");
                                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                            }
                            let moon = if self.theme == Theme::Dark { "Light" } else { "Dark" };
                            if ui.add(egui::Button::new(RichText::new(moon).color(p.dim)).frame(false)).clicked() {
                                self.set_theme(self.theme.toggled());
                            }
                        });
                    });
                });

            egui::Panel::top("tabs")
                .exact_size(26.0)
                .frame(egui::Frame::new().fill(p.header).inner_margin(egui::Margin::symmetric(8, 0)))
                .show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        for (i, name) in TABS.iter().enumerate() {
                            let color = if i == self.tab { p.accent } else { p.dim };
                            if ui.add(egui::Button::new(RichText::new(*name).color(color)).frame(false)).clicked() {
                                self.tab = i;
                                log("TAB", *name);
                            }
                        }
                    });
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(egui::Margin::same(12)))
            .show(ui, |ui| {
                egui::Panel::right("diag")
                    .exact_size(260.0)
                    .frame(egui::Frame::new().fill(p.header).inner_margin(egui::Margin::same(12)))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| self.diagnostics(ui, &ctx, &p));
                    });

                if self.first_time.open {
                    self.first_time.ui(ui, &p);
                } else {
                    ui.label(RichText::new("No test running. Open Tests > First-time use dialog.").color(p.dim));
                }
            });
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let renderer = args
        .windows(2)
        .find(|w| w[0] == "--renderer")
        .map(|w| w[1].clone())
        .unwrap_or_else(|| "wgpu".to_string());

    let custom_header = true;
    telemetry::init(&[
        format!("NoteCraft Diagnostic v{}", env!("CARGO_PKG_VERSION")),
        format!("os={} arch={}", std::env::consts::OS, std::env::consts::ARCH),
        format!("pid={} exe={:?}", std::process::id(), std::env::current_exe().ok()),
        format!("args={:?} renderer={renderer} custom_header={custom_header}", args),
        format!("log={}", telemetry::log_path().display()),
    ]);
    std::panic::set_hook(Box::new(|info| log("PANIC", info.to_string())));

    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([1000.0, 640.0])
        .with_min_inner_size([520.0, 360.0])
        .with_decorations(!custom_header)
        .with_title("NoteCraft Diagnostic");
    let options = eframe::NativeOptions {
        viewport,
        renderer: if renderer == "glow" { eframe::Renderer::Glow } else { eframe::Renderer::Wgpu },
        ..Default::default()
    };

    let result = eframe::run_native(
        "NoteCraft Diagnostic",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(App {
                theme: Theme::Dark,
                custom_header,
                always_on_top: false,
                resizable: true,
                continuous: false,
                renderer: renderer.clone(),
                pending_renderer: renderer.clone(),
                first_time: FirstTime::default(),
                tab: 1,
                last_rects: String::new(),
                last_perf: Instant::now(),
                frames: 0,
                dt_sum_ms: 0.0,
                dt_max_ms: 0.0,
            }))
        }),
    );
    log("EXIT", format!("result={}", if result.is_ok() { "ok" } else { "error" }));
    result
}
