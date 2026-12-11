use crate::player::Player;
use crate::playlist::Playlist;
use crate::ui::{
    controls::{self, ControlsCtx, ControlsMem, SPEEDS},
    playlist_ui, stage, theme, Action,
};
use crate::util::{collect_media, MEDIA_EXTS};
use crate::video;
use eframe::egui::{self, CursorIcon, Frame, Id, Key, Modifiers, Rect, Sense};
use std::{
    path::PathBuf,
    sync::mpsc::{channel, Receiver, TryRecvError},
    time::{Duration, Instant},
};

const HIDE_AFTER: f32 = 2.5;

pub struct App {
    ctx: egui::Context,
    player: Player,
    playlist: Playlist,
    mem: ControlsMem,
    show_playlist: bool,
    playlist_rect: Rect,
    last_activity: Instant,
    toast: Option<(String, Instant)>,
    picker: Option<Receiver<Vec<PathBuf>>>,
    was_eof: bool,
    window_title: String,
    last_poll: Instant,
    logo: egui::TextureHandle,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, initial: Vec<PathBuf>) -> Result<Self, String> {
        let loader = cc
            .get_proc_address
            .clone()
            .ok_or("OpenGL context is not available")?;
        let player = Player::new(loader, cc.egui_ctx.clone())?;
        let logo = cc.egui_ctx.load_texture(
            "logo",
            egui::ColorImage::from_rgba_unmultiplied([256, 256], include_bytes!("../assets/icon-256.rgba")),
            egui::TextureOptions::LINEAR,
        );
        let mut app = Self {
            ctx: cc.egui_ctx.clone(),
            player,
            playlist: Playlist::default(),
            mem: ControlsMem::default(),
            show_playlist: false,
            playlist_rect: Rect::NOTHING,
            last_activity: Instant::now(),
            toast: None,
            picker: None,
            was_eof: false,
            window_title: String::new(),
            last_poll: Instant::now() - Duration::from_secs(1),
            logo,
        };
        if !initial.is_empty() {
            app.open_paths(initial, false);
        }
        Ok(app)
    }

    // ---- helpers ----------------------------------------------------------

    fn say(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), Instant::now()));
    }

    fn open_paths(&mut self, paths: Vec<PathBuf>, append: bool) {
        let list = collect_media(paths);
        if list.is_empty() {
            self.say("No playable media found");
            return;
        }
        if !append {
            self.playlist.clear();
        }
        let start = self.playlist.items.len();
        self.playlist.add(list);
        if !append || !self.player.state.loaded {
            self.play_index(start);
        } else {
            self.say(format!("Added {} item(s) to playlist", self.playlist.items.len() - start));
        }
    }

    fn play_index(&mut self, i: usize) {
        if let Some(p) = self.playlist.path_at(i) {
            self.playlist.current = Some(i);
            self.player.load(&p);
        }
    }

    fn pick_files(&mut self) {
        if self.picker.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.picker = Some(rx);
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let files = rfd::FileDialog::new()
                .set_title("Open media")
                .add_filter("Media files", MEDIA_EXTS)
                .pick_files();
            if let Some(f) = files {
                let _ = tx.send(f);
            }
            ctx.request_repaint();
        });
    }

    fn is_fullscreen(&self) -> bool {
        self.ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
    }

    fn apply(&mut self, a: Action) {
        let st = self.player.state.clone();
        match a {
            Action::TogglePause => self.player.toggle_pause(),
            Action::Stop => self.player.stop(),
            Action::Prev => {
                // like most players: restart the track if we're past 3 s
                if st.pos > 3.0 {
                    self.player.seek_abs(0.0, true);
                } else if let Some(i) = self.playlist.prev_index() {
                    self.play_index(i);
                }
            }
            Action::Next => {
                if let Some(i) = self.playlist.next_index() {
                    self.play_index(i);
                }
            }
            Action::OpenFiles => self.pick_files(),
            Action::ToggleFullscreen => {
                let fs = !self.is_fullscreen();
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(fs));
            }
            Action::TogglePlaylist => self.show_playlist = !self.show_playlist,
            Action::ToggleMute => {
                self.player.toggle_mute();
                let m = self.player.state.muted;
                self.say(if m { "Muted".to_string() } else { format!("Volume {}%", st.volume as i32) });
            }
            Action::SetVolume(v) => {
                self.player.set_volume(v);
                self.say(format!("Volume {}%", v as i32));
            }
            Action::SetSpeed(s) => {
                self.player.set_speed(s);
                self.say(format!("Speed {s}×"));
            }
            Action::SeekBy(d) => {
                let t = (st.pos + d).clamp(0.0, st.duration.max(0.0));
                self.player.seek_abs(t, true);
                self.say(format!("{}{}s", if d > 0.0 { "+" } else { "-" }, d.abs() as i32));
            }
            Action::SeekFast(t) => self.player.seek_abs(t, false),
            Action::SeekExact(t) => self.player.seek_abs(t, true),
            Action::PlayIndex(i) => self.play_index(i),
            Action::RemoveIndex(i) => self.playlist.remove(i),
            Action::ClearPlaylist => self.playlist.clear(),
        }
    }

    // ---- input -------------------------------------------------------------

    fn handle_keys(&mut self, ctx: &egui::Context) -> Vec<Action> {
        let mut acts = Vec::new();
        let st = self.player.state.clone();
        ctx.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, Key::Space) {
                acts.push(Action::TogglePause);
            }
            // Left = -5 s, Right = +15 s (Shift: 30 s, Ctrl: 60 s, both directions)
            for (mods, back, fwd) in [(Modifiers::COMMAND, 60.0, 60.0), (Modifiers::SHIFT, 30.0, 30.0), (Modifiers::NONE, 5.0, 15.0)] {
                if i.consume_key(mods, Key::ArrowRight) {
                    acts.push(Action::SeekBy(fwd));
                }
                if i.consume_key(mods, Key::ArrowLeft) {
                    acts.push(Action::SeekBy(-back));
                }
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                acts.push(Action::SetVolume(st.volume + 5.0));
            }
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                acts.push(Action::SetVolume(st.volume - 5.0));
            }
            if i.consume_key(Modifiers::NONE, Key::F) || i.consume_key(Modifiers::NONE, Key::F11) {
                acts.push(Action::ToggleFullscreen);
            }
            if i.consume_key(Modifiers::NONE, Key::M) {
                acts.push(Action::ToggleMute);
            }
            if i.consume_key(Modifiers::NONE, Key::P) {
                acts.push(Action::TogglePlaylist);
            }
            if i.consume_key(Modifiers::NONE, Key::O) {
                acts.push(Action::OpenFiles);
            }
            if i.consume_key(Modifiers::NONE, Key::N) {
                acts.push(Action::Next);
            }
            if i.consume_key(Modifiers::NONE, Key::B) {
                acts.push(Action::Prev);
            }
            if i.consume_key(Modifiers::NONE, Key::OpenBracket) {
                acts.push(Action::SetSpeed(step_speed(st.speed, -1)));
            }
            if i.consume_key(Modifiers::NONE, Key::CloseBracket) {
                acts.push(Action::SetSpeed(step_speed(st.speed, 1)));
            }
        });
        if ctx.input(|i| i.key_pressed(Key::Escape)) && self.is_fullscreen() {
            acts.push(Action::ToggleFullscreen);
        }
        acts
    }
}

