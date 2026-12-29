use super::Palette;
use egui::Color32;

fn c(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn ca(hex: u32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, a)
}

impl Palette {
    pub fn from_mode(is_dark: bool) -> Self {
        if is_dark { Self::dark() } else { Self::light() }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            bg: c(0x202020), bg_sidebar: c(0x272727), bg_header: c(0x262626), bg_card: c(0x2C2C2C),
            bg_card_hover: c(0x333333), bg_card_selected: c(0x383838), bg_input: c(0x2B2B2B),
            bg_row_hover: c(0x2D2D2D), bg_row_selected: c(0x26384A), bg_group: c(0x2A2A2A),
            border: c(0x3D3D3D), border_strong: c(0x4A4A4A), divider: c(0x363636),
            text: c(0xFFFFFF), text_secondary: c(0xC9C9C9), text_tertiary: c(0x9C9C9C), text_disabled: c(0x6A6A6A),
            accent: c(0x60CDFF), accent_hover: c(0x7CD8FF), accent_text: c(0x000000), accent_soft: ca(0x60CDFF, 28),
            danger: c(0xFF6B6B), success: c(0x6CCB5F), warn: c(0xF5B84B),
            chart_bg: c(0x242424), chart_grid: ca(0xFFFFFF, 16),
            cpu: c(0x4CC2FF), mem: c(0xB48EFF), disk: c(0x3DD68C), net: c(0xFF8A65), gpu: c(0xF5B84B),
            heat_warm: c(0xFFC83D), heat_hot: c(0xFF5A52),
            button_bg: c(0x2D2D2D), button_hover: c(0x3A3A3A), button_border: c(0x454545),
            overlay: ca(0x000000, 110), shadow: ca(0x000000, 120),
            scroll_thumb: c(0x5A5A5A), scroll_thumb_hover: c(0x7A7A7A),
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            bg: c(0xFAFAFA), bg_sidebar: c(0xF3F3F3), bg_header: c(0xF3F3F3), bg_card: c(0xFFFFFF),
            bg_card_hover: c(0xF5F5F5), bg_card_selected: c(0xFFFFFF), bg_input: c(0xFFFFFF),
            bg_row_hover: c(0xF0F0F0), bg_row_selected: c(0xDCEBFA), bg_group: c(0xF1F1F1),
            border: c(0xE3E3E3), border_strong: c(0xCFCFCF), divider: c(0xE8E8E8),
            text: c(0x1B1B1B), text_secondary: c(0x5A5A5A), text_tertiary: c(0x6B6B6B), text_disabled: c(0xA8A8A8),
            accent: c(0x0067C0), accent_hover: c(0x1975C5), accent_text: c(0xFFFFFF), accent_soft: ca(0x0067C0, 26),
            danger: c(0xC42B1C), success: c(0x0F7B0F), warn: c(0x9D5D00),
            chart_bg: c(0xFFFFFF), chart_grid: ca(0x000000, 16),
            cpu: c(0x0078D4), mem: c(0x8764B8), disk: c(0x0E9B5B), net: c(0xD83B01), gpu: c(0xC57B00),
            heat_warm: c(0xFFB900), heat_hot: c(0xE74856),
            button_bg: c(0xFFFFFF), button_hover: c(0xF5F5F5), button_border: c(0xD6D6D6),
            overlay: ca(0x000000, 80), shadow: ca(0x000000, 45),
            scroll_thumb: c(0xC1C1C1), scroll_thumb_hover: c(0xA0A0A0),
        }
    }
}
