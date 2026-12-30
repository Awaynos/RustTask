use egui::{pos2, vec2, Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Menu,
    Grid,
    Pulse,
    Clock,
    Startup,
    Users,
    List,
    Services,
    Gear,
    Search,
    Plus,
    Close,
    Leaf,
    More,
    ChevronRight,
    ChevronDown,
    ChevronLeft,
    Play,
    Stop,
    Restart,
    Sun,
    Moon,
    Warning,
    Refresh,
    Tree,
    Check,
    Cpu,
    Memory,
    Disk,
    Network,
    Gpu,
    Up,
    Down,
    Folder,
}

struct Geo {
    c: Pos2,
    h: f32,
    color: Color32,
    w: f32,
}

impl Geo {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.c.x + x * self.h, self.c.y + y * self.h)
    }

    fn line(&self, painter: &Painter, a: Pos2, b: Pos2) {
        self.line_w(painter, a, b, self.w);
    }

    fn line_w(&self, painter: &Painter, a: Pos2, b: Pos2, w: f32) {
        painter.line_segment([a, b], Stroke::new(w, self.color));
        painter.circle_filled(a, w * 0.5, self.color);
        painter.circle_filled(b, w * 0.5, self.color);
    }

    fn path(&self, painter: &Painter, pts: &[Pos2], closed: bool) {
        self.path_w(painter, pts, closed, self.w);
    }

    fn path_w(&self, painter: &Painter, pts: &[Pos2], closed: bool, w: f32) {
        if pts.len() < 2 {
            return;
        }
        let stroke = Stroke::new(w, self.color);
        if closed {
            painter.add(Shape::closed_line(pts.to_vec(), stroke));
        } else {
            painter.add(Shape::line(pts.to_vec(), stroke));
        }
        let r = w * 0.5;
        for pt in pts {
            painter.circle_filled(*pt, r, self.color);
        }
    }

    fn circle(&self, painter: &Painter, center: Pos2, r: f32) {
        painter.circle_stroke(center, r, Stroke::new(self.w, self.color));
    }

    fn dot(&self, painter: &Painter, center: Pos2, r: f32) {
        painter.circle_filled(center, r, self.color);
    }

    fn rad(&self, k: f32) -> u8 {
        (self.h * k).round().clamp(1.0, 4.0) as u8
    }
}

fn arc(c: Pos2, r: f32, a0: f32, a1: f32, n: usize) -> Vec<Pos2> {
    let n = n.max(2);
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            pos2(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect()
}

fn ellipse(c: Pos2, rx: f32, ry: f32, a0: f32, a1: f32, n: usize) -> Vec<Pos2> {
    let n = n.max(2);
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            pos2(c.x + rx * a.cos(), c.y + ry * a.sin())
        })
        .collect()
}

fn qbez(a: Pos2, c: Pos2, b: Pos2, n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            pos2(u * u * a.x + 2.0 * u * t * c.x + t * t * b.x, u * u * a.y + 2.0 * u * t * c.y + t * t * b.y)
        })
        .collect()
}

