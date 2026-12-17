//! Shared core of the NoteCraft diagnostic. Leaf crate: it never depends on NoteCraft's crates.
//! `theme` is a copy of NoteCraft's `crates/ui-egui/src/theme.rs` (one line removed for egui 0.38).
pub mod telemetry;
pub mod theme;
