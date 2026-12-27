# mdrv/nsh fork notes

This fork (github.com/mdrv/nsh) carries the patches the mdrv apps need on
top of [longbridge/nsh](https://github.com/longbridge/nsh) (upstream,
Native Shell / NSH). The changes are hard to keep as out-of-tree patches
and have not been merged upstream. Development is heavily LLM-assisted,
verified against mdrv's own apps.

Crates keep their upstream names for now. A rename (mdrv-nsh) is cosmetic,
touches hundreds of identifiers, and has no functional reason yet — it is
deliberately deferred (see the bottom of this file).

## Consuming the fork

Path deps for local development (the fork's own apps do this today):

    [dependencies]
    nsh-core = { path = "/g/nsh/crates/nsh-core" }
    nsh-base = { path = "/g/nsh/crates/nsh-base", default-features = false }

Nothing is published to crates.io. An app names the revision it builds
in an `nsh.rev` file, which its CI checks out of this repository beside
the app (`mdrv-nsh-shell`, `mdrv-timer`); locally the checkout sits
beside the app and is path-depended on. The fork cuts no tags of its
own (2026-12-24): an app's `nsh.rev` names a commit and needs none;
`mdrv-1` (2026-12-08) was dropped for that.

Upstream's crates are on crates.io under the same names, so an `nsh`
built from this tree is only the fork's for a Rust app when the CLI sees
itself as a checkout's build (`<root>/target/<profile>/nsh`, through a
link too): it then patches the workspace it generates to that checkout.
Any other build takes nsh's crates from crates.io at this tree's version,
which at a synced release tag is a published one. Nothing here touches
the apps above: they path-depend, whatever builds them.

## Sync history

