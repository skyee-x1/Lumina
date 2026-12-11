//! VLC-inspired bottom control bar, restyled as a floating glass pill.

use super::icons::{self, Icon};
use super::theme::{self, ACCENT, ACCENT2, TEXT, TEXT_DIM};
use super::widgets::{icon_button, pill_button, track_slider};
use super::Action;
use crate::player::PlayerState;
use crate::util::fmt_time;
use eframe::egui::{
    self, vec2, Align, Align2, Area, Color32, CursorIcon, FontId, Id, LayerId, Layout, Margin,
    Order, Rect, RichText, Sense, Ui,
};

pub const SPEEDS: [f64; 6] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];

pub struct ControlsCtx<'a> {
    pub state: &'a PlayerState,
    pub fullscreen: bool,
    pub playlist_open: bool,
    /// playlist has more than one entry -> show prev/next buttons
    pub show_list_nav: bool,
}

pub struct ControlsMem {
    pub scrub: Option<f32>,
    pub speed_menu: bool,
    pub bar_rect: Rect,
}

fn primary_button(ui: &mut Ui, icon: Icon, tip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(46.0, 46.0), Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let down = resp.is_pointer_button_down_on();
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let r = 23.0 * (0.94 + 0.06 * hover) * if down { 0.95 } else { 1.0 };
        // soft crimson glow + gradient crimson disc
        p.circle_filled(rect.center(), r + 5.0 + 2.0 * hover, theme::CRIMSON.gamma_multiply(0.16 + 0.10 * hover));
        p.circle_filled(rect.center() + vec2(0.0, 2.0), r + 1.0, Color32::from_black_alpha(70));
        theme::gradient_disc(p, rect.center(), r, theme::CRIMSON_LIGHT.lerp_to_gamma(Color32::WHITE, hover * 0.2), theme::CRIMSON_DARK);
        // optical centering for the play triangle
        let off = if icon == Icon::Play { vec2(1.5, 0.0) } else { vec2(0.0, 0.0) };
        icons::paint(p, icon, rect.center() + off, 22.0, Color32::WHITE);
    }
    resp.on_hover_text(tip).on_hover_cursor(CursorIcon::PointingHand)
}

impl Default for ControlsMem {
    fn default() -> Self {
        Self { scrub: None, speed_menu: false, bar_rect: Rect::NOTHING }
    }
}

pub fn show(
    ctx: &egui::Context,
    cc: &ControlsCtx,
    mem: &mut ControlsMem,
    opacity: f32,
    actions: &mut Vec<Action>,
) {
    if opacity <= 0.01 {
        mem.bar_rect = Rect::NOTHING;
        return;
    }
    let screen = ctx.content_rect();
    let width = (screen.width() - 32.0).min(820.0);
    let st = cc.state;

    // Legibility scrim behind the bar.
    let scrim = ctx.layer_painter(LayerId::new(Order::Middle, Id::new("scrim")));
    let h = 220.0_f32.min(screen.height());
    theme::vgradient(
        &scrim,
        Rect::from_min_max(egui::pos2(screen.left(), screen.bottom() - h), screen.right_bottom()),
        Color32::TRANSPARENT,
        Color32::from_black_alpha((170.0 * opacity) as u8),
    );

    let area = Area::new(Id::new("controls"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -18.0))
        .interactable(opacity > 0.5)
        .show(ctx, |ui| {
            ui.set_opacity(opacity);
            theme::glass_frame().show(ui, |ui| {
                ui.set_width(width - 32.0);
                seek_row(ui, st, mem, actions);
                ui.add_space(2.0);
                buttons_row(ui, ctx, cc, mem, actions);
            });
        });
    mem.bar_rect = area.response.rect;
}

fn seek_row(ui: &mut Ui, st: &PlayerState, mem: &mut ControlsMem, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        let dur = st.duration;
        let frac = match mem.scrub {
            Some(s) => s,
            None if dur > 0.0 => (st.pos / dur) as f32,
            None => 0.0,
        };
        let cur = if mem.scrub.is_some() { frac as f64 * dur } else { st.pos };
        let mono = |t: String| RichText::new(t).monospace().size(12.5).color(TEXT_DIM);
        ui.add_sized([50.0, 22.0], egui::Label::new(mono(fmt_time(cur))));
        let w = (ui.available_width() - 58.0).max(40.0);
        let out = track_slider(ui, w, frac, ACCENT, ACCENT2);
        ui.add_sized([50.0, 22.0], egui::Label::new(mono(fmt_time(dur))));

        if dur > 0.0 {
            if let Some(v) = out.value {
                mem.scrub = Some(v);
                if out.released {
                    actions.push(Action::SeekExact(v as f64 * dur));
                } else {
                    actions.push(Action::SeekFast(v as f64 * dur));
                }
            } else if out.released {
                if let Some(s) = mem.scrub {
                    actions.push(Action::SeekExact(s as f64 * dur));
                }
            }
            if out.released {
                mem.scrub = None;
            }
            // Hover timestamp preview bubble.
            if let Some((hf, hx)) = out.hover {
                let painter = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::new("seek_tip")));
                let galley = painter.layout_no_wrap(fmt_time(hf as f64 * dur), FontId::monospace(12.5), TEXT);
                let size = galley.size() + vec2(16.0, 10.0);
                let mut c = egui::pos2(hx, out.rect.top() - 16.0);
                let sc = ui.ctx().content_rect();
                c.x = c.x.clamp(sc.left() + size.x / 2.0 + 4.0, sc.right() - size.x / 2.0 - 4.0);
                let r = Rect::from_center_size(c, size);
                painter.rect_filled(r, 8.0, Color32::from_rgba_unmultiplied(12, 13, 18, 235));
                painter.rect_stroke(r, 8.0, egui::Stroke::new(1.0, Color32::from_white_alpha(30)), egui::StrokeKind::Inside);
                painter.galley(r.center() - galley.size() / 2.0, galley, TEXT);
            }
        }
    });
}

