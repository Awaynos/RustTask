mod buttons;
mod charts;
mod icons;
mod menu;
mod search;

pub use buttons::{button, icon_button, ButtonStyle};
pub use charts::{draw_chart, draw_sparkline, ChartOpts};
pub use icons::{draw_icon, Icon};
pub use menu::{draw_badge, draw_pill, menu_frame, menu_item, popup_menu, MenuEntry, MenuResult};
pub use search::{search_box, search_box_focus, search_field_id, search_focused};

pub(crate) use buttons::{button_ex, button_width};

use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Color32, FontId, Galley, Painter};
use std::sync::Arc;

pub(crate) fn trunc_galley(painter: &Painter, text: &str, font: FontId, color: Color32, max_w: f32) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    job.append(text, 0.0, TextFormat { font_id: font, color, ..Default::default() });
    job.wrap = TextWrapping::truncate_at_width(max_w.max(0.0));
    painter.layout_job(job)
}
