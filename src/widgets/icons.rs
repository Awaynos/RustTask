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
        }    }
}
