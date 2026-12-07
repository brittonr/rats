# Mobile applications

`mobile/met-showcase-mobile` and `mobile/iced-showcase-mobile` are the first
Rats mobile application shells. They run the production Meteorite and Iced
showcase trees on Android; the Meteorite shell uses Dioxus 0.7's mobile
renderer, and the Iced shell uses a native winit/tiny-skia runner.

This document records a bounded first target, not general mobile support for
Ratcore, Subwayrat, Ratzilla, or downstream applications.

## Claim and boundary

| Surface | State on 2026-11-01 | Evidence |
| --- | --- | --- |
| Android Meteorite arm64 application | Built, installed, launched, and interacted with on a physical Pixel 9 Pro Fold running Android 16 (SDK 36) | `tools/build-mobile-android.sh --verify --device 53011FDKD000TX`; APK package `ch.robitzs.rats.metshowcase`, label `Meteorite`; cold launch 384-423 ms across verified runs; theme toggle, dialog, and page scroll observed; no fatal logcat output |
| Android Iced arm64 application | Built, installed, and launched on the same Pixel 9 Pro Fold; all five showcase sections reached through touch tabs | `tools/build-mobile-iced-android.sh --verify --device 53011FDKD000TX`; APK package `ch.robitzs.rats.iced`, label `Rats Iced`; theme, chrome, dialog, adapters, and workspace tabs rendered; chrome `File` published a message; dialog `Delete` produced `activated:dialog.basic.delete`; cold launch 148-180 ms; no fatal logcat output |
| Android Iced Workbench arm64 shell | Source and NativeActivity build script added; shared Iced update path host-tested; **not built or run on a device here** | `mobile/iced-workbench-mobile`; `tools/build-mobile-workbench-android.sh`; `cargo test -p iced-workbench app::tests::platform_events_reach_the_one_model`; `cargo xtask check workbench` emits the Android cell blocked after checking unset `ANDROID_HOME`/`ANDROID_NDK_HOME`/`ANDROID_NDK_ROOT` and no attached device; this is not a runtime claim |
| Android debug builds | Reproducible on this Linux host with Android platform 35/build-tools 35.0.0/NDK 29.0.14206865, JDK 21, `dx 0.7.10` for Meteorite, and the pinned Iced fork for Iced | `tools/build-mobile-android.sh` / `./tools/check-workspace.sh mobile-android`; `tools/build-mobile-iced-android.sh` / `./tools/check-workspace.sh mobile-iced-android` |
| iOS application source and configuration | Present in the same crate and `Dioxus.toml`; **not built or verified here** | `mobile/met-showcase-mobile/Dioxus.toml`; `tools/build-mobile-ios.sh`; `dx build --platform ios` stops on this Linux host at the missing Apple SDK |
| Subwayrat terminal UI, Ratzilla | Unchanged; not mobile targets | Their existing renderer and host-portability documents remain authoritative |
| Release signing, Play Store/App Store delivery, accessibility, performance, touch-gesture parity, all devices/OS versions | Not claimed | This target is a debug, single-device first step |

On 2026-11-02 both Android build scripts were rerun against the same Pixel 9
Pro Fold: Meteorite cold-launched in 406 ms and rendered its showcase; Iced
cold-launched in 163 ms and rendered the theme tokens. These are fresh
foreground/render checks, not a rerun of every interaction recorded below.

The Meteorite Android application is a real Dioxus mobile application: the
Rust UI runs on the device and renders through the platform WebView. It is not
the `met-showcase` WASM bundle packaged in a browser shell. The Iced Android
application is a native winit application: the Rust UI runs on the device,
`iced_tiny_skia` renders into a pixmap, and a main-thread wgpu pipeline presents
it.

## Layout

