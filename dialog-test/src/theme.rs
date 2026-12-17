// Light and Dark palettes shared by the main window and the tests.
use eframe::egui::Color32;

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    pub fn toggled(self) -> Theme {
        match self {
            Theme::Dark => Theme::Light,
            Theme::Light => Theme::Dark,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        }
    }
}

pub struct Pal {
    pub bg: Color32,
    pub header: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub card: Color32,
}

pub fn pal(t: Theme) -> Pal {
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
