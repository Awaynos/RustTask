mod palettes;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, Visuals};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::System => "system",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "system" => Some(ThemeMode::System),
            "light" => Some(ThemeMode::Light),
            "dark" => Some(ThemeMode::Dark),
            _ => None,
        }
    }

    pub fn label_ru(self) -> &'static str {
        match self {
            ThemeMode::System => "Системная",
            ThemeMode::Light => "Светлая",
            ThemeMode::Dark => "Тёмная",
        }
    }

    pub fn resolve(self) -> bool {
        match self {
            ThemeMode::System => !crate::win::system_uses_light_theme().unwrap_or(false),
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub bg_sidebar: Color32,
    pub bg_header: Color32,
    pub bg_card: Color32,
    pub bg_card_hover: Color32,
    pub bg_card_selected: Color32,
    pub bg_input: Color32,
    pub bg_row_hover: Color32,
    pub bg_row_selected: Color32,
    pub bg_group: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub divider: Color32,
    pub text: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
    pub text_disabled: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_text: Color32,
    pub accent_soft: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub warn: Color32,
    pub chart_bg: Color32,
    pub chart_grid: Color32,
    pub cpu: Color32,
    pub mem: Color32,
    pub disk: Color32,
    pub net: Color32,
    pub gpu: Color32,
    pub heat_warm: Color32,
    pub heat_hot: Color32,
    pub button_bg: Color32,
    pub button_hover: Color32,
    pub button_border: Color32,
    pub overlay: Color32,
    pub shadow: Color32,
    pub scroll_thumb: Color32,
    pub scroll_thumb_hover: Color32,
}

pub fn with_alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn mix_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}

impl Palette {
    pub fn heat(&self, base: Color32, t: f32) -> Color32 {
        if !(t > 0.03) {
            return base;
        }
        let k = t.clamp(0.0, 1.0);
        let e = k.powf(0.8);
        let tint = mix_color(self.heat_warm, self.heat_hot, ((e - 0.22) / 0.62).clamp(0.0, 1.0));
        let a = (if self.dark { 0.62 } else { 0.58 }) * e;
        mix_color(base, tint, a)
    }

    pub fn danger_soft(&self) -> Color32 {
        with_alpha(self.danger, if self.dark { 40 } else { 28 })
    }

    pub fn success_soft(&self) -> Color32 {
        with_alpha(self.success, if self.dark { 40 } else { 28 })
    }
}
