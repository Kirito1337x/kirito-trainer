//! Standalone interactive Win32 preview window for `kirito-menu`.
//!
//! Run `cargo run --release` (or `kirito-preview.exe`) to test every submenu,
//! theme, floating 320x180 Studio Preview PNG card, hotkey, and procedural UI
//! sound cue directly on desktop without attaching to a host game.

fn main() {
    kirito_menu::run_preview_window();
}
