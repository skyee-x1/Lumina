//! Thin wrapper around libmpv: playback control, state polling and the
//! OpenGL render context used to draw video inside the egui window.

use eframe::egui;
use libmpv2::{
    events::Event,
    render::{OpenGLInitParams, RenderContext, RenderParam, RenderParamApiType},
    Mpv,
};
use std::{
    ffi::{c_void, CStr, CString},
    path::Path,
    sync::{Arc, Mutex},
};

/// `get_proc_address` provided by eframe's GL context.
pub type GlLoader = Arc<dyn Fn(&CStr) -> *const c_void + Send + Sync>;

fn get_proc_address(ctx: &GlLoader, name: &str) -> *mut c_void {
    match CString::new(name) {
        Ok(c) => ctx(&c) as *mut c_void,
        Err(_) => std::ptr::null_mut(),
    }
}

/// Shared between the app (owner) and the GL paint callback.
pub struct VideoSurface {
    ctx: Mutex<Option<RenderContext<'static>>>,
}

// The render context is only ever used from the GL thread (paint callback /
// on_exit); the Mutex serialises access.
unsafe impl Send for VideoSurface {}
unsafe impl Sync for VideoSurface {}

impl VideoSurface {
    /// Render the current frame into the given framebuffer.
    pub fn render(&self, fbo: i32, w: i32, h: i32) {
        if let Ok(guard) = self.ctx.lock() {
            if let Some(rc) = guard.as_ref() {
                let _ = rc.render::<GlLoader>(fbo, w, h, true);
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlayerState {
    pub loaded: bool,
    pub paused: bool,
    pub pos: f64,
    pub duration: f64,
    pub volume: f64,
    pub muted: bool,
    pub speed: f64,
    pub has_video: bool,
    pub eof: bool,
    pub title: String,
    /// active hardware decoder (e.g. "d3d11va-copy"), empty / "no" = software
    pub hwdec: String,
    pub error: Option<String>,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            loaded: false,
            paused: true,
            pos: 0.0,
            duration: 0.0,
            volume: 80.0,
            muted: false,
            speed: 1.0,
            has_video: false,
            eof: false,
            title: String::new(),
            hwdec: String::new(),
            error: None,
        }
    }
}

pub struct Player {
    // NOTE: field order matters - the surface (render context) must be
    // dropped before `mpv`. We also drop it explicitly in `shutdown`.
    surface: Arc<VideoSurface>,
    mpv: Mpv,
    pub state: PlayerState,
}

impl Player {
    pub fn new(loader: GlLoader, egui_ctx: egui::Context) -> Result<Self, String> {
        let mpv = Mpv::with_initializer(|init| {
            init.set_property("vo", "libmpv")?;
            // Copy-back decoders work with any GL context (zero-copy D3D11 would need ANGLE);
            // software decoding is the main source of high CPU use, so make sure HW is on.
            if init.set_property("hwdec", "auto-copy-safe").is_err() {
                let _ = init.set_property("hwdec", "auto-safe");
            }
            // Cheap scalers / no extra post-processing, no log spam, no scripts.
            let _ = init.set_property("profile", "fast");
            let _ = init.set_property("msg-level", "all=no");
            let _ = init.set_property("load-scripts", false);
            let _ = init.set_property("vd-lavc-fast", true);
            let _ = init.set_property("cache-pause", false);
            init.set_property("keep-open", "yes")?;
            init.set_property("volume", 80.0f64)?;
            init.set_property("volume-max", 130.0f64)?;
            // Keep RAM low: small demuxer cache.
            init.set_property("demuxer-max-bytes", "48MiB")?;
            init.set_property("demuxer-max-back-bytes", "16MiB")?;
            init.set_property("background-color", "#0B0C10")?;
            Ok(())
        })
        .map_err(|e| format!("mpv init failed: {e:?}"))?;

        let rc = mpv
            .create_render_context(vec![
                RenderParam::ApiType(RenderParamApiType::OpenGl),
                RenderParam::InitParams(OpenGLInitParams {
                    get_proc_address,
                    ctx: loader,
                }),
            ])
            .map_err(|e| format!("mpv render context failed: {e:?}"))?;
        // SAFETY: the render context never outlives `mpv` (see field order +
        // `shutdown`), so extending the borrow to 'static is sound.
        let mut rc: RenderContext<'static> = unsafe { std::mem::transmute(rc) };
        rc.set_update_callback(move || egui_ctx.request_repaint());

        Ok(Self {
            surface: Arc::new(VideoSurface {
                ctx: Mutex::new(Some(rc)),
            }),
            mpv,
            state: PlayerState::default(),
        })
    }

    pub fn surface(&self) -> Arc<VideoSurface> {
        self.surface.clone()
    }

    /// Must be called while the GL context is current (eframe `on_exit`).
    pub fn shutdown(&mut self) {
        if let Ok(mut g) = self.surface.ctx.lock() {
            g.take();
        }
    }

    // ---- commands -------------------------------------------------------

    pub fn load(&mut self, path: &Path) {
        let p = path.to_string_lossy().to_string();
        self.state.error = None;
        if self.mpv.command("loadfile", &[&p, "replace"]).is_ok() {
            self.state.loaded = true;
            self.state.eof = false;
            self.state.pos = 0.0;
            let _ = self.mpv.set_property("pause", false);
        }
    }

    pub fn stop(&mut self) {
        let _ = self.mpv.command("stop", &[]);
        self.state.loaded = false;
        self.state.pos = 0.0;
        self.state.duration = 0.0;
        self.state.has_video = false;
        self.state.eof = false;
    }

    pub fn toggle_pause(&mut self) {
        if !self.state.loaded {
            return;
        }
        if self.state.eof {
            self.seek_abs(0.0, true);
        }
        let p = !self.state.paused;
        let _ = self.mpv.set_property("pause", p);
        self.state.paused = p;
    }


    /// `exact = false` snaps to keyframes (fast, used while scrubbing).
    pub fn seek_abs(&mut self, t: f64, exact: bool) {
        if self.state.loaded {
            let mode = if exact { "absolute+exact" } else { "absolute+keyframes" };
            let _ = self.mpv.command("seek", &[&format!("{t}"), mode]);
            self.state.pos = t;
        }
    }

    pub fn set_volume(&mut self, v: f64) {
        let v = v.clamp(0.0, 130.0);
        let _ = self.mpv.set_property("volume", v);
        self.state.volume = v;
        if v > 0.0 && self.state.muted {
            self.set_mute(false);
        }
    }

    pub fn set_mute(&mut self, m: bool) {
        let _ = self.mpv.set_property("mute", m);
        self.state.muted = m;
    }

    pub fn toggle_mute(&mut self) {
        self.set_mute(!self.state.muted);
    }

    pub fn set_speed(&mut self, s: f64) {
        let s = s.clamp(0.25, 4.0);
        let _ = self.mpv.set_property("speed", s);
        self.state.speed = s;
    }

    // ---- state ----------------------------------------------------------

    /// Refresh cached state from mpv. Cheap: a handful of property reads.
    pub fn poll(&mut self) {
        while let Some(ev) = self.mpv.wait_event(0.0) {
            match ev {
                Ok(Event::EndFile(reason)) if reason == 4 => {
                    // 4 == MPV_END_FILE_REASON_ERROR
                    self.state.error = Some("Can't play this file".into());
                    self.state.loaded = false;
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        if !self.state.loaded {
            return;
        }
        let s = &mut self.state;
        s.paused = self.mpv.get_property::<bool>("pause").unwrap_or(s.paused);
        s.pos = self.mpv.get_property::<f64>("time-pos").unwrap_or(s.pos);
        s.duration = self.mpv.get_property::<f64>("duration").unwrap_or(0.0);
        s.volume = self.mpv.get_property::<f64>("volume").unwrap_or(s.volume);
        s.muted = self.mpv.get_property::<bool>("mute").unwrap_or(s.muted);
        s.speed = self.mpv.get_property::<f64>("speed").unwrap_or(s.speed);
        s.eof = self.mpv.get_property::<bool>("eof-reached").unwrap_or(false);
        let albumart = self
            .mpv
            .get_property::<bool>("current-tracks/video/albumart")
            .unwrap_or(false);
        s.has_video = self.mpv.get_property::<String>("video-format").is_ok() && !albumart;
        s.title = self
            .mpv
            .get_property::<String>("media-title")
            .unwrap_or_default();
        s.hwdec = self
            .mpv
            .get_property::<String>("hwdec-current")
            .unwrap_or_default();
    }
}
