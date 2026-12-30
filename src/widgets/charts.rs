use crate::model::HISTORY_LEN;
use crate::theme::Palette;
use egui::{pos2, Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

#[derive(Clone, Copy, Debug)]
pub struct ChartOpts {
    pub frame: bool,
    pub grid: bool,
    pub area: bool,
    pub right_align: bool,
    pub stroke_w: f32,
    pub fill_alpha: u8,
}

impl Default for ChartOpts {
    fn default() -> Self {
        Self { frame: true, grid: true, area: true, right_align: true, stroke_w: 1.5, fill_alpha: 44 }
    }
}

pub fn draw_chart(painter: &Painter, rect: Rect, p: &Palette, values: &[f32], max: f32, color: Color32, opts: ChartOpts) {
    if !rect.is_finite() || rect.width() < 2.0 || rect.height() < 2.0 {
        return;
    }
    let clip = rect.intersect(painter.clip_rect());
    if clip.width() < 1.0 || clip.height() < 1.0 {
        return;
    }
    let painter = &painter.with_clip_rect(clip);
    let radius = CornerRadius::same(6);
    if opts.frame {
        painter.rect_filled(rect, radius, p.chart_bg);
        painter.rect_stroke(rect, radius, Stroke::new(1.0_f32, p.border), StrokeKind::Inside);
    }
    let inner = if opts.frame { rect.shrink(1.0) } else { rect };
    if inner.width() < 1.0 || inner.height() < 1.0 {
        return;
    }
    if opts.grid {
        let grid = Stroke::new(1.0_f32, p.chart_grid);
        for i in 1..5 {
            let y = inner.top() + inner.height() * i as f32 / 5.0;
            if y > inner.top() + 0.5 && y < inner.bottom() - 0.5 {
                painter.line_segment([pos2(inner.left(), y), pos2(inner.right(), y)], grid);
            }
        }
        for i in 1..10 {
            let x = inner.left() + inner.width() * i as f32 / 10.0;
            if x > inner.left() + 0.5 && x < inner.right() - 0.5 {
                painter.line_segment([pos2(x, inner.top()), pos2(x, inner.bottom())], grid);
            }
        }
    }
    if values.is_empty() || !max.is_finite() || max <= 0.0 {
        return;
    }
    let n = values.len().min(HISTORY_LEN);
    let slice = &values[values.len() - n..];
    let (step, first_x) = if opts.right_align {
        let step = inner.width() / (HISTORY_LEN.max(2) as f32 - 1.0);
        (step, inner.right() - (n as f32 - 1.0) * step)
    } else if n > 1 {
        (inner.width() / (n as f32 - 1.0), inner.left())
    } else {
        (0.0, inner.left())
    };
    let pts: Vec<Pos2> = slice
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let val = if v.is_finite() { v.clamp(0.0, max) } else { 0.0 };
            let x = first_x + i as f32 * step;
            let y = inner.bottom() - (val / max) * inner.height();
            pos2(x, y.clamp(inner.top(), inner.bottom()))
        })
        .collect();
    if pts.len() == 1 {
        let r = (opts.stroke_w * 1.2).max(1.5);
        let x = if opts.right_align {
            let x = inner.right() - r - 1.5;
            if x < inner.left() + r { inner.left() + r } else { x }
        } else {
            pts[0].x
        };
        painter.circle_filled(pos2(x, pts[0].y), r, color);
        return;
    }
    if opts.area {
        let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), opts.fill_alpha);
        let bottom = inner.bottom();
        let mut mesh = Mesh::default();
        mesh.reserve_vertices(pts.len() * 2);
        mesh.reserve_triangles((pts.len() - 1) * 2);
        for (i, pt) in pts.iter().enumerate() {
            let base = mesh.vertices.len() as u32;
            mesh.colored_vertex(pos2(pt.x, pt.y.min(bottom)), fill);
            mesh.colored_vertex(pos2(pt.x, bottom), fill);
            if i > 0 {
                mesh.add_triangle(base - 2, base - 1, base);
                mesh.add_triangle(base - 1, base + 1, base);
            }
        }
        painter.add(Shape::mesh(mesh));
    }
    painter.add(Shape::line(pts, Stroke::new(opts.stroke_w, color)));
}

pub fn draw_sparkline(painter: &Painter, rect: Rect, p: &Palette, color: Color32, values: &[f32], max: f32) {
    draw_chart(
        painter,
        rect,
        p,
        values,
        max,
        color,
        ChartOpts { frame: false, grid: false, area: true, right_align: true, stroke_w: 1.2, fill_alpha: 36 },
    );
}
