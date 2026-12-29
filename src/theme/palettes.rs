use super::Palette;
use crate::settings::Skin;
use egui::Color32;

fn c(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn ca(hex: u32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, a)
}

impl Palette {
    pub fn from_skin(skin: Skin, is_dark: bool) -> Self {
        match (skin, is_dark) {
            (Skin::Windows11, true) => Self::dark(),
            (Skin::Windows11, false) => Self::light(),
            (Skin::RustyFiles, true) => Self::rustyfiles_dark(),
            (Skin::RustyFiles, false) => Self::rustyfiles_light(),
            (Skin::Neon, _) => Self::neon(),
        }
    }

    pub fn from_mode(is_dark: bool) -> Self {
        Self::from_skin(Skin::Windows11, is_dark)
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

    pub fn rustyfiles_dark() -> Self {
        Self {
            dark: true,
            bg: c(0x1A1918), bg_sidebar: c(0x201F1D), bg_header: c(0x1E1D1B), bg_card: c(0x262422),
            bg_card_hover: c(0x2E2B28), bg_card_selected: c(0x33302C), bg_input: c(0x242220),
            bg_row_hover: c(0x262422), bg_row_selected: c(0x3A2A1E), bg_group: c(0x21201E),
            border: c(0x36332F), border_strong: c(0x47433E), divider: c(0x2C2A27),
            text: c(0xF5F1EC), text_secondary: c(0xC7C0B8), text_tertiary: c(0x948D85), text_disabled: c(0x625D57),
            accent: c(0xFF6A1A), accent_hover: c(0xFF8340), accent_text: c(0x1A0F08), accent_soft: ca(0xFF6A1A, 34),
            danger: c(0xFF6B5E), success: c(0x6CCB5F), warn: c(0xF5B84B),
            chart_bg: c(0x1F1E1C), chart_grid: ca(0xFFFFFF, 16),
            cpu: c(0xFF8A3D), mem: c(0xC69CFF), disk: c(0x3DD68C), net: c(0x63B3FF), gpu: c(0xF5B84B),
            heat_warm: c(0xFFB86B), heat_hot: c(0xFF5A3C),
            button_bg: c(0x2A2725), button_hover: c(0x34302D), button_border: c(0x433F3A),
            overlay: ca(0x000000, 120), shadow: ca(0x000000, 130),
            scroll_thumb: c(0x5C554E), scroll_thumb_hover: c(0x7A7168),
        }
    }

    pub fn rustyfiles_light() -> Self {
        Self {
            dark: false,
            bg: c(0xFBF8F4), bg_sidebar: c(0xF5F0EA), bg_header: c(0xF3EDE6), bg_card: c(0xFFFFFF),
            bg_card_hover: c(0xFBF6F0), bg_card_selected: c(0xFFFFFF), bg_input: c(0xFFFFFF),
            bg_row_hover: c(0xF5EFE8), bg_row_selected: c(0xFCE4D3), bg_group: c(0xF5EFE9),
            border: c(0xE7DFD6), border_strong: c(0xD2C8BD), divider: c(0xECE5DD),
            text: c(0x211D18), text_secondary: c(0x5E564D), text_tertiary: c(0x6F655B), text_disabled: c(0xB3A99F),
            accent: c(0xBC4408), accent_hover: c(0xC64C08), accent_text: c(0xFFFFFF), accent_soft: ca(0xBC4408, 26),
            danger: c(0xC42B1C), success: c(0x0F7B0F), warn: c(0x9D5D00),
            chart_bg: c(0xFFFFFF), chart_grid: ca(0x000000, 16),
            cpu: c(0xD9580B), mem: c(0x8764B8), disk: c(0x0E9B5B), net: c(0x2B7FC7), gpu: c(0xC57B00),
            heat_warm: c(0xFFB900), heat_hot: c(0xE74856),
            button_bg: c(0xFFFFFF), button_hover: c(0xFBF3EB), button_border: c(0xDCD2C7),
            overlay: ca(0x000000, 80), shadow: ca(0x000000, 45),
            scroll_thumb: c(0xCDBFB2), scroll_thumb_hover: c(0xB5A595),
        }
    }

    pub fn neon() -> Self {
        Self {
            dark: true,
            bg: c(0x0A0A14), bg_sidebar: c(0x0E0E1C), bg_header: c(0x0C0C18), bg_card: c(0x141428),
            bg_card_hover: c(0x1B1B36), bg_card_selected: c(0x20204A), bg_input: c(0x101024),
            bg_row_hover: c(0x17172E), bg_row_selected: c(0x1D2A4A), bg_group: c(0x121226),
            border: c(0x26264A), border_strong: c(0x3A3A6E), divider: c(0x1E1E3C),
            text: c(0xF2F4FF), text_secondary: c(0xB8BEE8), text_tertiary: c(0x8A90C0), text_disabled: c(0x565A85),
            accent: c(0x00E5FF), accent_hover: c(0x5CF2FF), accent_text: c(0x04121A), accent_soft: ca(0x00E5FF, 34),
            danger: c(0xFF4D7A), success: c(0x3DFFA2), warn: c(0xFFD54A),
            chart_bg: c(0x0D0D1E), chart_grid: ca(0x00E5FF, 22),
            cpu: c(0x00E5FF), mem: c(0xFF3FD8), disk: c(0x7CFF6B), net: c(0xFFB84D), gpu: c(0xB06BFF),
            heat_warm: c(0xFFE066), heat_hot: c(0xFF3F8E),
            button_bg: c(0x16162E), button_hover: c(0x1F1F44), button_border: c(0x2E2E5E),
            overlay: ca(0x050510, 140), shadow: ca(0x000000, 150),
            scroll_thumb: c(0x3A3A70), scroll_thumb_hover: c(0x5C5CB0),
        }
    }
}