| Path | Role |
| --- | --- |
| `mobile/met-showcase-mobile/` | Standalone application workspace (`[workspace]`), `dioxus = { features = ["mobile"] }`, Dioxus app entrypoint, Android/iOS bundle configuration |
| `mobile/met-showcase-mobile/android/MainActivity.kt` | Custom Android shell: Back dispatches Escape before finishing; polls the showcase theme to set system-bar icon appearance |
| `mobile/iced-showcase-mobile/` | Standalone application workspace (`[workspace]`), native winit event loop, main-thread wgpu surface, tiny-skia renderer, and wgpu blit |
| `mobile/iced-workbench-mobile/` | Standalone application workspace (`[workspace]`), native winit event loop for the Workbench, main-thread wgpu surface, tiny-skia renderer, and wgpu blit; forwards normalized input to `iced-workbench` |
| `meteorite/crates/met-showcase/src/lib.rs` | Production showcase tree; exposes `pub fn app()` |
| `meteorite/crates/met-showcase/src/main.rs` | Web binary entrypoint; calls `dioxus::launch(met_showcase::app)` |
| `meteorite/crates/met-showcase/Cargo.toml` | `web` feature (default) owns `dioxus/web`, `dioxus-primitives/web`; the mobile workspace selects `default-features = false` |
| `iced/crates/iced-widgets` and `iced/crates/iced-showcase` | Shared Iced adapters and showcase tree; compiled unchanged for Android against the pinned 0.15-dev fork |
| `tools/build-mobile-android.sh` | Build, APK inspection, optional install, foreground/logcat verification |
| `tools/build-mobile-iced-android.sh` | Cargo NDK build, signed NativeActivity APK assembly, optional install/foreground/logcat verification |
| `tools/build-mobile-workbench-android.sh` | Cargo NDK build, signed NativeActivity APK assembly for the Workbench, optional install/foreground/logcat verification |
| `tools/check-workspace.sh mobile-android` / `mobile-iced-android` | Maintained build profiles |

Both mobile packages are intentionally outside the root Cargo workspace.
Dioxus's mobile renderer depends on Wry/Tao, and the Iced shell owns an Android
event loop and a wgpu blit; either would otherwise enter every Linux
`cargo test --workspace` and lint graph.

## Prerequisites

- Dioxus CLI `0.7.10` (`dx`); either the upstream release binary or
  `cargo install dioxus-cli --version 0.7.10 --locked`.
- Rust `1.96.1` with the Android target installed:
  `rustup target add aarch64-linux-android`.
- Android SDK platform 35, build-tools 35.0.0, platform-tools, and NDK
  29.0.14206865.
- JDK 17 or newer; this host used OpenJDK 21.0.12.1+1.
- `ANDROID_HOME`, `ANDROID_NDK_HOME`, and `JAVA_HOME` exported.
- The Iced shell uses `cargo` directly with the NDK linker, `CC`, and `AR`
  variables set by its build script; it does not need `dx` or Gradle.

This workstation uses Nix-provided SDK components assembled into a writable
SDK root. The exact components were:

```text
platforms/android-35          android-sdk-platforms-35
build-tools/35.0.0            android-sdk-build-tools-35.0.0
ndk/29.0.14206865             android-sdk-ndk-29.0.14206865
platform-tools                android-sdk-platform-tools-37.0.1
licenses/android-sdk-license  androidenv-android-sdk-license
```

## Android

```bash
export ANDROID_HOME="$HOME/.cache/rats-android-sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/29.0.14206865"
export JAVA_HOME=/path/to/jdk-21

# Build only
tools/build-mobile-android.sh

# Build, install, launch, require foreground focus, and fail on fatal logcat
tools/build-mobile-android.sh --verify --device <adb-serial>

# The maintained workspace profile (build only)
./tools/check-workspace.sh mobile-android
```

The default target is `aarch64-linux-android`; `--target x86_64-linux-android`
builds the emulator ABI. Debug APKs are large (the last verified arm64 APK was
116 MB) because they retain native debug symbols.

Equivalent direct command:

```bash
cd mobile/met-showcase-mobile
dx build --platform android --target aarch64-linux-android
```

The APK is written below
`$CARGO_TARGET_DIR/dx/meteorite/debug/android/app/app/build/outputs/apk/debug/`
(`app-debug.apk`). The generated manifest identifies
`ch.robitzs.rats.metshowcase`, `minSdkVersion 24`, `targetSdkVersion 35`, and
the `arm64-v8a` native library.

### Observed device verification

