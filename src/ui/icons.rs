//! Hand-drawn vector icons (no font / image assets -> crisp at any DPI).

use eframe::egui::{epaint::PathShape, pos2, Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Stop,
    Prev,
    Next,
    VolumeHigh,
    VolumeLow,
    Muted,
    Fullscreen,
    ExitFullscreen,
    Playlist,
    Open,
    Close,
    Plus,
    Music,
    /// Skip back 5 s
    Back5,
    /// Skip forward 15 s
    Fwd15,
}

pub fn paint(p: &Painter, icon: Icon, c: Pos2, size: f32, col: Color32) {
    let s = size / 24.0;
    let pt = |x: f32, y: f32| pos2(c.x + (x - 12.0) * s, c.y + (y - 12.0) * s);
    let r = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(pt(x0, y0), pt(x1, y1));
    let stroke = Stroke::new(1.9 * s.max(0.6), col);
    let poly = |pts: &[(f32, f32)]| {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| pt(x, y)).collect();
        p.add(Shape::convex_polygon(v, col, Stroke::new(1.6 * s, col)));
    };
    let line = |pts: &[(f32, f32)]| {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| pt(x, y)).collect();
        p.add(Shape::Path(PathShape::line(v, stroke)));
    };
    let arc = |radius: f32| {
        let v: Vec<Pos2> = (0..=10)
            .map(|i| {
                let a = (-45.0 + 9.0 * i as f32).to_radians();
                pt(12.5 + radius * a.cos(), 12.0 + radius * a.sin())
            })
            .collect();
        p.add(Shape::Path(PathShape::line(v, stroke)));
    };
    let speaker = || {
        p.rect_filled(r(3.5, 9.5, 8.5, 14.5), 1.0 * s, col);
        poly(&[(8.0, 9.5), (13.0, 5.0), (13.0, 19.0), (8.0, 14.5)]);
    };

    match icon {
        Icon::Back5 => return skip_icon(p, c, size, col, true, "5"),
        Icon::Fwd15 => return skip_icon(p, c, size, col, false, "15"),
        _ => {}
    }

    match icon {
        Icon::Back5 | Icon::Fwd15 => {}
        Icon::Play => {
            let v: Vec<Pos2> = rounded_poly(&[(7.0, 4.0), (20.5, 12.0), (7.0, 20.0)], 3.2)
                .into_iter()
                .map(|(x, y)| pt(x, y))
                .collect();
            p.add(Shape::convex_polygon(v, col, Stroke::NONE));
        }
        Icon::Pause => {
            // two fully rounded "pill" bars
            p.rect_filled(r(6.0, 4.5, 10.8, 19.5), 2.4 * s, col);
            p.rect_filled(r(13.2, 4.5, 18.0, 19.5), 2.4 * s, col);
        }
        Icon::Stop => {
            p.rect_filled(r(6.0, 6.0, 18.0, 18.0), 2.6 * s, col);
        }
        Icon::Prev => {
            p.rect_filled(r(5.5, 5.0, 8.0, 19.0), 1.0 * s, col);
            poly(&[(19.0, 5.0), (9.5, 12.0), (19.0, 19.0)]);
        }
        Icon::Next => {
            p.rect_filled(r(16.0, 5.0, 18.5, 19.0), 1.0 * s, col);
            poly(&[(5.0, 5.0), (14.5, 12.0), (5.0, 19.0)]);
        }
        Icon::VolumeHigh => {
            speaker();
            arc(4.5);
            arc(8.0);
        }
        Icon::VolumeLow => {
            speaker();
            arc(4.5);
        }
        Icon::Muted => {
            speaker();
            line(&[(16.0, 9.0), (21.0, 15.0)]);
            line(&[(21.0, 9.0), (16.0, 15.0)]);
        }
        Icon::Fullscreen => {
            line(&[(4.0, 9.0), (4.0, 4.0), (9.0, 4.0)]);
            line(&[(15.0, 4.0), (20.0, 4.0), (20.0, 9.0)]);
            line(&[(4.0, 15.0), (4.0, 20.0), (9.0, 20.0)]);
            line(&[(20.0, 15.0), (20.0, 20.0), (15.0, 20.0)]);
        }
        Icon::ExitFullscreen => {
            line(&[(4.0, 9.0), (9.0, 9.0), (9.0, 4.0)]);
            line(&[(15.0, 4.0), (15.0, 9.0), (20.0, 9.0)]);
            line(&[(4.0, 15.0), (9.0, 15.0), (9.0, 20.0)]);
            line(&[(20.0, 15.0), (15.0, 15.0), (15.0, 20.0)]);
        }
        Icon::Playlist => {
            line(&[(4.0, 7.0), (15.0, 7.0)]);
            line(&[(4.0, 12.0), (15.0, 12.0)]);
            line(&[(4.0, 17.0), (10.0, 17.0)]);
            poly(&[(17.0, 11.0), (21.5, 14.5), (17.0, 18.0)]);
        }
        Icon::Open => {
            p.rect_stroke(r(3.0, 7.0, 21.0, 19.5), 2.5 * s, stroke, StrokeKind::Middle);
            line(&[(3.0, 7.0), (3.0, 5.0), (9.0, 5.0), (11.0, 7.0)]);
        }
        Icon::Close => {
            line(&[(6.5, 6.5), (17.5, 17.5)]);
            line(&[(17.5, 6.5), (6.5, 17.5)]);
        }
        Icon::Plus => {
            line(&[(12.0, 5.0), (12.0, 19.0)]);
            line(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Music => {
            p.circle_filled(pt(8.5, 17.5), 3.4 * s, col);
            line(&[(11.9, 17.5), (11.9, 5.0), (19.0, 8.0)]);
        }
    }
}

/// Circular "replay / forward" arrow with the number of seconds inside.
fn skip_icon(p: &Painter, c: Pos2, size: f32, col: Color32, mirror: bool, label: &str) {
    let s = size / 24.0;
    let mx = |x: f32| if mirror { 24.0 - x } else { x };
    let pt = |x: f32, y: f32| pos2(c.x + (mx(x) - 12.0) * s, c.y + (y - 12.0) * s);
    let (cx, cy, r) = (12.0_f32, 13.0_f32, 8.6_f32);
    // clockwise arc from -55 deg to 235 deg (gap at the top-left, where the arrow head sits)
    let (a0, a1) = (-55.0_f32.to_radians(), 235.0_f32.to_radians());
    let pts: Vec<Pos2> = (0..=28)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / 28.0;
            pt(cx + r * a.cos(), cy + r * a.sin())
        })
        .collect();
    p.add(Shape::Path(PathShape::line(pts, Stroke::new(1.8 * s.max(0.6), col))));
    // arrow head at the arc end, pointing along the tangent
    let e = (cx + r * a1.cos(), cy + r * a1.sin());
    let t = (-a1.sin(), a1.cos());
    let n = (-t.1, t.0);
    let tip = (e.0 + t.0 * 4.2, e.1 + t.1 * 4.2);
    let b1 = (e.0 + n.0 * 3.4, e.1 + n.1 * 3.4);
    let b2 = (e.0 - n.0 * 3.4, e.1 - n.1 * 3.4);
    p.add(Shape::convex_polygon(
        vec![pt(tip.0, tip.1), pt(b1.0, b1.1), pt(b2.0, b2.1)],
        col,
        Stroke::NONE,
    ));
    p.text(
        pt(12.0, 13.2),
        eframe::egui::Align2::CENTER_CENTER,
        label,
        eframe::egui::FontId::proportional(if label.len() > 1 { 8.2 * s } else { 9.6 * s }),
        col,
    );
}

/// Round the corners of a convex polygon (quadratic curves through each corner).
fn rounded_poly(pts: &[(f32, f32)], radius: f32) -> Vec<(f32, f32)> {
    let n = pts.len();
    let mut out = Vec::new();
    for k in 0..n {
        let (px, py) = pts[(k + n - 1) % n];
        let (vx, vy) = pts[k];
        let (nx, ny) = pts[(k + 1) % n];
        let norm = |dx: f32, dy: f32| {
            let l = (dx * dx + dy * dy).sqrt().max(1e-4);
            (dx / l, dy / l, l)
        };
        let (d1x, d1y, l1) = norm(px - vx, py - vy);
        let (d2x, d2y, l2) = norm(nx - vx, ny - vy);
        let t = radius.min(l1 * 0.5).min(l2 * 0.5);
        let a = (vx + d1x * t, vy + d1y * t);
        let b = (vx + d2x * t, vy + d2y * t);
        for step in 0..=8 {
            let u = step as f32 / 8.0;
            let w = (1.0 - u) * (1.0 - u);
            let m = 2.0 * u * (1.0 - u);
            let z = u * u;
            out.push((w * a.0 + m * vx + z * b.0, w * a.1 + m * vy + z * b.1));
        }
    }
    out
}
