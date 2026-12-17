// NoteCraft Diagnostic (dialog test).
// Custom header (can be switched to the native title bar), a resizable Welcome dialog with
// theme support, and a diagnostics panel. Every event is logged to probe-log.txt next to the exe.
#![windows_subsystem = "windows"]

use eframe::egui::{self, Color32, RichText, Sense, Stroke, ViewportCommand, WindowLevel};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// ---------- telemetry ----------

static LOG: OnceLock<Mutex<Option<File>>> = OnceLock::new();
static START: OnceLock<Instant> = OnceLock::new();

fn log_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|d| d.join("probe-log.txt")))
        .unwrap_or_else(|| PathBuf::from("probe-log.txt"))
}

fn log_init(header: &[String]) {
    let file = OpenOptions::new().create(true).write(true).truncate(true).open(log_path()).ok();
    let _ = LOG.set(Mutex::new(file));
    for h in header {
        log("START", h.clone());
    }
}

// One line per event: wall clock (unix ms), elapsed ms since start, category, detail.
fn log(cat: &str, detail: impl AsRef<str>) {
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

// ---------- theme ----------

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Dark,
    Light,
}

struct Pal {
    bg: Color32,
    header: Color32,
    text: Color32,
    dim: Color32,
    accent: Color32,
    card: Color32,
}

fn pal(t: Theme) -> Pal {
    match t {
        Theme::Dark => Pal {
            bg: Color32::from_rgb(0x1b, 0x18, 0x22),
            header: Color32::from_rgb(0x2a, 0x22, 0x38),
            text: Color32::from_rgb(0xe8, 0xe4, 0xf0),
            dim: Color32::from_rgb(0x9a, 0x92, 0xa8),
            accent: Color32::from_rgb(0xb0, 0x8c, 0xe6),
            card: Color32::from_rgb(0x20, 0x1c, 0x2a),
        },
        Theme::Light => Pal {
            bg: Color32::from_rgb(0xf6, 0xf4, 0xfa),
            header: Color32::from_rgb(0xe9, 0xe3, 0xf5),
            text: Color32::from_rgb(0x22, 0x1d, 0x2b),
            dim: Color32::from_rgb(0x6c, 0x64, 0x78),
            accent: Color32::from_rgb(0x7a, 0x4f, 0xc4),
            card: Color32::from_rgb(0xff, 0xff, 0xff),
        },
    }
}

// ---------- app ----------

const TABS: [&str; 7] = ["File", "Home", "Insert", "Draw", "History", "Review", "View"];

struct App {
    theme: Theme,
    custom_header: bool,
    always_on_top: bool,
    resizable: bool,
    continuous: bool,
    renderer: String,         // renderer this process runs with
    pending_renderer: String, // renderer selected in the diagnostics panel
    dialog_open: bool,
    step: u32,
    tab: usize,
    last_rects: String,
    // perf telemetry
    last_perf: Instant,
    frames: u32,
    dt_sum_ms: f64,
    dt_max_ms: f64,
}

impl App {
    fn toggle_theme(&mut self) {
        self.theme = if self.theme == Theme::Dark { Theme::Light } else { Theme::Dark };
        log("THEME", if self.theme == Theme::Dark { "dark" } else { "light" });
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
            self.toggle_theme();
        }
        if ui.button("Reset dialog").clicked() {
            self.dialog_open = true;
            self.step = 0;
            log("DIALOG", "reset");
        }
        if ui.button("Add marker to log").clicked() {
            log("MARK", "user marker");
        }
        if ui.button("Open log folder").clicked() {
            let path = log_path();
            let _ = std::process::Command::new("explorer").arg(format!("/select,{}", path.display())).spawn();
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
                let _ = std::process::Command::new(exe).args(["--renderer", &self.pending_renderer]).spawn();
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

        // Custom header: drag, double-click to maximize, window buttons, theme toggle.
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
                                self.toggle_theme();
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

                // The dialog fills all remaining space, so resizing the window resizes the card too.
                if self.dialog_open {
                    egui::Frame::new()
                        .fill(p.card)
                        .stroke(Stroke::new(1.0, p.accent))
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.set_min_size(ui.available_size());
                            ui.label(RichText::new("Welcome to NoteCraft").color(p.text).strong().size(18.0));
                            ui.add_space(8.0);
                            ui.label(RichText::new("Notes as plain files, in plain folders.").color(p.text));
                            ui.add_space(8.0);
                            ui.label(RichText::new(format!("Step {} of 3", self.step + 1)).color(p.dim));
                            ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                                let next = ui.add_sized(
                                    [110.0, 32.0],
                                    egui::Button::new(RichText::new("Next").color(Color32::WHITE)).fill(p.accent),
                                );
                                if next.clicked() {
                                    self.step += 1;
                                    log("NEXT", format!("step={} rect={:?}", self.step, next.rect));
                                    if self.step >= 3 {
                                        self.dialog_open = false;
                                        log("DIALOG", "closed after step 3");
                                    }
                                }
                            });
                        });
                } else {
                    ui.label(RichText::new("Dialog closed. Use Reset dialog in the diagnostics panel.").color(p.dim));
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
    log_init(&[
        format!("NoteCraft Diagnostic v{}", env!("CARGO_PKG_VERSION")),
        format!("os={} arch={}", std::env::consts::OS, std::env::consts::ARCH),
        format!("pid={} exe={:?}", std::process::id(), std::env::current_exe().ok()),
        format!("args={:?} renderer={renderer} custom_header={custom_header}", args),
        format!("log={}", log_path().display()),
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
                dialog_open: true,
                step: 0,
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
