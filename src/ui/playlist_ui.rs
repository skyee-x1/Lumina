//! Collapsible glass playlist drawer (slides in from the right).

use super::icons::{self, Icon};
use super::theme::{self, ACCENT, TEXT, TEXT_DIM};
use super::widgets::icon_button;
use super::Action;
use crate::playlist::Playlist;
use eframe::egui::{self, vec2, Align2, Area, Color32, FontId, Id, Order, Rect, ScrollArea, Sense};

pub const WIDTH: f32 = 320.0;

/// `t` is the open animation (0 = hidden, 1 = fully open).
pub fn show(ctx: &egui::Context, pl: &Playlist, t: f32, actions: &mut Vec<Action>) -> Rect {
    if t <= 0.01 {
        return Rect::NOTHING;
    }
    let screen = ctx.content_rect();
    let height = (screen.height() - 190.0).max(160.0);
    let slide = (1.0 - t) * (WIDTH + 30.0);

    let area = Area::new(Id::new("playlist"))
        .order(Order::Foreground)
        .anchor(Align2::RIGHT_TOP, vec2(-16.0 + slide, 16.0))
        .interactable(t > 0.9)
        .show(ctx, |ui| {
            ui.set_opacity(t);
            theme::glass_frame().inner_margin(egui::Margin::symmetric(12, 12)).show(ui, |ui| {
                ui.set_width(WIDTH - 24.0);
                ui.set_height(height - 24.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Playlist").strong().size(16.0).color(TEXT));
                    ui.label(egui::RichText::new(format!("{}", pl.items.len())).color(TEXT_DIM));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, Icon::Plus, 30.0, 16.0, false, "Add files").clicked() {
                            actions.push(Action::OpenFiles);
                        }
                        if !pl.items.is_empty()
                            && ui.add(egui::Button::new(egui::RichText::new("Clear").color(TEXT_DIM)).frame(false)).clicked()
                        {
                            actions.push(Action::ClearPlaylist);
                        }
                    });
                });
                ui.add_space(4.0);
                if pl.items.is_empty() {
                    ui.add_space(30.0);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("Nothing queued yet").color(TEXT_DIM));
                        ui.label(egui::RichText::new("Drop files here or press +").small().color(TEXT_DIM));
                    });
                    return;
                }
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    for (i, e) in pl.items.iter().enumerate() {
                        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                        let hover = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.1);
                        let current = pl.current == Some(i);
                        let p = ui.painter();
                        if current {
                            p.rect_filled(rect, 10.0, ACCENT.gamma_multiply(0.18));
                        } else if hover > 0.0 {
                            p.rect_filled(rect, 10.0, Color32::from_white_alpha((hover * 16.0) as u8));
                        }
                        let col = if current { ACCENT } else { TEXT };
                        icons::paint(p, if current { Icon::Play } else { Icon::Music }, rect.left_center() + vec2(18.0, 0.0), 16.0, if current { ACCENT } else { TEXT_DIM });
                        let text_rect = Rect::from_min_max(rect.left_top() + vec2(38.0, 0.0), rect.right_bottom() - vec2(34.0, 0.0));
                        p.with_clip_rect(text_rect).text(
                            text_rect.left_center(),
                            Align2::LEFT_CENTER,
                            &e.name,
                            FontId::proportional(13.5),
                            col,
                        );
                        if resp.clicked() {
                            actions.push(Action::PlayIndex(i));
                        }
                        if hover > 0.05 {
                            let xr = Rect::from_center_size(rect.right_center() - vec2(18.0, 0.0), vec2(24.0, 24.0));
                            let xresp = ui.interact(xr, resp.id.with("x"), Sense::click());
                            let c = if xresp.hovered() { TEXT } else { TEXT_DIM };
                            icons::paint(ui.painter(), Icon::Close, xr.center(), 13.0, c);
                            if xresp.clicked() {
                                actions.push(Action::RemoveIndex(i));
                            }
                        }
                    }
                });
            });
        });
    area.response.rect
}