fn step_speed(cur: f64, dir: i32) -> f64 {
    let idx = SPEEDS.iter().position(|s| (s - cur).abs() < 0.01).unwrap_or(2) as i32;
    SPEEDS[(idx + dir).clamp(0, SPEEDS.len() as i32 - 1) as usize]
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Reading ~10 mpv properties per frame is wasteful at 60 fps: poll at ~8 Hz.
        if self.last_poll.elapsed() >= Duration::from_millis(120) {
            self.player.poll();
            self.last_poll = Instant::now();
        }

        // Files dropped on the window (Shift = append to playlist).
        let (dropped, shift) = ctx.input(|i| {
            (
                i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect::<Vec<_>>(),
                i.modifiers.shift,
            )
        });
        if !dropped.is_empty() {
            self.open_paths(dropped, shift);
        }

        // File picker result.
        if let Some(rx) = &self.picker {
            match rx.try_recv() {
                Ok(files) => {
                    self.picker = None;
                    self.open_paths(files, false);
                }
                Err(TryRecvError::Disconnected) => self.picker = None,
                Err(TryRecvError::Empty) => {}
            }
        }

        // Keyboard shortcuts (consumed first so focused widgets can't double-handle them).
        for a in self.handle_keys(ctx) {
            self.apply(a);
        }

        // Auto-advance.
        let eof = self.player.state.eof;
        if eof && !self.was_eof {
            if let Some(i) = self.playlist.next_index() {
                self.play_index(i);
            }
        }
        self.was_eof = eof;

        if let Some(err) = self.player.state.error.take() {
            self.say(err);
        }

        if ctx.input(|i| !i.events.is_empty() || i.pointer.is_moving()) {
            self.last_activity = Instant::now();
        }

        // Window title follows the current media.
        let title = if self.player.state.loaded && !self.player.state.title.is_empty() {
            format!("{} - Lumina", self.player.state.title)
        } else {
            "Lumina".to_string()
        };
        if title != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }

        // Keep the timeline fresh without burning CPU: ~4 Hz while playing, nothing when paused.
        if self.player.state.loaded && !self.player.state.paused {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let st = self.player.state.clone();
        let mut actions: Vec<Action> = Vec::new();

        // ---- controls visibility (auto-hide) --------------------------------
        let idle = self.last_activity.elapsed().as_secs_f32();
        let over_ui = ctx.pointer_hover_pos().is_some_and(|p| {
            self.mem.bar_rect.expand(14.0).contains(p) || self.playlist_rect.contains(p)
        });
        let always = !st.loaded
            || st.paused
            || st.eof
            || !st.has_video
            || self.mem.scrub.is_some()
            || self.mem.speed_menu
            || over_ui;
        let visible = always || idle < HIDE_AFTER;
        let opacity = ctx.animate_bool_with_time(Id::new("controls_visible"), visible, 0.22);
        if !always && idle < HIDE_AFTER {
            ctx.request_repaint_after(Duration::from_secs_f32(HIDE_AFTER - idle + 0.05));
        }
        if opacity < 0.05 && st.loaded && st.has_video && !st.paused {
            ctx.set_cursor_icon(CursorIcon::None);
        }

        // ---- stage: video / welcome / audio page ----------------------------
        egui::CentralPanel::default().frame(Frame::NONE).show_inside(ui, |ui| {
            let rect = ui.max_rect();
            if !st.loaded {
                if stage::welcome(ui, rect, &self.logo) {
                    actions.push(Action::OpenFiles);
                }
            } else {
                video::paint(ui.painter(), ctx.content_rect(), self.player.surface());
                if !st.has_video && st.duration > 0.0 {
                    let title = if st.title.is_empty() { "Now playing" } else { &st.title };
                    stage::audio_page(ui, rect, title);
                }
                let resp = ui.interact(rect, Id::new("stage_click"), Sense::click());
                if resp.double_clicked() {
                    actions.push(Action::ToggleFullscreen);
                    actions.push(Action::TogglePause); // undo the toggle from the first click
                } else if resp.clicked() {
                    actions.push(Action::TogglePause);
                }
            }
        });

        // ---- overlays ---------------------------------------------------------
        controls::show(
            &ctx,
            &ControlsCtx {
                state: &st,
                fullscreen: self.is_fullscreen(),
                playlist_open: self.show_playlist,
                show_list_nav: self.playlist.items.len() > 1,
            },
            &mut self.mem,
            opacity * st.loaded as u8 as f32,
            &mut actions,
        );
        if st.loaded {
            let t = if st.title.is_empty() {
                self.playlist.current.and_then(|i| self.playlist.items.get(i)).map(|e| e.name.clone()).unwrap_or_default()
            } else {
                st.title.clone()
            };
            stage::top_title(&ctx, &t, &st.hwdec, opacity);
        }
        let t = ctx.animate_bool_with_time(Id::new("playlist_open"), self.show_playlist, 0.22);
        self.playlist_rect = playlist_ui::show(&ctx, &self.playlist, t, &mut actions);

        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            stage::drop_overlay(&ctx);
        }

        if let Some((text, at)) = &self.toast {
            let e = at.elapsed().as_secs_f32();
            if e < 1.4 {
                stage::toast(&ctx, text, ((1.4 - e) / 0.3).min(1.0));
                ctx.request_repaint_after(Duration::from_millis(33));
            } else {
                self.toast = None;
            }
        }

        if !actions.is_empty() {
            self.last_poll = Instant::now() - Duration::from_secs(1); // refresh state next frame
            ctx.request_repaint();
        }
        for a in actions {
            self.apply(a);
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::BG
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.player.shutdown();
    }
}
