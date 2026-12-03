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

Nothing is published to crates.io; when consumers pin instead of
path-depending, they will pin a git tag (none cut yet — cut one when the
patch set stabilizes, in the mdrv-gpui style `mdrv-nsh-<version>`).

## Sync history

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

### linux: clear the hover on the pointer's leaving (79e238bcc, 2026-12-03)

_Why._ The Wayland leave event never reached the hover bookkeeping, so
the views recorded as hovered stayed hovered: moving the pointer back
over the same view heard nothing, since the enter diff found nothing
new — a hover that works once and then never again.

_What._ `T::LeaveNotify` now has an arm in the event match: it clears
the hovered views (and the cursor's link) from the inside out, as the
DOM's `pointerleave` does, so a re-enter enters again.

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
desktop-icon level and were not built here.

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
Android does not fire `onPanMove` yet: only the Linux platform does.

- _upstream?_ yes — it is the missing middle of the existing pan events.

## Retired patches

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

## Branch policy

`linux+android` is the fork's working line and the repo's default branch:
it carries the patches and every Linux/Android fix, synced to upstream
main. `windows` sits on the same base with the Windows-only picks
(rebuilt on `linux+android`, force-pushed when refreshed). Push to
`origin` only when work has soaked. Sync with upstream:

    git fetch upstream && git merge upstream/main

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

The compat checker (`target/nsh-compat/nsh-compat`, `cargo xtask compat`)
pins this checkout's `nsh_core`, so its `events` case needs to know the
pan payload for `onPanMove`: the checkout carries an uncommitted
`nsh_has_pan_move` build-script cfg and a shared `pan_payload` in
`src/apps.rs` for it. Port it to the compat fork before relying on a
fresh clone.

## Consumers

- `nsh-bevy-test` (`/g/nsh-bevy-test`) — Bevy 3D viewport embedded in an
  nsh app (drag-orbit, pinch zoom, WASD walks the duck); the game-input
  eval app.
- `nsh-bench` (`/g/_ext/nsh-bench`) — the visual/scroll benchmark and the
  web-size eval app.
- `nsh-layer-test` (`/g/nsh-layer-test`) — layer-shell +
  global-shortcut demo, the verification app for the layer-shell patch.

## Considered, not patched

- **Renaming the fork** (`mdrv-nsh`): cosmetic, high churn, no functional
  reason yet. Revisit when the fork needs a public identity of its own.
- **Trimming nsh-engine / nsh-platform-web's `nsh-base` features**:
  impossible from the app side; upstream's `rust_sets()` delivers the win
  for Rust apps automatically.
