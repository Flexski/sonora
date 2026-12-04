//! The iOS app shell.
//!
//! M0 only proves the toolchain and the packaging: a UIKit window with a coloured view, a label
//! and a tap counter. It is replaced by the GPUI window in M1. Every other platform compiles
//! this crate to an empty program.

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