**2026-12-27: merged upstream v0.11.1 (the release tag, 1 commit).**
The target is the tag itself (`9b9260cd8`, "release: Prepare version
0.11.1 (#8134)": one squash commit on `upstream/release/0.11` whose
parent is v0.11.0, "204 of the 464 changes cherry-picked, plus the
version bump", no public API added or removed, not on upstream's main).
Merged on `sync-v0.11.1` (a worktree under `target/`) on a Windows
machine this time, then fast-forwarded into `main`; `windows` rebuilt on
it (a merge of its old tip `53273439c` and the new `main`, with the tree
of `main`). 540 files, three conflicts:

- `Cargo.toml`: the fork's `gtk4-layer-shell = "0.8"`, and upstream's
  new `pango` with `v1_44`.
- Linux `system.rs`: upstream's sheet moved to `STYLE_PRIORITY`
  (`USER + 1`) and its first rule narrowed to the window element, the
  descendant selectors having gone into the menus sheet (#7524,
  upstream's own fix of the white base); `install()` is `pub(crate)`.
  Kept, in order: the fork's `TRANSPARENT_CSS` above upstream's block,
  upstream's one `add_provider` call, the fork's debug line and its
  provider at `APPLICATION + 1`, now under upstream's sheet. The fork's
  two longhand lines in `CSS`'s first rule are superseded by #7524, and
  its three cascade-comment lines were reworded for the new order (the
  transparency section says what is left to check).
- `docs/dev/windows.md`: upstream's Input and Text inputs rows, the
  fork's `windowDrag` clause carried into the Input row.

Every other patch is where it was: of the fork's 2,536 added lines in
48 files, the five above are the only ones gone. Upstream's v0.11.1
touched three files the fork's Linux hunks live in (`image.rs`,
`input.rs`, `window.rs`), none in the fork's functions; read, as
nothing here compiles them.

Textually clean and wrong, caught by the first Windows check: two
`unsafe` blocks nested in upstream's outer one in `chrome.rs`'s
`press_moved` (`unused_unsafe`, edition 2024), on the fork's line since
the grab cursors and unseen by the Linux rounds' cross-target check.
Dropped.

Caught by a window, 2026-12-28: a `desktop`-level window opened above
every other app's. `shell::sync` sends it to `HWND_BOTTOM` before
`show_as_it_is` shows it, and the showing's activation raises it; a
click on it and `focus()` did the same, and nothing put it back.
Upstream's `desktopIcon` takes the same path, and its doc said so
("later activation can raise the window"). `shell::keep_floor`, from
the window procedure's `WM_WINDOWPOSCHANGING` arm, sets
`hwndInsertAfter` back to `HWND_BOTTOM` for a change that would raise a
window of those levels. A test shows three windows off-screen (a hidden
window's place follows no raise: a probe saw `HWND_TOP` do nothing to
one) and raises them as activation does; without the fix it fails at
"Desktop stays under a raise". In the fork-check app (`examples/_fork-check`, untracked; its windows off-screen, so the desktop stays the user's), launched the way it was before the fix: the `desktop` window opened at the bottom of the z-order, under every other app's window, in four runs (before: above them), and stayed there while a normal window took `HWND_BOTTOM` under it. A raise from the probe is refused by Windows (a background process cannot bring a window above the foreground one, checked with a second form), so the raises are the unit test's. The tray's colored icon resisted the probe for a while: it sits in the overflow, whose chevron exposes no UI Automation pattern to open it, and `NIM_GETICON` from another process gives nothing; `svg_declares_color` has a test now.

The clean run, still 2026-12-28 (the user away; the windows on screen, the main one moved to a free corner first, every click guarded by `WindowFromPoint`): hovering the `windowDrag` caption shows the open hand, the `grabbing` box the fist, the body the arrow; the press on the caption turns the cursor to the fist at once and keeps it through the move loop; the window follows a (+120,+60) drag exactly, the app's own `bounds` agreeing with `GetWindowRect`. The `desktop` window stayed at the bottom (z 7 of 9) before and after. The colored tray icon was read at last: the overflow flyout (`NotifyIconOverflowWindow`) screenshotted and pixel-counted, red 110 and white 209 pixels where `icon.svg` puts its red circle and white check — colors kept.

Caught by that test: `svg_declares_color` tried three digits after six
had parsed, so a gray's first digits (`#808080` → `88`, `00`, `88`) read
as a short color and a gray SVG kept its gray instead of taking the
theme's color. Six digits are one color now, three only when six did not
parse.

Verified, Windows MSVC (stable 1.100.1): `cargo check --workspace
--all-targets`; `cargo clippy --workspace --all-targets` (manifest
warnings only, upstream's off-target crates); the Windows clippy line
with `nsh-extra` (no warnings); `cargo build -p nsh-cli` and
`-p nsh-windows-host`; `cargo +nightly fmt --all --check`; `cargo test
--workspace --no-fail-fast` before the fixes: 12,119 passed, 9
failed, none the fork's. Five in `nsh-platform-windows` (`text::grown`,
`keyboard`) and one in `nsh-js` pass serially; two in `nsh-core` are
upstream tests new in v0.11.1 that fail on Windows paths
(`file:///unused.png` has no drive for `file_url_path`;
`daemon/main.mjs` keeps its slash against a canonical path);
`only_a_new_workspace_starts_from_the_app_lock` is the known one.
After the fixes: the Windows test line serially
(`-- --test-threads=1`) passes, nsh-platform-windows 1,069 (11 ignored),
nsh-windows-host 3, the Windows clippy line and fmt clean;
`nsh test examples/counter/App.tsx --trace`
at 50 ops, 50 mount items, 15 nodes.

The GUI of `mdrv-ds`, the one consumer on a moving branch (its
`[patch.crates-io]` names `branch = "main"`, its lock holds
`e9bcf8a3f`, the 0.8.0 line), was checked out of its checkout: with
that `Cargo.toml` and no lock, cargo now resolves its six nsh crates to
crates.io's 0.8.1, upstream without the patches; with the requirements
at `"0.11.1"` and the patches on this tree's paths, `cargo check
--all-targets` passes (ten warnings, one of nsh: `set_clipboard_text`
returns an `Answer`). Not run. Its report:
`C:\g\_ext\nsh-sync\reports\2026-12-28-nsh-fork-0.11.1-for-mdrv-ds.md`.

Not run: everything not Windows. No Linux here (no WSL): the fork's
Linux hunks were read against upstream's changes, not compiled, and the
layer shell, the transparency, `onPanMove` and the stale picture wait
for a Hyprland run (the fork's CI workflow lacks
`libgtk4-layer-shell-dev` too). The Apple and Android targets, wasm32
(not installed), the GPUI workspace's tests (its clippy with
`nsh-platform-gpui/dev` passed on stable, one manifest warning), the jank
benchmark and the apps' gates.

**2026-12-24: merged upstream v0.11.0 (the release tag, 1,897 commits).**
The target is the tag itself (`02c8f4fba`, 122 commits behind upstream's
main that day), so the fork's version and `Native.java` sit at a
published release. Merged on `sync-v0.11.0` (a worktree under
`target/`), then fast-forwarded into `main`; a formatting-only sweep of
30 files (2026-12-11, stashed as "formatting-only sweep") was set aside
first, and `windows` was rebuilt on it (a merge of its old tip, whose
tree is `main`'s now). Nineteen conflicts, and two patches a clean merge
broke:

- `README.md`: the banner again. `Cargo.lock`: upstream's, regenerated
  for `gtk4-layer-shell`.
- `core/mod.rs` and `core/tests.rs` (deleted upstream): `core/mod.rs`
  was split (15,420 lines into `core/*.rs`) and the tests into 65 files
  under `core/tests/`. The fork's lines went with their subject:
  `window_origins` and `set_window_origin`, the layer-surface
  `sizeToContent` rule in `window_command`'s `OpenWindow` arm, and
  `HANDLED` now live in `core/config.rs`, `core/windows.rs` and
  `core/helpers.rs`; the three window tests (`an_overlay_follows_…`,
  `a_window_is_anchored_to_…`, `a_layer_surface_fits_…`) in
  `core/tests/rust_windows.rs`.
- `ops.rs` and `Native.java`: thirteen kinds upstream appended (Ready …
  TextInput, 97–109) took PanMove's place. It is last again, 110.
  `WINDOW_LEVELS` in `access.rs` lists upstream's `screenSaver` and the
  fork's `desktop`.
- `WindowLevel` (`#[non_exhaustive]` since 0.10) gained `ScreenSaver`
  beside `Desktop`, in the macOS, Windows and GPUI arms.
- Linux `system.rs`: upstream's `ensure_initial_dark()` runs first, then
  the fork's install guard. Linux `window.rs` `open()`: upstream opens a
  window the core already laid out at its content size without a resize
  (`core_laid_out_at_content_size`); a layer surface keeps the fork's
  size rule and the old path, as it learns its size only when mapped.
- Windows `input.rs`: the grab cursors' imports beside upstream's new
  ones. The docs: upstream's rows and paragraphs, plus the fork's layer
  rows, `desktop` level and `windowDrag` clause.

Textually clean and wrong, caught by the build: `deny_window_attributes`'
`layerKeyboard` block called a closure upstream had replaced
(`self.each` now), and the pointer's `enter` handler in `install_on`
called `hover` and `link_cursor` as they were. `hover` takes the event's
`hit` and links the cursor itself now: the handler calls
`hover(&surface, x, y, None)`, as upstream's `Simulated::Hover` arm
does. `app.rs`'s `login_item` line, at column 0 since a fork commit, is
indented again.

Textually clean and wrong, caught by a click: `anchor_lies_across` (the
fork's) gave `window_of` the anchor's node id where it takes a slot key,
as it had since 2026-12-05. The packaged bar stops with it too, at a
tooltip's appearing; on the merged line it was met as a click on the
keyboard button after which the engine had stopped at `invalid key` and
the bar answered no word. Fixed after the merge, with a core test (the
cross-window overlay section has it). After the merge too,
`79e238bcc`'s arm was retired (_Retired patches_).

What moved under the patches: upstream's own style sheet now carries the
transparency rule's text, and the second provider is still needed (the
transparency section has the pixels). A CLI that is not a checkout's
build takes nsh's crates from crates.io (see "Consuming the fork").

The bar and the launcher built from the merged tree ran in the packaged
ones' place for a check (release build): the strip's two surfaces and
the keyboard's where they were (`osk-0`, the monitor reserving 310 with
it open, as before), the launcher opening, the strip's pixels equal to
the packaged bar's, idle CPU 0.83 % over 30 s for either. A virtual
pointer (`/dev/uinput`, a script of the session's) clicks where no other
tool here can: its hover shows the button's wash and its tooltip, and
after the fix the keyboard opens at the button's click while the strip
hides and shows. The keyboard's own key wash, the control card and the
picker are the hand's.
A debug bar logs nsh 0.11's "a signal was written in an effect" at
`bar/src/shell.rs:327` (`mounted`, a latch reset after the slide-out):
for the shell to move into a listener.

Verified: `cargo check` and `cargo clippy --workspace --all-targets`
(nine warnings, all upstream's lines under this machine's clippy);
nsh-core 3,190 (upstream's timer-driven
`state_tasks_props_and_the_environment` failed once under the full
run's load, and passed alone and in the next run); nsh-platform-linux
422 without a display; nsh-base
1,967 (`--features emoji-picker --test base`); nsh-engine 158
(`--features websocket`); nsh-cli 868; nsh-dev 64; `nsh test
examples/counter/App.tsx --trace` at 50 ops, 50 mount items, 15 nodes.
`x86_64-pc-windows-gnu` and wasm32 (`nsh-platform-web`, `compiler`)
check green; `nsh-platform-android` clippies for `aarch64-linux-android`
in the NDK's environment with lints capped; the GPUI workspace checks on
nightly (`nsh-platform-gpui`, `--all-targets`, `dev`). The apps' gates
on it: mdrv-timer's (35 tests) and mdrv-nsh-shell's (158; the bar's
slider fills 0.11's two hidden `AccessibilityValue` fields with
`..Default::default()`, and the shell takes `quickjs-jit = "=0.15.3"`).
Two upstream tests fail for what they assume of the machine, not for the
merge: `local_bundle_anchors_its_canonical_parent_without_metadata_authority`
asserts `TMPDIR` is not under `/tmp` (green with `~/.cache/…`), and
`only_a_new_workspace_starts_from_the_app_lock` asserts a generated
workspace gets no lock when the app has none to share — at the published
tag crates.io has `nsh-core 0.11.0`, so `share_release` resolves it and
writes one.

Not run: the Apple targets (`ring`'s build wants an Apple C toolchain),
`cargo xtask clippy-android` as it stands (it denies warnings, and this
machine's clippy flags an upstream line of `nsh-base`), the jank
benchmark, the compat checker.

This machine's stable toolchain (1.99.1) is older than upstream's CI:
`cargo +nightly fmt --all --check` differs on one upstream file
(`windows/canvas/tiles.rs`), and the GPUI workspace's `gpui-fast` uses
`mem::DropGuard`, which that stable lacks.

**2026-12-04: merged upstream/main (the v0.8.1 line, 256 commits).**
Merged on a topic branch (`sync-v0.8.1`, in a worktree under `target/`,
with no target directory of its own), then fast-forwarded into
`linux+android` once the checks below had passed. The target is
upstream's main of that day (cf8b2f4c9, v0.8.0-305), not the `v0.8.1`
tag: the tag is on `release/0.8`, a branch of cherry-picks, and main
holds every change of it (103 of the release branch's commits are
patch-identical on main, five of the other six are there under their
own titles, and the last is the version bump) and 195 later ones. One
conflict, in `nsh-engine/src/lib.rs`: the fork's `Message::WindowOrigin`
arm and upstream's four new overlay arms (`RootOverlayArea`,
`RootOverlayRoom`, `OverlayPlaced`) were added at one spot; both are
kept, upstream's first.

Every patch survived. Checked line by line: of what the fork had added
since the previous base, 1,425 non-blank lines in 37 files, none is
missing from the merged tree. PanMove still closes `EventKind`
(`PAN_MOVE = 96` in `Native.java`; the order test is green), the
`layer::sync` call is at `window.rs:1127`, and the fork differs from
upstream in 37 files: 20 under core, engine, base and the Linux
platform; a `WindowLevel::Desktop` arm in the macOS, Windows and GPUI
crates (in a `match` that still covers the enum's five variants) and
`PAN_MOVE` in Android's `Native.java`; the rest are the docs, five
compat cases, `README.md`, `Cargo.toml`, `Cargo.lock` and this file.

What the merge moved under the patches: upstream's "overlay: Show
every anchored overlay past its window on the desktops" (#3985) draws
an anchored overlay that does not fit its window in a popup of its own
(`nsh-platform-linux/src/popup.rs`; an `xdg_popup` on Wayland). It
places after the fork's cross-window translation in `overlay_origin`,
so the anchor a popup is placed by is the translated one, and the core
test of that still holds. In the bar it shows: the strip's tooltips,
which flipped below the strip, now paint above it over the window
beneath, and hide when the pointer leaves; and the headless title test
of the bar read the screen before the fake compositor's answer landed
(it waits for it now, mdrv-nsh-shell `462617e`). It does not retire the
cross-window patch: there the overlay still belongs to the window its
anchor is in. Upstream also moved the motion controller's `leave` into
`pointer_left` (`input.rs`), which clears what `79e238bcc`'s arm
clears (retired 2026-12-24: _Retired patches_).

Verified: `cargo build -p nsh-cli`, `cargo check --workspace` and
`cargo clippy --workspace --all-targets` (one warning, upstream's own,
in `nsh-core`'s tests); the tests of `nsh-core` (2,199), `nsh-base`
(`--features emoji-picker --test base`: 1,381), `nsh-engine` (83, and
506 with `--features websocket`), `nsh-cli` (561), `nsh-dev` (44) and
`nsh-platform-linux` (298, without a display, as upstream's CI runs
them), the fork's own three among them; `nsh test
examples/counter/App.tsx --trace` at 56 ops, 50 mount items and 15
nodes, the counts of `docs/dev/performance.md`; clippy for
`wasm32-unknown-unknown` (`nsh-platform-web`) and the gpui workspace;
and the bar on Hyprland: the strip at `y = 1044` under the open
keyboard, a key washed by a pointer that enters and cleared when it
leaves, a strip tooltip shown and hidden, the control card and the
picker. Built in release, the bar idles as the 0.1.1 package does
(0.95–1.00% of a core against 0.85–1.00%, 20 s each, pointer off the
bar; a debug build of the same tree idles at 2.55%).

Not run: the other desktops and Android (no device here; the fork's
change in each is the one arm or constant above), `cargo xtask compat`
(the checker's checkout is three commits behind, with its uncommitted
pan patch as told below), `examples/bench/jank/jank.py`, and a hover
that moves within one surface: on this Hyprland session a warped
pointer's motion reaches a client only when it changes surface (a
plain GTK4 program behaves the same), so that one takes the hand. The
tests want a `TMPDIR` outside every Cargo workspace (inside one, cargo
finds the workspace above a test's own project), and no `xvfb-run`
exists on this machine.

**2026-12-02: merged upstream/main (the v0.8.0 line, 444 commits).**
Six conflicts, all small. `README.md` again (kept the fork banner). The
desktop and capabilities docs, English and zh-CN (four files): upstream
grew `pointerEvents: "box-none"` on the same rows the fork documents the
layer shell on — both kept, upstream's row wording first. New:
`Native.java` — upstream removed the `Share` and `AuthSession` event
kinds and renumbered the Java opcodes to 90–95; the fork's `PAN_MOVE`
follows them as **96**, matching the merged `EventKind::ALL`, where
PanMove sits at index 96 (the events macro in `nsh-core/src/ops.rs`
defines the order; `kind_from` reads Java's number as an index). The
three patches survived: the pan-move patch is PanMove-last again, the
layer patch's `layer::sync` call moved to `window.rs:1100`, and the docs
note kept its Screen row. Verified: `cargo check --workspace` and the
Linux platform crates (`nsh-platform-linux`, `nsh-linux-host`,
`nsh-linux-app`, all targets) clean.

**2026-11-16: merged upstream/main (v0.5.0 nightly line, 752 commits).**
The merge retired three of the five patches — upstream built the same
features, in most places better:

- **Global shortcuts** (was 321201ca): upstream ships
  `register_global_shortcut` / `unregister_global_shortcut` /
  `unregister_all_global_shortcuts` on the desktop element with
  registration answers (`Answer<bool>` — the desktop's accept/refuse is
  delivered, not guessed), tray support, and the Linux portal flow
  documented down to the Hyprland bind. Our simpler fn is deleted.
- **Rust-app capabilities** (was d690f0a4): upstream reads
  `nsh.json` `capabilities` for Rust apps (`app_access` →
  `capabilities_ref`); the runner-side `policy_from_manifest` is gone.
- **`baseParts`** (was 03770fba): upstream's `rust_sets()` serves a Rust
  app `nsh/base`'s core part only — "registering every part would link
  every component into the module, the ones the app never makes
  included" — which is our size win (bench: 10.78 MB → 5.15 MB main
  wasm, brotli 2.63 MB → 1.33 MB) without the knob. Apps drop
  `"baseParts"` from `nsh.json`; the key is unknown now.
- Upstream also gained the input surface mdrv games asked for:
  continuous `on_pinch` (`PinchEvent.delta` per event), `on_key_down` /
  `on_key_up` (`KeyEvent` with the DOM's `key`/`code`), `on_mouse_up`,
  `PinchPhase`.

**2026-11-21: merged upstream/main (the v0.6.1 line, 101 commits).**
One conflict (`rust_app.rs`), complementary: upstream added per-crate
`opt-level = 0, debug = true` for the app's own and nsh's checkout crates
(quick rebuilds, still debuggable); our wildcard strip of dependency
debuginfo sat outside it. Both kept then.

**2026-11-24: merged upstream/main (250 commits).**
One conflict (`README.md`, kept the banner). The merge retired the dev-profile
patch: upstream now writes `[profile.dev.package."*"] opt-level = 3,
debug = "line-tables-only"` for every generated workspace (plus a `shared`
release-shaped profile), which covers the debuginfo bloat and additionally
builds dependencies at speed — strictly better than our `debug = false`
only table, so ours is dropped. The three remaining patches survived; the
`onPanMove` hook was re-fitted to upstream's rewritten pan plumbing
(`pan_move` now reports through `pan_payload` with the pointer, so it keeps
velocity).

**2026-11-26: merged upstream/main (the v0.7.1 line, 222 commits).**
Two conflicts. `README.md` again (kept the banner). New:
`nsh-platform-linux/Cargo.toml` — upstream replaced the GStreamer crate
dependencies with a run-time-loaded `libloading` (`src/gst.rs`, the
`sound` feature now lists `dep:libloading`); the fork kept
`gtk4-layer-shell` and took upstream's `libloading` line. The three
patches survived unharmed: upstream never touched `image.rs` and its
`input.rs` changes (`set_cursor`, `touchpad_hold`) sit outside the pan
plumbing, and `layer.rs` stays fork-only (the `layer::sync` call moved to
`window.rs:1025`). The compat checker's checkout still carries its
uncommitted `nsh_has_pan_move` patch; `cargo xtask compat` uses the dirty
checkout as-is.

## Patches

### core + engine + linux: an overlay anchored to an element of another window (2026-12-03)

_Why._ An overlay can follow an element beside itself, but a strip's
popups live in their own layer windows: an element of the strip was out
of reach, so every card sat at a hand-picked offset that broke whenever
the strip changed shape.

_What._ The platform reports each layer window's origin on the screen
(`resize` and after a layer re-sync, through the new
`EngineControl::set_window_origin` → `Core::set_window_origin`), and an
overlay whose anchor belongs to another window translates the anchor's
box by the two origins (`Core::overlay_origin`'s `across_windows`). The
place and flip rules are the same as within a window.

Verification: a core test drives two windows and asserts the overlay's
frame across six origin changes (`an_overlay_follows_its_anchor_into_
another_window`); `layer::axis` has a unit test per layer-shell rule
(strip, keyboard, panel, top strip); the bar's date and calendar cards
were screenshotted above, below, beside-left and beside-right of the
clock, the card's edge at the clock's edge with a 6 px gap.

_Since 2026-12-05._ A card placed before its own window's origin was
reported stood where the window happened to start — the bar's date
card flashed at the screen's top-left until the report caught up.
`across_windows` now holds (returns `None`) while the overlay's own
window has no origin report: `overlay_origin` parks the overlay far
off its window's screen for that frame, and the report's
`needs_layout` lays the overlay out again the moment the report
lands, so the first frame a card paints is a correct one. The test
asserts the parked frame and the restored one.

_Since 2026-12-05, later._ A window is also told an overlay room for
popups of _another_ window's overlays (#3985), and the room's
platform-placed path was answering the card's placement with reports
that were never its own — the card wandered between three origins in
one hover. An overlay anchored across windows keeps the placement
computed here (`anchor_lies_across` tells it from one the platform
placed); with that, the card holds one origin and the bar needed no
gate of its own.

_Fixed 2026-12-24._ `anchor_lies_across` gave `window_of` the anchor's
node id where it takes a slot key: both are `u32`, so nothing said so.
The fault dates from 2026-12-05 (f9e6add0f), and it is a tooltip that
shows it: a platform-placed overlay anchored to the button's view. A
pointer resting on a strip button long enough for one ends the engine
at `invalid key` (`window_of`: `core/windows.rs` on the v0.11.0 line,
`core/mod.rs` on the 0.8 line), and the bar answers no word after it.
The packaged bar (mdrv-bar 0.1.4) stops the same way; on the merged
line it was met as a click on the keyboard button that did nothing. The
key is looked up from the id, and an anchor whose node is gone lies in
no window: the platform's place is taken, as for any other overlay. The
core test
`a_platform_placed_overlay_anchored_to_a_view_of_its_window_takes_the_
platform_s_place` makes ids and keys part ways first, and failed with
the bar's panic before the fix.

### linux: hover the view a pointer enters (b29796f45, 2026-12-03)

_Why._ Hover ran from a motion only, and a pointer can arrive without
one: warped onto a view, or a tablet pen's first contact. It crosses
into the window, which is an enter, and legacy controllers never see
a crossing: nothing named the window's root for the pick, so the
view's `hover:` styles and `onMouseEnter` never started until the
pointer moved. The bar's keyboard keys and the strip's tooltips stood
still under a pointer that was already there.

_What._ `install_on` (`nsh-platform-linux/src/input.rs`) answers the
`enter` of the motion controller, which upstream had for its `leave`,
as it answers a motion: it names the root window (`input.window_root`,
through a `WeakRef` captured before the legacy closure takes its own),
sets `input.last`, then `hover`, `link_cursor` and `mouse_moved`. A
surface under test is skipped, as the legacy handler skips the real
pointer: there the agent's pointer is the only one.

No test of its own: the file's tests are pure functions (upstream's CI
has no display) and a `testing()` surface skips the hook. Covering it
wants a native driver under xvfb (`nsh test <app> --target linux`).

- _upstream?_ yes: a pointer that enters without a motion is every GTK
  app's case, not a layer shell's.

### base: the picker still picks after a pick (2026-12-03)

_Why._ The bar's emoji picker updates its `recent` prop from inside the
`on_select` handler, which re-renders the list on every pick. A click
after a pick lands on freshly mounted cells, so the picker must keep
emitting `Select` across that rebuild — this was suspected once and had
no test.

_What._ `tests/base/emoji_picker.rs` gains `Tabbed`, a harness shaped
like the bar's picker (one group, no search, `recent` a reactive prop
the handler itself updates) and `a_pick_after_a_pick_still_picks`, which
picks three times across the two rebuilds and hears a `Select` after
each. Run it with the feature the module is gated behind, and the
target is the shared `base` binary:

    cargo test -p nsh-base --features emoji-picker --test base a_pick

### linux: transparency (2026-12-02)

_Why._ A layer-shell window marked `transparent` launched opaque: GTK
painted a solid white base under its whole surface, so the compositor
blended against white instead of the desktop. Two platform faults stacked.
`install()` marked its one-shot guard done before a `GdkDisplay` existed,
so the style sheet never installed at all; and once it did, the menus
style sheet — attached later at the same `APPLICATION` priority — painted
its light-scheme root background (`white`) onto every widget carrying the
scheme's root class, including a transparent window's root view. GTK
paints each widget's own CSS background before its snapshot, so that
white sat under everything, folded into the render pass as an opaque
clear, and never blended.

_What._ `install()` now only flips the guard once a display exists, and a
second provider carries the transparency rules one priority above the
menus style sheet (`nsh-platform-linux/src/system.rs`):

    window.nsh-transparent, window.nsh-transparent .nsh-light,
    window.nsh-transparent .nsh-dark { background-color: transparent;
                                        background-image: none; }

The rules stay scoped to `nsh-transparent` windows so every other
window keeps its theme background, and `background: none` shorthand is
not used — GTK resolves it, but the explicit longhands are what actually
clear the painted base in this cascade. Verified on Hyprland: the bar's
strip pixels at launch equal the exact `0.72 × slate + 0.28 × wallpaper`
blend, with no hide/show cycle needed.

Checked again at v0.11.0 (2026-12-24): upstream's own style sheet carries
this rule's text since then, at `APPLICATION`, and the second provider is
still what works. A bar built without it shows its strip at `(34, 37, 46)`
at every sampled point, the wallpaper gone (the menus style sheet is
attached after it at that priority); built with it, the pixels are the
packaged bar's.

Checked again at v0.11.1 (2026-12-27, read on Windows, no pixels): the
merge kept the second provider, now under upstream's sheet, which moved
to `USER + 1` with its rule narrowed to the window element. The
descendant selectors went into the menus sheet (#7524), upstream's own
fix of the white base, which covers a transparent window's root and
leaves the user's theme alone (`a_user_theme_leaves_a_transparent_window_clear`);
the fork's two longhand lines in upstream's rule are superseded by it.
Whether the provider is still needed is the same pixel check as above,
on Hyprland, not yet made.

### core + linux: `WindowExclusiveZone::Ignore` (2026-12-02)

_Why._ A layer window with `exclusive_zone: none` maps to layer shell's
`set_exclusive_zone(0)`: it claims no room of its own, but it still
**moves for other windows' zones** — with the keyboard open (`Auto`),
Hyprland pushed a bar strip up off its edge and left the strip's reserved
margin as an empty band of wallpaper.

_What._ `WindowExclusiveZone::Ignore` in `nsh-core/src/desktop/window.rs`,
mapped to layer shell's `exclusive_zone` of `-1` in
`nsh-platform-linux/src/layer.rs`: the window claims no room and no other
window's zone moves it either. A strip anchored to an edge stays there
whatever takes room beside it. Bar strips, its reveal strip and menu
scrim use `Ignore`; the keyboard keeps `Auto` so windows beside it still
make way. Verified on Hyprland: with the keyboard open (238 px tall,
`Auto`), the bottom strip stays at `y = 1044` flush with the edge and the
keyboard sits exactly above it, with no wallpaper band.

### linux + core: windows on Wayland's layer shell (674350bf, extended 2026-11-30)

_Why._ A bar, a panel, an on-screen keyboard or a wallpaper is not a window
the window manager places. It is a layer surface: the compositor anchors it
to the screen's edges, stacks it above or below every window, and keeps the
other windows clear of it. GTK cannot open one; `gtk4-layer-shell` can, and
only for a window it initializes before that window is realized. Upstream
has no layer-shell code (no `layer_shell`, `zwlr_layer` or `layer-shell`
anywhere).

_What._ A window with a `screenAnchor`, or at `aboveDock`, becomes a layer
surface when it opens:

- `screenAnchor` is a set of edges, all sixteen named (`top`, `bottomLeft`,
  `fullBottom`, `leftRight`, `all`...). Before: ten fixed anchors and no
  edge strip, so a full-width bar could not be expressed.
- `exclusiveZone`: `none` (the default, as before) or `auto`, the window's
  size plus its margin.
- `layerNamespace`: the compositor's layer rules select by it; the window's
  id by default (before: every surface was `nsh`).
- `layerKeyboard`: `auto` (none when `focusable` is false, else on demand),
  `none`, `onDemand` or `exclusive` (which needs `windows.overlay`).
- `level`: `aboveDock` is the overlay layer, `desktopIcon` the bottom one,
  `desktop` (new) the background one, the rest the top one. Before: top and
  overlay only.
- `display` selects the output.
- Sizing. On Linux, an anchored window that the app gave neither a size nor
  `sizeToContent` fits its content along the edges it is not stretched on,
  and the platform gives no default size on a stretched or fitted axis.
  Before, GTK measured an nsh root at nothing, so such a surface came out
  200 px, or took the launch size of a plain window.

_Verified_ on Hyprland 0.57.2 (the spike in `/g/nsh-layer-test`): a bar
1920x36 at the bottom, a 48 px strip on the left, a popup along the top, a
pill in a corner and a surface on the background level, each where its
anchors say; the bar and the strip reserved 36 and 48 px; fourteen
open/close cycles without an error. Through `nsh run`, an `overlay` window
280x94 at the bottom right above the other windows, and the bar with
`layerKeyboard: "exclusive"` receiving what `wtype` typed in a focused
view. Two surfaces that both reserve room and meet in a corner leave it to
whichever mapped last, and a surface that reserves nothing is placed in
the room the others left. The other platforms compile `desktop` as their
desktop-icon level and were not built here. Windows, 2026-12-28: that
level was the bottom of the z-order only until the window's first
activation, and a `desktop` window opened above every other app's;
`shell::keep_floor` keeps it through raises now (the sync entry of
2026-12-27 has it). The GPUI crate's Windows arm maps the level the
same way and is not patched; macOS has a real level band.

_Not yet._ An output leaving while a window is on it. The compositor then
closes the layer surface, and `gtk4-layer-shell` 1.3 forwards that as a
close request only when asked (`set_respect_close`, behind the crate's
`v1_3` feature, which needs the 1.3 library to build). Unasked, no close
request reaches the window and the app hears nothing. The check needs a
second output: a session configured in Lua cannot enable a headless one at
runtime.

- _upstream?_ yes: one `WindowLevel` variant, three window attributes and
  anchors as edge sets. The sizing rule is Linux-only in the core.
- _ci?_ upstream's runners have no `libgtk4-layer-shell`, so its own
  scheduled workflows (they run on this fork's default branch every
  three hours) cannot build the dependency. They are disabled on the
  fork; running them again needs a CI patch that installs the library.

### linux: stale picture behind a reloading image (87f1ab4)

Setting a new `src` used to drop the old texture immediately and paint
nothing until the replacement decoded: a white flash per swap, many a
second for a viewport fed frame by frame (`ImageSrc::rgba` from a renderer,
camera previews). The view now parks the previous picture as `stale`,
draws it until the new load completes, and lets it go then.

- _upstream?_ yes, for any app animating a `<Image>` source.

### core + linux: `onPanMove`, the continuous drag stream (e50943b)

`onPanStart` / `onPanEnd` carried only the ends of a drag, so a
Blender-style orbit could jump the camera once per gesture or, via
`onWheel`, feel stepped. `EventKind::PanMove` is delivered between them
with the same `EventPayload::Pan` (translation from the start, velocity),
on the view the pan was claimed on, wherever the pointer is.

Upstream's `onMouseMove` (0.6.x) carries buttons and coordinates, but only
to the views under the pointer as it moves: a drag that leaves the
viewport stops updating. Pan targetting is what the orbit needs.

`PanMove` closes `EventKind` and `Native.java` numbers it last. The
kinds' order is a protocol: Android sends a kind as its index, so a kind
placed among them turns every kind after it into its predecessor there
(a focus heard as a submit, a refresh as a pan move). e50943b placed it
fourth, and Android read every later kind wrong until it moved; the
core test `androids_event_codes_follow_the_kinds` guards the order.
Upstream's kinds come first at every sync: since v0.11.0 thirteen of
them (Ready … TextInput, 97–109) precede it, and it is 110.
Android does not fire `onPanMove` yet: only the Linux platform does.

- _upstream?_ yes — it is the missing middle of the existing pan events.

## Retired patches

### linux: clear the hover on the pointer's leaving (79e238bcc, 2026-12-03; retired 2026-12-24)

_Why._ The Wayland leave event never reached the hover bookkeeping, so
the views recorded as hovered stayed hovered: moving the pointer back
over the same view heard nothing, since the enter diff found nothing
new — a hover that works once and then never again.

_What it was._ `T::LeaveNotify` had an arm in the event match: it
cleared the hovered views (and the cursor's link) from the inside out,
as the DOM's `pointerleave` does, so a re-enter entered again.

_Why it went._ Since #3985 (2026-12-04) upstream's `pointer_left`
clears the same two things from the motion controller's `leave`, which
is what a real pointer's leaving runs; the arm sat in the legacy match,
which a crossing never reaches. Shown before it went (2026-12-24, the
v0.11.0 line, the merged bar on Hyprland under a virtual pointer
through `/dev/uinput`), with and without the arm alike: a keyboard key
washes on enter and clears on leaving for another app's window, on
moving to the next key and on reaching the strip; a tooltip shows and
hides; the keyboard's button opens and closes the keyboard. `handle`
has no other sender of a leave. nsh-platform-linux: 422.

### cli: lighter dev profiles for the generated workspace (retired 2026-11-24)

`write_workspace_manifest` added `[profile.dev.package."*"] debug = false`.

The problem was real and measured: an app whose crates pull Bevy
(`nsh-bevy-test`) linked its development runner for over an hour and
peaked ~10 GB of RSS — dependency debuginfo alone (bevy_render, wgpu,
hickory, ...) dwarfs everything else. Upstream now emits the same wildcard
with `debug = "line-tables-only"` and `opt-level = 3`, so the bloat is
gone and dependencies actually run at speed; the app's own crates keep
full debuginfo (`opt-level = 0, debug = true`), where breakpoints live.

Pair it with mold in the app (`.cargo/config.toml`,
`rustflags = ["-C", "link-arg=-fuse-ld=mold"]`) — that part is per-app,
not patched into the CLI.

## Tooling

No upstream-diff guard yet (mdrv-gpui has `script/check-upstream`).
Adopt one when the diverged-file count stops fitting in this file's
Patches sections.

A sync checks its patches by line: what the fork added since the
merge-base is the diff from it to the fork's tip, and every non-blank
line of that must still be in the merged tree (2026-12-04: 1,425 lines
in 37 files, none missing; 2026-12-24: 1,957 lines in 46 files, 30 gone,
each one re-homed, renumbered, re-wrapped by rustfmt or reworded in a
merge; 2026-12-27: 2,536 lines in 48 files, 5 gone, all in one file:
two superseded by upstream's own fix, three reworded in the merge).
The script is `survive.py`, out of tree: `/g/_ext/nsh-sync/` (on Linux;
the 2026-12-24 run's copy was in the vault,
`/x/m/v270/nsh/71-syncing-the-fork.md`) and `C:\g\_ext\nsh-sync\` (on
Windows, with the Win32 probe scripts under `windows\`). A file upstream
splits needs the
check told where its lines went (`tests.rs=…/tests/rust_windows.rs`), or
it counts them lost. A grep for a patch's symbol is
not that check: a wrong path, or a symbol upstream uses too, reads as
a lost patch.

## Branch policy

`main` is the fork's working line and the repo's default branch (since
2026-12-08, when `linux+android` was merged into it and retired): it
carries the patches and every Linux/Android fix, synced to upstream at a
release tag. `windows` was retired on 2026-12-28 like `linux+android`
before it: every Windows-only pick had landed on `main` (the grab
cursors, the colored tray icon, the desktop floor), its tree was
identical to `main`'s, and its only own commits were cherry-picks of
`main`'s own — a name without content. The fork works on `main` only.
Push to `origin` only when work has soaked. Sync with upstream in a
worktree, so the checkout
the apps path-depend on stays on the line until the checks pass:

    git fetch upstream --tags
    git worktree add -b sync-vX.Y.Z target/sync-vX.Y.Z main
    git -C target/sync-vX.Y.Z merge --no-commit --no-ff vX.Y.Z

Check there, commit, then fast-forward `main`. A merge that is clean
textually is not right: the 2026-12-08 one left a call missing an
argument upstream had added (`pan_payload`'s `cancelled`), and the Linux
build was broken at the tip until cbf28eaf3. Build on the real target
before committing.

Retired with the 2026-11-30 branch cleanup: the old `main` (a stale
upstream snapshot), the pre-cleanup `linux` (its only real fix, the
colored SVG tray icon, was cherry-picked as d741112f2), and
`mdrv-oq/tray-api` — all four of its commits (core `host_call`, the
android standalone host, the `nsh/host` answers, the dispatch log) were
absorbed by upstream's v0.7 line (`host_call`/`host_call_with`/
`on_host_event` prelude exports, the android `nsh/host` channel and
`Limits::standalone()`), so no pick was needed.

Keep patches minimal, independent and re-submit upstream when feasible;
drop them from this file when they land. Eval notes and benchmarks live
out of tree (`/x/m/v270/nsh/`, never committed).

The compat checker (`target/nsh-compat/nsh-compat`, once `cargo xtask
compat`) lived under the target directory and is gone with it (found
2026-12-24); upstream's v0.11.0 line has no `xtask compat` any more (its
`nsh compat` records a Rust nshm's own API). It pinned this checkout's
`nsh_core`, and its `events` case needs to know the pan payload for
`onPanMove`: the checkout carried an uncommitted `nsh_has_pan_move`
build-script cfg and a shared `pan_payload` in `src/apps.rs` for it.
Re-create it, and that patch with it, before relying on a compat run.

## Consumers

- `nsh-bevy-test` (`/g/nsh-bevy-test`) — Bevy 3D viewport embedded in an
  nsh app (drag-orbit, pinch zoom, WASD walks the duck); the game-input
  eval app.
- `nsh-bench` (`/g/_ext/nsh-bench`) — the visual/scroll benchmark and the
  web-size eval app.
- `nsh-layer-test` (`/g/nsh-layer-test`) — layer-shell +
  global-shortcut demo, the verification app for the layer-shell patch.
- `mdrv-nsh-shell` (`/g/mdrv-nsh-shell`) — the bar and the launcher of
  mdrv's session with their crates (`nsh-tray`, `nsh-osk`, `nsh-hyprland`,
  …): what the layer shell, `WindowExclusiveZone::Ignore`, the cross-window
  overlay anchor and the hover patches are for. Pins `nsh.rev`.
- `mdrv-timer` (`/g/mdrv-timer`) — a full-screen countdown timer on the
  desktop module (tray, sound, window modes). Pins `nsh.rev`.
- `mdrv-ds` (`C:\g\mdrv-ds`; the GUI crate `crates/windows/gui` is its
  own workspace) — the tray dashboard and the pad's launcher as a
  standalone Rust app: the overlay grant for a root without a declaration,
  `screenAnchor: "all"` on the launcher, the tray. Its `[patch.crates-io]`
  names `branch = "main"`, not a revision, and its lock holds
  `e9bcf8a3f` (the 0.8.0 line): the move to the 0.11 line is its own
  migration (a check of it is in the 2026-12-27 entry).
- `nsh-bench-gpui-host` (`/g/_ext/nsh-bench-gpui-host`) — the benchmark's
  GPUI host.
- `mdrv-oq` (`/g/mdrv-oq`) — a Git dependency on `mdrv-oq/tray-api`, a
  branch retired since (above); its commits need a new pin.

## Considered, not patched

- **Renaming the fork** (`mdrv-nsh`): cosmetic, high churn, no functional
  reason yet. Revisit when the fork needs a public identity of its own.
- **Trimming nsh-engine / nsh-platform-web's `nsh-base` features**:
  impossible from the app side; upstream's `rust_sets()` delivers the win
  for Rust apps automatically.

- **Retiring the second transparency provider** once upstream's style
  sheet carries the rule: it does since v0.11.0, and it is not enough
  (2026-12-24): built without the provider the strip is opaque, as the
  transparency section records. At v0.11.1 upstream moved the
  descendants' rules into the menus sheet (#7524), which may be what the
  provider was making up for: a bar built without it, on Hyprland,
  decides. Not taken further.
