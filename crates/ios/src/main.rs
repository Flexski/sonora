//! The iOS app shell.
//!
//! M1 only proves the GPUI iOS backend: one window with a coloured background, text that
//! respects the safe area, and a tap counter driven by GPUI's own touch recognition. It is
//! replaced by Sonora's real interface from M3. Every other platform compiles this crate to an
//! empty program.

#[cfg(target_os = "ios")]
mod app;

#[cfg(target_os = "ios")]
fn main() {
    app::run();
}

#[cfg(not(target_os = "ios"))]
fn main() {
    eprintln!("sonora-ios only runs on iOS");
}