| Check | Result |
| --- | --- |
| Device | Pixel 9 Pro Fold (`comet`), Android 16, SDK 36, `arm64-v8a` |
| Install | `adb install -r -t app-debug.apk` succeeded |
| Launch | `am start -W` returned `Status: ok`, `LaunchState: COLD`; `TotalTime` was 384 ms and 423 ms across verified runs |
| Foreground | `mCurrentFocus` contained `ch.robitzs.rats.metshowcase/dev.dioxus.main.MainActivity` |
| Interaction | Tapping the theme control changed the page from dark to light and back; tapping **Open evidence dialog** rendered the modal with `dialog=true`; the sticky section nav jumped to **Mobile UI Primitives**; a vertical swipe scrolled the gallery |
| Logcat | No `FATAL EXCEPTION`, Rust panic, or fatal `AndroidRuntime` output |
| APK | `package: name='ch.robitzs.rats.metshowcase'`, `application-label:'Meteorite'`, `native-code: 'arm64-v8a'` |

The physical device was verified on its cover display while folded. The inner
display is a second Android display and was not part of this proof.

### Mobile layout adjustments

The showcase root now uses the `met-showcase-root` class. Below 640 CSS px it
reduces page padding, adds `env(safe-area-inset-*)` padding, wraps
`.met-hstack` rows, and allows long diagnostic `output` text to wrap. These
changes affect the web showcase only at narrow viewport widths and keep the
desktop layout unchanged. A sticky `met-mobile-nav` row links to the top, Vault,
Mobile, Buttons, Forms, Data, Layout, and Edge sections; each section divider
gets a stable `met-section-*` anchor and the links scroll the WebView with
`scrollIntoView`. The nav is hidden above 640 CSS px.

The custom `MainActivity.kt` handles both shell gaps. Hardware Back first
hides an accepting soft keyboard, then focuses a visible shortcuts backdrop or
dispatches Escape for an open dialog; only when none exists does it finish the
activity. A 500 ms poll mirrors
`data-met-showcase-theme` to the status/navigation bar icon appearance through
`WindowInsetsController` (API 30+) or the legacy system-UI flags.

Verified on the x86_64 `herdr` AVD: Back changed
`data-met-runtime-dialog` from `true` to `false` while the activity remained
foreground; a second Back returned to the launcher. Switching from dark to
light changed the status-bar icons from light to dark. Physical-device Back and
system-bar behavior are not re-verified here.

## Iced Android status

The Iced showcase is a **supported Android arm64 target** on the Pixel 9 Pro
Fold. It mounts the production `iced-showcase` tree behind five touch tabs —
theme, chrome, dialog, adapters, and workspace — and each section renders with
correct text and backgrounds. Chrome buttons and the dialog `Delete` control
publish application messages.

The maintained dependency is the `ibaryshnikov/iced` fork at revision
`1296490`, version `0.15.0-dev` (`ICED_SOURCE` / `ICED_REVISION` in
`iced-showcase`). The audited **0.14.0** release does not work on Android:

- `iced_winit 0.14.0` uses `winit::platform::modifier_supplement`, which winit
  gates to desktop platforms, so it does not compile for Android.
- Its runner cannot create an Android event loop because winit requires the
  `AndroidApp` from `android_main`.
- Its text/layout path renders root text but loses text inside containers,
  rows, and nested sections when the window scale factor is a phone density.

The 0.15-dev fork fixes those Android paths; `iced-widgets` and
`iced-showcase` compile **unchanged** against it. The Android shell owns the
platform integration:

- `android_main` receives the `AndroidApp` and builds the winit event loop with
  `with_android_app`.
- A main-thread wgpu surface and device are created before the software
  renderer; `iced_tiny_skia` draws the scene and a small wgpu pipeline uploads
  and presents it. `iced_wgpu`'s asynchronous compositor surface creation is
  not used.
- The viewport is the native physical size and the phone density is its scale
  factor; the tiny-skia pixmap is uploaded to the wgpu surface 1:1.

### Iced commands

```bash
export ANDROID_HOME="$HOME/.cache/rats-android-sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/29.0.14206865"
export JAVA_HOME=/path/to/jdk-21

tools/build-mobile-iced-android.sh --verify --device <adb-serial>
./tools/check-workspace.sh mobile-iced-android
```

The APK is package `ch.robitzs.rats.iced`, label `Rats Iced`, with the
`iced_showcase_mobile` native library. It is a debug-signed NativeActivity APK,
not a Gradle/dx project.

### Observed Iced device verification