fn buttons_row(ui: &mut Ui, ctx: &egui::Context, cc: &ControlsCtx, mem: &mut ControlsMem, actions: &mut Vec<Action>) {
    let st = cc.state;
    ui.spacing_mut().interact_size.y = 46.0;
    let was_open = mem.speed_menu;
    let mut pill_resp = None;
    ui.horizontal(|ui| {
        // ---- left: transport ----
        if cc.show_list_nav
            && icon_button(ui, Icon::Prev, 32.0, 17.0, false, "Previous track (B)").clicked()
        {
            actions.push(Action::Prev);
        }
        if icon_button(ui, Icon::Back5, 38.0, 24.0, false, "Back 5 s (Left)").clicked() {
            actions.push(Action::SeekBy(-5.0));
        }
        let main = if st.paused || st.eof { Icon::Play } else { Icon::Pause };
        if primary_button(ui, main, if st.paused { "Play (Space)" } else { "Pause (Space)" }).clicked() {
            actions.push(Action::TogglePause);
        }
        if icon_button(ui, Icon::Fwd15, 38.0, 24.0, false, "Forward 15 s (Right)").clicked() {
            actions.push(Action::SeekBy(15.0));
        }
        if cc.show_list_nav
            && icon_button(ui, Icon::Next, 32.0, 17.0, false, "Next track (N)").clicked()
        {
            actions.push(Action::Next);
        }
        if icon_button(ui, Icon::Stop, 32.0, 17.0, false, "Stop").clicked() {
            actions.push(Action::Stop);
        }

        // ---- right: options (laid out right-to-left) ----
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let fs = if cc.fullscreen { Icon::ExitFullscreen } else { Icon::Fullscreen };
            if icon_button(ui, fs, 34.0, 20.0, false, "Fullscreen (F)").clicked() {
                actions.push(Action::ToggleFullscreen);
            }
            if icon_button(ui, Icon::Playlist, 34.0, 20.0, cc.playlist_open, "Playlist (P)").clicked() {
                actions.push(Action::TogglePlaylist);
            }
            if icon_button(ui, Icon::Open, 34.0, 20.0, false, "Open files (O)").clicked() {
                actions.push(Action::OpenFiles);
            }
            ui.add_space(6.0);

            // volume slider (0..130 %, 100 % marked by colour change)
            let v = st.volume;
            let col = if v > 100.0 { Color32::from_rgb(255, 176, 96) } else { ACCENT };
            let out = track_slider(ui, 96.0, (if st.muted { 0.0 } else { v } / 130.0) as f32, col, col);
            if let Some(f) = out.value {
                actions.push(Action::SetVolume((f as f64 * 130.0).round()));
            }
            let vi = if st.muted || v <= 0.0 {
                Icon::Muted
            } else if v < 50.0 {
                Icon::VolumeLow
            } else {
                Icon::VolumeHigh
            };
            if icon_button(ui, vi, 34.0, 20.0, false, "Mute (M)").clicked() {
                actions.push(Action::ToggleMute);
            }
            ui.add_space(6.0);

            let r = pill_button(ui, &format!("{}×", fmt_speed(st.speed)), "Playback speed");
            if r.clicked() {
                mem.speed_menu = !mem.speed_menu;
            }
            pill_resp = Some(r);
        });
    });

    if mem.speed_menu {
        if let Some(pr) = pill_resp {
            let ar = Area::new(Id::new("speed_menu"))
                .order(Order::Foreground)
                .fixed_pos(pr.rect.center_top() - vec2(0.0, 10.0))
                .pivot(Align2::CENTER_BOTTOM)
                .show(ctx, |ui| {
                    theme::glass_frame()
                        .corner_radius(14)
                        .inner_margin(Margin::symmetric(8, 8))
                        .show(ui, |ui| {
                            ui.set_width(72.0);
                            for s in SPEEDS.iter().rev() {
                                let sel = (st.speed - s).abs() < 0.01;
                                let label = RichText::new(format!("{}×", fmt_speed(*s))).color(if sel { ACCENT } else { TEXT });
                                if ui.add_sized([72.0, 26.0], egui::Button::selectable(sel, label)).clicked() {
                                    actions.push(Action::SetSpeed(*s));
                                    mem.speed_menu = false;
                                }
                            }
                        });
                });
            let clicked_away = ctx.input(|i| i.pointer.any_click())
                && !ar.response.contains_pointer()
                && !pr.contains_pointer();
            if was_open && clicked_away {
                mem.speed_menu = false;
            }
        }
    }
}

fn fmt_speed(s: f64) -> String {
    let t = format!("{s:.2}");
    t.trim_end_matches('0').trim_end_matches('.').to_string()
}
