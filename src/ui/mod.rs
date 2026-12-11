pub mod controls;
pub mod icons;
pub mod playlist_ui;
pub mod stage;
pub mod theme;
pub mod widgets;

/// Everything the UI can ask the app to do (collected during drawing, applied after).
#[derive(Debug, Clone, Copy)]
pub enum Action {
    TogglePause,
    Stop,
    Prev,
    Next,
    OpenFiles,
    ToggleFullscreen,
    TogglePlaylist,
    ToggleMute,
    SetVolume(f64),
    SetSpeed(f64),
    SeekBy(f64),
    SeekFast(f64),
    SeekExact(f64),
    PlayIndex(usize),
    RemoveIndex(usize),
    ClearPlaylist,
}