| Check | Result |
| --- | --- |
| Device | Pixel 9 Pro Fold, Android 16, SDK 36, `arm64-v8a` |
| Build | `cargo build --release --target aarch64-linux-android` + aapt2/jar/zipalign/apksigner |
| Install/launch | `adb install -r -t iced-debug.apk`; `am start -W` returned `Status: ok`, `LaunchState: COLD`, 176-180 ms |
| Gallery | Five touch tabs switch between `theme.tokens`, `chrome.shell`, `dialog.basic`, the component adapters, and `workspace-shell` replay; each section rendered with text |
| Input | `input tap` on the chrome `File` button published `Message::NoOp`; dialog `Delete` produced `activated:dialog.basic.delete` and updated the outcome line |
| Shell label | `iced=0.15.0-dev · backend=tiny-skia+android` |
| Logcat | No Rust panic, `FATAL EXCEPTION`, or fatal `AndroidRuntime` output |

The desktop Iced evidence moved with the same fork: 62 `iced-showcase` library
tests pass, the five checked visual PNGs are byte-identical, and the compile,
visual-manifest, X11, and Wayland receipts were regenerated with
`iced_version: 0.15.0-dev`. `tools/check-iced-boundaries.sh` pins the git
source, revision, feature set, and inverse dependency tree.

### Iced limits

- The 0.15-dev fork is a development revision, not a released crates.io
  version. A future 0.15 release should replace it and regenerate the same
  receipts.
- iOS is not attempted for Iced; the shell is Android-only.
- The Android shell uses the software tiny-skia renderer plus a wgpu blit, not
  the wgpu renderer path. Performance, touch-gesture parity, accessibility,
  release signing, and all-device coverage are not claimed.
- Drag-to-scroll within a section was not verified; the five section tabs are
  the maintained navigation path.

## Folio package cutover

`mobile/folio-cutover` prepares the Iced shell to take over Folio's permanent
Google Play identity. This is a **package/identity cutover profile**, not an
EPUB reader; the current shell is the Iced showcase and must not be published
as a Folio update until the reading features and data migration land.

| Item | Value |
| --- | --- |
| Package | `ch.robitzs.folio` |
| Label | `Folio` |
| Version | `0.1.0` / code `2` in `mobile/folio-cutover/version.env` |
| SDK | min `30`, target `36`, compile `36` |
| ABI / native library | `arm64-v8a` / `libiced_showcase_mobile.so` |
| Launcher icon | Folio adaptive icon, `#2F5F9E` background |
| AAB signer | Folio upload key (`~/.config/folio/upload-keystore.p12`, alias `upload`) |

```bash
tools/build-mobile-folio-android.sh --apk --aab
```

Artifacts land under `target/folio-cutover/`: a debug-signed installable APK,
and a validated upload-key-signed AAB. The AAB has no dex (`hasCode=false`),
one uncompressed 16 KB-aligned arm64 library, the Folio icon/label, and a
manifest checked for package, version, min/target SDK, and non-debuggability.

The cutover does not read Folio's `files/library.json`, `files/books/*.epub`,
or `files/covers/*.png`, and it has no EPUB import, reader, positions, sync, or
foldable layout. Those are the blocking gaps before a real replacement; reuse
or extract Folio's pure engine from `~/git/epub-gpui/rust`. See
[mobile/folio-cutover/README.md](../mobile/folio-cutover/README.md) for the
Play sequence and non-claims.

## Folio reader shared-model cutover

The experimental Iced reader at `mobile/folio/app` consumes the shared Ratcore
models for fold posture, the back stack, generated task slots, reading-theme
contrast, and scrubbers. The reading themes Paper, Sepia, Night, and Black are
declared as explicit role tokens in `app/src/appearance.rs`; the host tests run
`ratcore::theme_tokens` at the Low, Normal, High, and Highest text-contrast
levels and fail with the theme, level, pair, and ratio when a token drops below
its declared floor. Page and chapter progress tracks use
`ratcore::scrubber::Scrubber` through `iced_widgets::scrubber`: dragging only
previews, release commits once to the page and, when text/audio sync is on, the
linked narration position, and cancel commits nothing.

`cd mobile/folio/app && cargo test --locked` covers the saved-locator parity
test (flat to half-opened to flat, plus a Contents open/close, with
byte-identical `library.json`), the linked 30%→70%→50% release/cancel scrub
scenario, and the theme contrast failures. Those are host tests. No Pixel 9 Pro
Fold run of the shared-model slice exists yet; the device posture check remains
the remaining evidence gap.

