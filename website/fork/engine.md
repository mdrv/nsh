---
title: Engine additions
description: "What mdrv/nsh adds over upstream NSH: Wayland layer-shell windows, exclusive-zone control, cross-window overlay anchors, hover on enter, the onPanMove drag stream, and more."
order: 10
group: capabilities
---

# Engine additions

`mdrv/nsh` carries the patches mdrv's apps need on top of upstream, kept
minimal and independent, each re-submitted upstream when feasible. The
full log — why, what, and how each is verified — is the engine's
[MDRV.md](https://github.com/mdrv/nsh/blob/main/MDRV.md). This page is
the map.

## Windows on Wayland's layer shell

A bar, a panel, an on-screen keyboard or a wallpaper is not a window the
window manager places; it is a layer surface. A window with a
`screenAnchor` or at level `aboveDock` becomes one when it opens:

- `screenAnchor` — any set of the screen's edges, all sixteen named
  (`top`, `bottomLeft`, `fullBottom`, `leftRight`, `all`, …).
- `exclusiveZone` — `none` (the default) or `auto`, the window's size
  plus its margin.
- `layerNamespace` — the compositor's layer rules select by it; the
  window's id by default.
- `layerKeyboard` — `auto`, `none`, `onDemand` or `exclusive`.
- `level` — `aboveDock` (overlay), `desktopIcon` (bottom), `desktop`
  (background, new; kept at the floor of the z-order on Windows too),
  the rest the top layer.
- `display` selects the output.

On Linux, an anchored window the app gave neither a size nor
`sizeToContent` fits its content along the edges it is not stretched
on. Verified on Hyprland; see `docs/dev/` in the engine for the layer
rules per surface. See also [Windows](../docs/windows.md) for the
upstream window model this extends.

## `WindowExclusiveZone::Ignore`

`exclusiveZone: none` claims no room but still **moves for other
windows' zones** — with the keyboard open, a bar strip gets pushed off
its edge. `Ignore` maps to layer shell's `-1`: the window claims no
room and no other window's zone moves it either. Bar strips and menu
scrims use it; the shell's on-screen keyboard keeps `auto` so windows
beside it still make way.

## An overlay anchored to an element of another window

An overlay can follow an element beside itself, but not an element of
another window — a bar strip's popup cards (the shell's strip) live in
their own layer windows. Each layer window now reports its origin on
the screen, and an overlay whose anchor belongs to another window
translates the anchor's box by the two origins; place and flip rules
are the same as within a window. Until its own window's origin report
lands, the overlay paints off-screen rather than at a guessed place, so
a card's first frame is a correct one.

## Hover on enter

On Linux, hover ran from motion, and a pointer can arrive without one —
warped onto a view, or a pen's first contact. The `enter` of a motion
controller is now answered as a motion: hover styles and
`onMouseEnter` start the moment a pointer enters, before it moves.

## `onPanMove`, the continuous drag stream

`onPanStart` / `onPanEnd` carried only the ends of a drag, so an orbit
could jump once per gesture or stop at the viewport's edge.
`onPanMove` delivers `PanMove` between them — translation from the
start and velocity — on the view the pan was claimed on, wherever the
pointer goes. A Blender-style orbit keeps updating past the viewport's
edge. Linux delivers it today; Android's event-kind numbering is
guarded by a core test so the kind can land there safely. See
[Touch and gestures](../docs/touch-and-gestures.md) for the pan model.

## A reloading image keeps its picture

On Linux, setting a new `src` used to drop the old texture and paint
nothing until the replacement decoded: a white flash per swap. The view
now parks the previous picture as stale, draws it until the new load
completes, and lets it go then. See
[Images and assets](../docs/images-and-assets.md).

## The picker still picks after a pick

The emoji picker's `recent` prop updates from inside `on_select`, which
re-renders the list on every pick; a click after a pick lands on
freshly mounted cells. The picker keeps emitting `Select` across that
rebuild, with a test shaped like the shell bar's picker.

## Transparency on Linux

Upstream's own transparency rule clears a transparent window's painted
base since v0.12, when it moved above the menus style sheet
(`STYLE_PRIORITY`). The fork's second provider — one priority above the
menus sheet, carried since 2026-12-02 — retired on 2026-12-31
(`6d256e6ee`): a bar built without it measured the same strip alpha
(~0.72) on Hyprland, pixel-identical to the provider build. The
2026-12-24 opaque result came from the pre-0.12 line, where the rule was
not yet upstream's. Nothing for an app to do: mark the window
`transparent`. See [Linux](../docs/linux.md) for the platform notes.

## Status

Four patches carry an `_upstream? yes` mark in MDRV.md —
hover-on-enter, `onPanMove`, the stale image, the layer shell — and the
log records how every patch survives each upstream sync: a sync checks
the fork's added lines against the merged tree, line by line.
