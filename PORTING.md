# Porting Sonora to iOS

Personal-use, sideloaded build. Same GPUI interface and renderer as desktop, no SwiftUI.
Desktop behaviour must not change: all iOS work sits behind `cfg(target_os = "ios")` or in
separate crates.

## Status

| Milestone | State |
| --- | --- |
| M0 toolchain and CI | done: CI builds an unsigned `.ipa` (run 47323925658) |
| M1 static GPUI window | simulator: ran and drew (x86_64 simulator in CI). iPhone: not yet tried |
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

- **The GPUI iOS backend is a new crate, `gpui_ios`, in the `Flexski/gpui` fork** (branch
  `ios-backend`). It builds on `gpui_apple` (Metal renderer, text system, dispatcher, Keychain),
  which the fork already shared between macOS and iOS. Sonora's root `Cargo.toml` pins the fork
  at that rev. The commit sits on top of `sonorahq/gpui` 7975424 and only adds files, so the
  desktop backends are unchanged.
- **Touch handling is GPUI's own.** The window sends raw `PlatformInput::Touch` events and GPUI's
  core turns them into taps (synthesised mouse down and up), pan scrolls with momentum, long
  presses and touch drags. No touch-to-mouse mapping is written in the backend.
- **Frame pacing is a plain `CADisplayLink`**, paused while the app is not in the foreground
  (iOS terminates apps that submit GPU work from the background). `CAMetalDisplayLink`, which
  `gpui_apple` also offers, is a later optimisation.
- **Metal shaders compile at launch** (`runtime_shaders`) so CI needs no Metal toolchain download.
- **No scene manifest.** The app uses the classic app delegate and one `UIWindow`.

- **CI runs on `macos-15-intel`.** GitHub's Apple Silicon macOS runners were short of capacity and
  dropped queued jobs after 15 minutes ("not acquired by Runner of type hosted"). An Intel host
  cross-compiles the arm64 iPhone binary fine, and the simulator job builds `x86_64-apple-ios`
  to match the Intel simulator.

## cfg gates

None outside `crates/ios` and `gpui_ios`, which compile to nothing off iOS.

## Known gaps

- **What has actually run.** In CI, on an Intel Mac runner, the app launched on an iPhone 16
  x86_64 simulator, stayed running for 20 seconds, and its screenshot held the background
  (95.8%), the button (1.3%) and white text pixels. Nothing was tapped, because `simctl` cannot
  tap, and nothing has been installed on a real iPhone or run on arm64 hardware. The device
  `.ipa` compiled and packaged but has never been signed or installed.
- `gpui_ios` does not implement yet: the on-screen keyboard and text input (`UIKeyInput`), the
  clipboard, the Files document picker, alerts (`prompt`), keyboard insets, the ProMotion
  frame-rate range, and external displays.
- Nothing has been run on a simulator or a device yet. Compiled-only claims are marked as such.
- `gpui_apple`'s `build.rs` gates on the host OS, not the target, so a Linux host cannot
  cross-check it. The macOS runner is the check.
