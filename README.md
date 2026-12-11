# Lumina

<img src="assets/icon.png" width="96" align="right" alt="Lumina logo">

A sleek, lightweight desktop media player for Windows, written in Rust.
**egui/eframe** draws the interface, **libmpv** decodes and renders the video
(hardware decoding via `hwdec=auto-safe`, i.e. D3D11 on Windows).

## Why this stack

| Choice | Reason |
|---|---|
| libmpv | Plays everything (MP4, MKV, AVI, MP3, WAV, FLAC, ...) with hardware decoding, accurate seeking and low CPU. Writing a decoder pipeline on ffmpeg + rodio by hand would be far more code and far worse A/V sync. |
| egui + eframe (glow/OpenGL) | Immediate-mode UI, one small binary, instant startup. mpv renders into the same OpenGL context through its render API, so the UI composites on top of the video with no extra window tricks. |
| Idle = zero work | egui only repaints on input. While playing video, repaints follow mpv's frame callback; for audio the timeline refreshes at 4 Hz. Paused = no CPU. |

## Project layout

```
src/
  main.rs          window options, entry point
  app.rs           App state, input/shortcuts, auto-hide logic, action dispatch
  player.rs        libmpv wrapper: commands, state polling, GL render context
  video.rs         egui paint-callback that draws the mpv frame
  playlist.rs      playlist model
  util.rs          time formatting, media extension filter, folder expansion
  ui/
    theme.rs       dark glass theme, gradients
    icons.rs       vector icons drawn with the egui painter
    widgets.rs     icon button, pill button, custom slider
    controls.rs    bottom control bar (seek, transport, volume, speed, ...)
    playlist_ui.rs sliding playlist drawer
    stage.rs       welcome screen, audio artwork page, drop overlay, toast
assets/            app icon (png / ico / raw rgba)
build.rs           embeds the icon in lumina.exe (Windows)
installer/         Inno Setup script (Lumina-Setup.exe)
.github/workflows/build-windows.yml
```

## Features

- Bottom glass control bar: back 5 s, play/pause, forward 15 s, stop (prev/next track appear when the playlist has several items), seek bar with hover timestamp,
  current/total time, volume (to 130 %) + mute, speed 0.5x-2x, fullscreen, playlist, open.
- Controls and cursor auto-hide after 2.5 s of inactivity while video plays.
- Drag and drop files or folders (Shift = append to the playlist), with a drop overlay.
- Collapsible playlist drawer with auto-advance.
- Open with: `lumina.exe movie.mkv song.flac`.

### Shortcuts

| Key | Action |
|---|---|
| Space | Play / pause |
| Left / Right | Back 5 s / forward 15 s (Shift 30 s, Ctrl 60 s) |
| Up / Down | Volume +/- 5 |
| F / F11 / double-click | Fullscreen (Esc exits) |
| M | Mute |
| P | Playlist drawer |
| O | Open files |
| N / B | Next / previous |
| [ and ] | Slower / faster |

## Build locally on Windows

1. Install [Rust](https://rustup.rs) (MSVC toolchain) and the *Visual Studio Build Tools* ("Desktop development with C++").
2. Download the newest `mpv-dev-x86_64-*.7z` from <https://github.com/shinchiro/mpv-winbuild-cmake/releases> and extract it to a folder, e.g. `C:\mpv-dev`.
3. Open the **x64 Native Tools Command Prompt for VS** and create the import library:

   ```bat
   cd C:\mpv-dev
   lib /def:mpv.def /name:libmpv-2.dll /out:mpv.lib /MACHINE:X64
   ```

   (If there is no `mpv.def`, generate one from `dumpbin /exports libmpv-2.dll`; see the workflow for a script.)
4. Build:

   ```bat
   set RUSTFLAGS=-L native=C:\mpv-dev
   cargo build --release
   copy C:\mpv-dev\libmpv-2.dll target\release\
   target\release\lumina.exe
   ```

`libmpv-2.dll` must sit next to `lumina.exe`.

## Get the .exe from GitHub Actions

1. Push this repository to GitHub (branch `main`).
2. Open the **Actions** tab, then the **Build Windows** workflow (you can also start it with **Run workflow**).
3. Open the finished run and scroll to **Artifacts**.
4. Download **Lumina-Setup** (installer, includes libmpv) and run `Lumina-Setup.exe`, or **Lumina-portable** (exe + DLL, no install).

Push a tag such as `v0.1.0` and the zip is also attached to a GitHub Release.

## Notes and limitations

- The "glass" look is simulated with translucency, hairline borders and shadows; egui cannot blur the video behind a panel.
- Seek-bar preview shows a timestamp, not a thumbnail.
- The mpv builds used by the workflow are GPL. If you redistribute the app, check their license
  (an LGPL `mpv-dev-lgpl-*` package also exists, you would change the download pattern).
- Developing on Linux/macOS needs the system `libmpv` development package; `cargo check` works without it.