The reader reports its Android hinge and posture through
`ratcore::posture_layout::PostureFacts` in `app/src/android.rs`; the shared
projection returns page, hinge, content, and tabletop-controls rectangles and
keeps every page clear of the hinge, and `iced_widgets::posture` converts those
rectangles without computing geometry of its own. `Auto`, `One page`, and
`Spread` choose how the projection is asked; changing posture never writes a
new locator. Android Back is ordered by
`ratcore::back_stack::next_back` over the existing `FocusGraph` modal frames,
so three Backs close Display, Contents, and the reader in that order while the
saved locator stays byte-identical. Catalog refreshes and narration seeks use
`ratcore::task_slots::GenerationSlot`: a completion from a superseded request
is reported stale and cannot replace the current shelf or chapter.

`mobile/folio/app/Cargo.toml` takes path dependencies on `ratcore` and
`iced-widgets`, never the reverse. `cargo xtask check downstream-authority`
scans both shared trees for `folio_engine`/`folio_reader` names and dependencies
and fails naming the file and downstream type if Folio authority leaks
upstream. `cargo xtask check mobile-folio` builds the debug-signed showcase APK
under the cutover identity; it is not a reader device run.

On 2026-12-07 the authority command set passed on this host:
`cargo test -p ratcore -p iced-widgets -p rat-showcase` (unit, integration, and
doc suites, zero failures); the package `cargo fmt --check`; Folio's
`cargo test --locked` (117 passed, 1 ignored); and
`cargo xtask check iced-showcase hygiene downstream-authority mobile-folio`
(the Wayland smoke cell stays blocked as not requested). Building the APK
required regenerating `mobile/iced-showcase-mobile/Cargo.lock` after
`iced-widgets` gained its `rats-verify` path dependency. The Pixel 9 Pro Fold
posture pass through `tools/build-mobile-folio-reader-android.sh` remains
unrun; no device posture or inner-display evidence is claimed.

## iOS

The Meteorite crate is the iOS application definition. Building it requires
macOS with Xcode and the Apple SDKs; Rust code alone cannot produce an iOS
binary on this Linux host. Iced has no maintained iOS shell in this repository.

On a macOS machine:

```bash
tools/build-mobile-ios.sh
# or, with a booted simulator/device:
(cd mobile/met-showcase-mobile && dx serve --platform ios)
```

`tools/build-mobile-ios.sh` checks macOS, Xcode's iPhoneOS SDK, `dx`,
`rustup`, and the `aarch64-apple-ios`/`aarch64-apple-ios-sim` targets before
invoking `dx build --platform ios`. It exits 65 with the missing prerequisite
on Linux rather than pretending the target is supported.

`Dioxus.toml` sets the bundle identifier to `ch.robitzs.rats.metshowcase` and
the deployment target to iOS 15.0 for both platforms. `dx build --platform
ios` is **not** verified by any checked receipt in this repository. On this
Linux host the Apple Rust std targets can be installed, but a
`cargo check --target aarch64-apple-ios` still stops in `cc-rs` because
`xcrun` and the iPhoneOS SDK are unavailable.

## Validation

The library/bin split preserves the existing native showcase tests:

```text
cargo test -p met-showcase
43 passed; 0 failed
```

The web profile remains the default `web` feature, so
`./tools/check-workspace.sh meteorite-showcase-web` and the Dioxus web bundle
continue to select the same feature graph as before. The mobile workspace
selects `met-showcase` with `default-features = false`; `dioxus-web` is absent
from the Android dependency graph.

A direct `dx build --platform web` of `meteorite/crates/met-showcase` also
completed after the split. On this workstation the legacy `meteorite` workspace
config selects `clang`; the check used the host `gcc` linker override because
the unwrapped Nix clang package lacks the C runtime library path. This is a
host linker detail, not a source change, and the mounted Chromium harness was
not rerun.

## Next bounded steps

1. Verify iOS on a macOS host and record the exact Xcode/device/simulator
   receipt; do not promote an iOS cell before that.
2. Replace the pinned `ibaryshnikov/iced` 0.15.0-dev revision with a released
   0.15 once it exists, then regenerate the same Iced receipts.
3. Add mobile-first navigation to the showcases (both galleries currently open
   on their desktop evidence sections).
4. Synchronize Android system-bar appearance with the active theme and take
   inset values from the activity instead of CSS fallbacks.
5. Decide whether the Android applications become maintained renderer targets
   in `rats_verify::renderer_target_policy`; these first apps do not add them.
