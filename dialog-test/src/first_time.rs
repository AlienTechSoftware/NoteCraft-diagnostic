// First-time use test: the Welcome dialog a new user sees. Opened from Tests > First-time use dialog.
// Self-contained: only needs the palette and telemetry. Remove this file and its menu entry to drop the test.
use crate::telemetry::log;
use crate::theme::Pal;
use eframe::egui::{self, Color32, RichText, Stroke};

pub const STEPS: u32 = 3;

#[derive(Default)]
pub struct FirstTime {
    pub open: bool,
    pub step: u32,
}

impl FirstTime {
    pub fn start(&mut self) {
        self.open = true;
        self.step = 0;
        log("FIRSTRUN", "started");
    }

    pub fn finish(&mut self, how: &str) {
        self.open = false;
        log("FIRSTRUN", format!("ended how={how} step={}", self.step));
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, p: &Pal) {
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
                ui.label(RichText::new(format!("Step {} of {STEPS}", self.step + 1)).color(p.dim));

                ui.with_layout(egui::Layout::bottom_up(egui::Align::Max), |ui| {
                    ui.horizontal(|ui| {
                        if ui.add_sized([110.0, 32.0], egui::Button::new(RichText::new("Next").color(Color32::WHITE)).fill(p.accent)).clicked() {
                            self.step += 1;
                            log("FIRSTRUN", format!("next step={}", self.step));
                            if self.step >= STEPS {
                                self.finish("completed");
                            }
                        }
                        if ui.add_sized([110.0, 32.0], egui::Button::new(RichText::new("Cancel").color(p.text))).clicked() {
                            self.finish("cancelled");
                        }
                    });
                });
            });
    }
}
