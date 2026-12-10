//! Hand-drawn vector icons (no font / image assets -> crisp at any DPI).

use eframe::egui::{epaint::PathShape, pos2, vec2, Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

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
        Icon::Play => poly(&[(7.5, 4.5), (19.5, 12.0), (7.5, 19.5)]),
        Icon::Pause => {
            p.rect_filled(r(6.5, 5.0, 10.5, 19.0), 1.6 * s, col);
            p.rect_filled(r(13.5, 5.0, 17.5, 19.0), 1.6 * s, col);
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
    let _ = vec2(0.0, 0.0);
}