pub fn draw_icon(painter: &Painter, icon: Icon, center: Pos2, size: f32, color: Color32, stroke_w: f32) {
    if size < 2.0 || color.a() == 0 {
        return;
    }
    let g = Geo { c: center, h: size * 0.5, color, w: stroke_w.max(0.8) };
    match icon {
        Icon::Menu => {
            for y in [-0.55, 0.0, 0.55] {
                g.line(painter, g.p(-0.78, y), g.p(0.78, y));
            }
        }
        Icon::Grid => {
            let side = g.h * 0.62;
            let rad = CornerRadius::same(g.rad(0.13));
            for sx in [-1.0_f32, 1.0] {
                for sy in [-1.0_f32, 1.0] {
                    let r = Rect::from_center_size(g.p(sx * 0.43, sy * 0.43), Vec2::splat(side));
                    painter.rect_filled(r, rad, color);
                }
            }
        }
        Icon::Pulse => {
            let pts = [
                g.p(-0.86, 0.08),
                g.p(-0.48, 0.08),
                g.p(-0.26, -0.62),
                g.p(-0.02, 0.66),
                g.p(0.22, -0.32),
                g.p(0.4, 0.08),
                g.p(0.86, 0.08),
            ];
            g.path(painter, &pts, false);
        }
        Icon::Clock => {
            g.circle(painter, g.c, g.h * 0.78);
            g.path(painter, &[g.c, g.p(0.0, -0.42)], false);
            g.path(painter, &[g.c, g.p(0.34, 0.2)], false);
        }
        Icon::Startup => {
            let pts = arc(g.p(0.0, 0.3), g.h * 0.76, PI * 0.86, PI * 2.14, 20);
            g.path(painter, &pts, false);
            g.line(painter, g.p(0.0, 0.32), g.p(0.36, -0.26));
            g.dot(painter, g.p(0.0, 0.32), (g.h * 0.11).max(g.w * 0.7));
        }
        Icon::Users => {
            g.circle(painter, g.p(-0.2, -0.36), g.h * 0.26);
            let body = arc(g.p(-0.2, 0.86), g.h * 0.55, PI * 1.1, PI * 1.9, 14);
            g.path(painter, &body, false);
            g.circle(painter, g.p(0.44, -0.3), g.h * 0.22);
            let body2 = arc(g.p(0.42, 0.86), g.h * 0.48, PI * 1.52, PI * 1.95, 8);
            g.path(painter, &body2, false);
        }
        Icon::List => {
            for y in [-0.55, 0.0, 0.55] {
                let br = (g.w * 0.68).max(1.0);
                g.dot(painter, g.p(-0.68, y), br);
                g.line(painter, g.p(-0.36, y), g.p(0.82, y));
            }
        }
        Icon::Services => {
            for (y, kx) in [(-0.56, -0.32), (0.0, 0.34), (0.56, -0.12)] {
                g.line(painter, g.p(-0.82, y), g.p(0.82, y));
                g.dot(painter, g.p(kx, y), (g.h * 0.2).clamp(1.7, 2.8));
            }
        }
        Icon::Gear => {
            let r = g.h * 0.46;
            g.circle(painter, g.c, r);
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0 + TAU / 16.0;
                let d = vec2(a.cos(), a.sin());
                g.line_w(painter, g.c + d * (r + g.h * 0.02), g.c + d * (g.h * 0.84), g.w * 1.8);
            }
            g.circle(painter, g.c, g.h * 0.17);
        }
        Icon::Search => {
            g.circle(painter, g.p(-0.14, -0.14), g.h * 0.54);
            g.line_w(painter, g.p(0.26, 0.26), g.p(0.76, 0.76), g.w * 1.25);
        }
        Icon::Plus => {
            g.line(painter, g.p(-0.72, 0.0), g.p(0.72, 0.0));
            g.line(painter, g.p(0.0, -0.72), g.p(0.0, 0.72));
        }
        Icon::Close => {
            g.line(painter, g.p(-0.62, -0.62), g.p(0.62, 0.62));
            g.line(painter, g.p(0.62, -0.62), g.p(-0.62, 0.62));
        }
        Icon::Leaf => {
            let tip = g.p(0.7, -0.7);
            let base = g.p(-0.64, 0.64);
            let mut outline = qbez(tip, g.p(-0.74, -0.74), base, 10);
            let back = qbez(base, g.p(0.74, 0.74), tip, 10);
            outline.extend_from_slice(&back[1..]);
            g.path(painter, &outline, true);
            g.line(painter, g.p(-0.5, 0.5), g.p(0.42, -0.42));
            g.line(painter, base, g.p(-0.86, 0.86));
        }
        Icon::More => {
            let r = (g.h * 0.17).clamp(1.3, 3.2);
            for x in [-0.58, 0.0, 0.58] {
                g.dot(painter, g.p(x, 0.0), r);
            }
        }
        Icon::ChevronRight => g.path(painter, &[g.p(-0.3, -0.56), g.p(0.28, 0.0), g.p(-0.3, 0.56)], false),
        Icon::ChevronLeft => g.path(painter, &[g.p(0.3, -0.56), g.p(-0.28, 0.0), g.p(0.3, 0.56)], false),
        Icon::ChevronDown => g.path(painter, &[g.p(-0.56, -0.3), g.p(0.0, 0.28), g.p(0.56, -0.3)], false),
        Icon::Play => {
            let pts = vec![g.p(-0.46, -0.62), g.p(0.68, 0.0), g.p(-0.46, 0.62)];
            painter.add(Shape::convex_polygon(pts.clone(), color, Stroke::NONE));
            g.path_w(painter, &pts, true, g.w * 0.8);
        }
        Icon::Stop => {
            let r = Rect::from_center_size(g.c, Vec2::splat(g.h * 1.12));
            painter.rect_filled(r, CornerRadius::same(g.rad(0.16)), color);
        }
        Icon::Restart | Icon::Refresh => {
            let r = g.h * 0.68;
            let a0 = PI * 1.72;
            let a1 = PI * 3.44;
            let pts = arc(g.c, r, a0, a1, 26);
            let tip = pts[0];
            g.path(painter, &pts, false);
            let dir = vec2(-a0.sin(), a0.cos());
            let perp = vec2(-dir.y, dir.x);
            let wing = r * 0.52;
            let a = tip - dir * wing + perp * wing * 0.8;
            let b = tip - dir * wing - perp * wing * 0.8;
            g.path(painter, &[a, tip, b], false);
        }
        Icon::Sun => {
            g.circle(painter, g.c, g.h * 0.34);
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                g.line(painter, g.c + d * (g.h * 0.56), g.c + d * (g.h * 0.84));
            }
        }
        Icon::Moon => {
            let c1 = g.p(-0.05, 0.02);
            let c2 = g.p(0.38, -0.12);
            let top = g.p(0.141, -0.756);
            let bot = g.p(0.505, 0.548);
            let a_top = (top.y - c1.y).atan2(top.x - c1.x);
            let a_bot = (bot.y - c1.y).atan2(bot.x - c1.x);
            let i_top = (top.y - c2.y).atan2(top.x - c2.x);
            let i_bot = (bot.y - c2.y).atan2(bot.x - c2.x);
            let mut loop_pts = arc(c1, g.h * 0.78, a_top, a_bot - TAU, 22);
            let inner = arc(c2, g.h * 0.68, i_bot, i_top + TAU, 16);
            loop_pts.extend_from_slice(&inner[1..inner.len() - 1]);
            let q = g.p(-0.5, 0.04);
            let mut mesh = Mesh::default();
            mesh.colored_vertex(q, color);
            for pt in &loop_pts {
                mesh.colored_vertex(*pt, color);
            }
            for i in 0..loop_pts.len() {
                let j = (i + 1) % loop_pts.len();
                mesh.add_triangle(0, 1 + i as u32, 1 + j as u32);
            }
            painter.add(Shape::mesh(mesh));
        }
        Icon::Warning => {
            let pts = [g.p(0.0, -0.64), g.p(0.78, 0.62), g.p(-0.78, 0.62)];
            g.path(painter, &pts, true);
            g.line(painter, g.p(0.0, -0.22), g.p(0.0, 0.16));
            g.dot(painter, g.p(0.0, 0.4), (g.w * 0.62).max(1.0));
        }
        Icon::Tree => {
            let side = g.h * 0.34;
            let cr = CornerRadius::same(g.rad(0.1));
            for (x, y) in [(-0.62, -0.6), (0.56, 0.0), (0.56, 0.62)] {
                let r = Rect::from_center_size(g.p(x, y), Vec2::splat(side));
                painter.rect_filled(r, cr, color);
            }
            g.path(painter, &[g.p(-0.45, -0.6), g.p(-0.22, -0.6), g.p(-0.22, 0.62)], false);
            g.line(painter, g.p(-0.22, 0.0), g.p(0.39, 0.0));
            g.line(painter, g.p(-0.22, 0.62), g.p(0.39, 0.62));
        }
        Icon::Check => {
            g.path_w(painter, &[g.p(-0.68, 0.04), g.p(-0.2, 0.52), g.p(0.72, -0.5)], false, g.w * 1.15);
        }
        Icon::Cpu => {
            let half = g.h * 0.44;
            let rad = CornerRadius::same(g.rad(0.14));
            let outer = Rect::from_center_size(g.c, Vec2::splat(half * 2.0));
            painter.rect_stroke(outer, rad, Stroke::new(g.w, color), StrokeKind::Inside);
            let inner = Rect::from_center_size(g.c, Vec2::splat(g.h * 0.3));
            painter.rect_filled(inner, CornerRadius::same(g.rad(0.06)), color);
            for k in [-0.24_f32, 0.0, 0.24] {
                let o = k * g.h;
                g.line(painter, pos2(g.c.x + o, g.c.y - g.h * 0.82), pos2(g.c.x + o, g.c.y - half));
                g.line(painter, pos2(g.c.x + o, g.c.y + half), pos2(g.c.x + o, g.c.y + g.h * 0.82));
                g.line(painter, pos2(g.c.x - g.h * 0.82, g.c.y + o), pos2(g.c.x - half, g.c.y + o));
                g.line(painter, pos2(g.c.x + half, g.c.y + o), pos2(g.c.x + g.h * 0.82, g.c.y + o));
            }
        }
        Icon::Memory => {
            let cy = g.c.y - g.h * 0.08;
            let body = Rect::from_center_size(pos2(g.c.x, cy), vec2(g.h * 1.64, g.h * 0.72));
            painter.rect_stroke(body, CornerRadius::same(g.rad(0.14)), Stroke::new(g.w, color), StrokeKind::Inside);
            for k in [-0.46_f32, 0.0, 0.46] {
                let chip = Rect::from_center_size(pos2(g.c.x + k * g.h, cy), vec2(g.h * 0.3, g.h * 0.34));
                painter.rect_filled(chip, CornerRadius::same(1), color);
            }
            for k in [-0.62_f32, -0.32, 0.32, 0.62] {
                let x = g.c.x + k * g.h;
                g.line(painter, pos2(x, cy + g.h * 0.36), pos2(x, cy + g.h * 0.66));
            }
        }
        Icon::Disk => {
            let rx = g.h * 0.66;
            let ry = g.h * 0.24;
            let top_c = pos2(g.c.x, g.c.y - g.h * 0.48);
            let bot_c = pos2(g.c.x, g.c.y + g.h * 0.48);
            let mut top = ellipse(top_c, rx, ry, 0.0, TAU, 24);
            top.pop();
            g.path(painter, &top, true);
            g.line(painter, pos2(top_c.x - rx, top_c.y), pos2(bot_c.x - rx, bot_c.y));
            g.line(painter, pos2(top_c.x + rx, top_c.y), pos2(bot_c.x + rx, bot_c.y));
            let bot = ellipse(bot_c, rx, ry, 0.0, PI, 12);
            g.path(painter, &bot, false);
        }
        Icon::Network => {
            let r = g.h * 0.78;
            g.circle(painter, g.c, r);
            let mut mer = ellipse(g.c, r * 0.42, r, 0.0, TAU, 24);
            mer.pop();
            g.path(painter, &mer, true);
            g.line(painter, pos2(g.c.x - r, g.c.y), pos2(g.c.x + r, g.c.y));
        }
        Icon::Gpu => {
            let cy = g.c.y - g.h * 0.04;
            let body = Rect::from_center_size(pos2(g.c.x, cy), vec2(g.h * 1.62, g.h * 0.86));
            painter.rect_stroke(body, CornerRadius::same(g.rad(0.14)), Stroke::new(g.w, color), StrokeKind::Inside);
            let fc = pos2(g.c.x - g.h * 0.36, cy);
            g.circle(painter, fc, g.h * 0.24);
            g.dot(painter, fc, (g.h * 0.08).max(1.0));
            for y in [-0.14_f32, 0.08] {
                g.line(painter, pos2(g.c.x + g.h * 0.12, cy + y * g.h), pos2(g.c.x + g.h * 0.58, cy + y * g.h));
            }
            g.line(painter, pos2(g.c.x - g.h * 0.52, cy + g.h * 0.43), pos2(g.c.x - g.h * 0.52, cy + g.h * 0.68));
            g.line(painter, pos2(g.c.x - g.h * 0.2, cy + g.h * 0.43), pos2(g.c.x - g.h * 0.2, cy + g.h * 0.68));
        }
        Icon::Up => {
            g.line_w(painter, g.p(0.0, 0.62), g.p(0.0, -0.6), g.w);
            g.path(painter, &[g.p(-0.5, -0.12), g.p(0.0, -0.62), g.p(0.5, -0.12)], false);
        }
        Icon::Down => {
            g.line_w(painter, g.p(0.0, -0.62), g.p(0.0, 0.6), g.w);
            g.path(painter, &[g.p(-0.5, 0.12), g.p(0.0, 0.62), g.p(0.5, 0.12)], false);
        }
        Icon::Folder => {
            let pts = [
                g.p(-0.82, 0.6),
                g.p(-0.82, -0.52),
                g.p(-0.32, -0.52),
                g.p(-0.12, -0.28),
                g.p(0.82, -0.28),
                g.p(0.82, 0.6),
            ];
            g.path(painter, &pts, true);
        }
    }
}
