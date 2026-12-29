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

pub fn load_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let dir = std::path::Path::new("C:\\Windows\\Fonts");
    let load = |fonts: &mut FontDefinitions, key: &str, file: &str| -> bool {
        match std::fs::read(dir.join(file)) {
            Ok(bytes) => {
                fonts.font_data.insert(key.to_owned(), Arc::new(FontData::from_owned(bytes)));
                true
            }
            Err(_) => false,
        }
    };
    let reg = load(&mut fonts, "seg-regular", "segoeui.ttf");
    let semi = load(&mut fonts, "seg-semibold", "seguisb.ttf");
    let bold = load(&mut fonts, "seg-bold", "segoeuib.ttf");
    let light = load(&mut fonts, "seg-light", "segoeuil.ttf");
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let build = |primary: Option<&str>| -> Vec<String> {
        let mut v = Vec::with_capacity(fallback.len() + 2);
        if let Some(p) = primary {
            v.push(p.to_owned());
        }
        for f in &fallback {
            if !v.contains(f) {
                v.push(f.clone());
            }
        }
        v
    };
    if reg {
        fonts.families.insert(FontFamily::Proportional, build(Some("seg-regular")));
    }
    let named = |cands: &[(&str, bool)]| -> Vec<String> { build(cands.iter().find(|(_, ok)| *ok).map(|(k, _)| *k)) };
    fonts.families.insert(
        FontFamily::Name("semibold".into()),
        named(&[("seg-semibold", semi), ("seg-bold", bold), ("seg-regular", reg)]),
    );
    fonts.families.insert(
        FontFamily::Name("bold".into()),
        named(&[("seg-bold", bold), ("seg-semibold", semi), ("seg-regular", reg)]),
    );
    fonts.families.insert(
        FontFamily::Name("light".into()),
        named(&[("seg-light", light), ("seg-regular", reg), ("seg-semibold", semi)]),
    );
    ctx.set_fonts(fonts);
}

pub fn f_reg(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn f_semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn f_bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn f_light(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("light".into()))
}

pub fn apply(ctx: &egui::Context, p: &Palette) {
    let mut v = if p.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.bg_card;
    v.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_shadow = Shadow { offset: [0, 6], blur: 24, spread: 0, color: p.shadow };
    v.popup_shadow = Shadow { offset: [0, 4], blur: 16, spread: 0, color: p.shadow };
    v.extreme_bg_color = p.bg_input;
    v.faint_bg_color = p.bg_group;
    v.text_edit_bg_color = Some(p.bg_input);
    v.override_text_color = Some(p.text);
    v.weak_text_color = Some(p.text_tertiary);
    v.warn_fg_color = p.warn;
    v.error_fg_color = p.danger;
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);
    v.hyperlink_color = p.accent;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(5);
    v.widgets.inactive.bg_fill = p.button_bg;
    v.widgets.inactive.weak_bg_fill = p.button_bg;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.button_border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.scroll_thumb);
    v.widgets.inactive.corner_radius = CornerRadius::same(5);
    v.widgets.hovered.bg_fill = p.button_hover;
    v.widgets.hovered.weak_bg_fill = p.button_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.scroll_thumb_hover);
    v.widgets.hovered.corner_radius = CornerRadius::same(5);
    v.widgets.active.bg_fill = p.accent_soft;
    v.widgets.active.weak_bg_fill = p.accent_soft;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.scroll_thumb_hover);
    v.widgets.active.corner_radius = CornerRadius::same(5);
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size.y = 28.0_f32;
        s.spacing.scroll = egui::style::ScrollStyle {
            floating: true,
            foreground_color: true,
            bar_width: 8.0_f32,
            floating_width: 4.0_f32,
            floating_allocated_width: 0.0,
            handle_min_length: 24.0_f32,
            bar_inner_margin: 2.0_f32,
            bar_outer_margin: 0.0,
            dormant_background_opacity: 0.0,
            active_background_opacity: 0.0,
            interact_background_opacity: 0.25,
            dormant_handle_opacity: 0.55,
            active_handle_opacity: 0.85,
            interact_handle_opacity: 1.0,
            ..egui::style::ScrollStyle::floating()
        };
        s.text_styles.insert(egui::TextStyle::Body, f_reg(13.5));
        s.text_styles.insert(egui::TextStyle::Button, f_reg(13.0));
        s.text_styles.insert(egui::TextStyle::Small, f_reg(11.5));
        s.text_styles.insert(egui::TextStyle::Heading, f_semi(20.0));
        s.text_styles.insert(egui::TextStyle::Monospace, FontId::monospace(13.0));
    });
}
