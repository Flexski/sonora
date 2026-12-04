# Porting Sonora to iOS

Personal-use, sideloaded build. Same GPUI interface and renderer as desktop, no SwiftUI.
Desktop behaviour must not change: all iOS work sits behind `cfg(target_os = "ios")` or in
separate crates.

## Status

| Milestone | State |
| --- | --- |
| M0 toolchain and CI | in progress: a UIKit shell builds an unsigned `.ipa` in CI |
| M1 static GPUI window | not started |
| M2 core crates compile for iOS | not started |
| M3 home screen | not started |
| M4 local playback, background audio, lock screen | not started |
| M5 touch navigation | not started |

## Decisions

- **No `rust-toolchain.toml` change.** The iOS targets are added by `rustup target add` in
  `.github/workflows/ios.yml`, so desktop contributors download nothing extra.
- **`crates/ios` (`sonora-ios`) is the iOS entry point.** It is a workspace member that compiles to
  an empty program off iOS, so `cargo check --workspace` on desktop is unaffected.
- **The `.ipa` is unsigned.** Sideloadly or SideStore signs it with your Apple ID at install time.
  Bundle id `app.sonora.ios` is rewritten by the sideloader if it clashes.
- **Type-checking from Linux works** for pure-Rust iOS code:
  `cargo check -p sonora-ios --target aarch64-apple-ios`. Anything that links, compiles Metal
  shaders or needs the iOS SDK builds only on the macOS runner.

## cfg gates

None outside `crates/ios` yet.

## Known gaps

- Nothing has been run on a simulator or a device yet. Compiled-only claims are marked as such.
- `gpui_apple`'s `build.rs` gates on the host OS, not the target, so a Linux host cannot
  cross-check it. The macOS runner is the check.
