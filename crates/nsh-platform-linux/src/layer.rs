//! Wayland layer shell for the windows a compositor places over the
//! desktop: [`WindowKind::Overlay`] (a HUD, captions: transparent, never
//! the focus, above everything on every workspace) and any window the app
//! anchors with `screenAnchor`. Elsewhere — X11, or a compositor without
//! the protocol — the window stays a plain toplevel and the anchoring
//! attributes are ignored, like any attribute the platform cannot honor.
//!
//! The surface is the attributes': its layer is the window's `level`, its
//! edges and gaps `screenAnchor` and `screenMargin`, the room the other
//! windows leave `exclusiveZone`, the keyboard `focusable` and
//! `layerKeyboard`, and its name for the compositor's rules
//! `layerNamespace`. Stretched between opposite edges it is the screen's;
//! along the others it is its content's, which the core fits
//! (`sizeToContent`) and sends, since GTK measures a root at nothing.

use gtk4::{self as gtk, gdk, glib::object::ObjectExt, prelude::*};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use nsh_core::{
    Point, Points, Size,
    desktop::{
        DisplayId, SizeToContent, WindowAnchor, WindowAttributes, WindowExclusiveZone,
        WindowLayerKeyboard, WindowLevel,
    },
    geometry::point,
};

/// What only the window's opening knows and its layer surface is named
/// and placed by: the app's id of the window, which is the namespace it
/// takes unless the app sets one, and the display it opens on.
#[derive(Clone, Default)]
pub(crate) struct Placement {
    /// The app's id of the window.
    pub id: String,
    /// The display it opens on: the compositor's choice when unset.
    pub display: Option<DisplayId>,
}

/// Where a window keeps its [`Placement`].
const PLACEMENT: &str = "nsh-layer-placement";

/// Remembers `placement` for `window`. Before the window's attributes
/// are applied, which name its surface.
pub(crate) fn place(window: &gtk::Window, placement: Placement) {
    // SAFETY: the key is this module's and this its only write: the value
    // is a `Placement`, never one of another type.
    unsafe { window.set_data(PLACEMENT, placement) };
}

fn placement(window: &gtk::Window) -> Option<Placement> {
    // SAFETY: only [`place`] writes the key, with a `Placement`.
    let data = unsafe { window.data::<Placement>(PLACEMENT) }?;
    // SAFETY: the value lives as long as the window, which is borrowed
    // here, and is never replaced.
    Some(unsafe { data.as_ref() }.clone())
}

/// Where the compositor lays `window`, `size` wide and tall, on its
/// monitor: its top left corner in screen coordinates, by the anchors and
/// margins [`sync`] set, as the layer shell places a surface. An axis
/// anchored at both edges stretches from margin to margin; at one edge the
/// surface sits that margin off it; at neither it is centered, its margins
/// moving it from there. `None` for a window the layer shell does not
/// place: the compositor places that by its own rules, which nothing here
/// knows. For overlays anchored to an element of another window
/// ([`nsh_core::Core::set_window_origin`]).
pub(crate) fn origin(window: &gtk::Window, size: Size<Points>) -> Option<Point<Points>> {
    placement(window)?;
    let monitor = window.monitor().or_else(|| {
        gdk::Display::default()?
            .monitors()
            .item(0)
            .and_downcast::<gdk::Monitor>()
    })?;
    let screen = monitor.geometry();
    let side = |low: Edge, high: Edge, screen: i32, size: f32| {
        axis(
            window.is_anchor(low),
            window.is_anchor(high),
            window.margin(low),
            window.margin(high),
            screen,
            size,
        )
    };
    Some(point(
        Points(
            (f64::from(screen.x()) + side(Edge::Left, Edge::Right, screen.width(), size.width.0))
                as f32,
        ),
        Points(
            (f64::from(screen.y()) + side(Edge::Top, Edge::Bottom, screen.height(), size.height.0))
                as f32,
        ),
    ))
}

/// Where the layer shell lays a surface along one axis of a screen
/// `screen` points long, by the window's anchors and margins on that
/// axis's two edges and the `size` it takes there: anchored at the low
/// edge (or both), it starts `low`'s margin off that edge; at the high
/// edge alone, it ends `high`'s margin short of that edge; at neither it
/// is centered, its margins moving it from there.
fn axis(low: bool, high: bool, margin_low: i32, margin_high: i32, screen: i32, size: f32) -> f64 {
    match (low, high) {
        (true, _) => f64::from(margin_low),
        (false, true) => f64::from(screen - margin_high) - f64::from(size),
        (false, false) => {
            (f64::from(screen) - f64::from(size)) / 2.0 + f64::from(margin_low - margin_high)
        }
    }
}

/// Whether this display offers the layer shell protocol. The library is
/// asked once: on X11 every ask logs a critical, and a process keeps one
/// display.
pub(crate) fn supported() -> bool {
    static SUPPORTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SUPPORTED.get_or_init(gtk4_layer_shell::is_supported)
}

/// Makes `window` a layer surface when `a` asks for one, and keeps its
/// layer, keyboard, anchors, margins and room with the attributes. Safe to
/// call again: the surface is initialized once, before the window is
/// mapped, and the rest is updated in place.
pub(crate) fn sync(window: &gtk::Window, a: &WindowAttributes) {
    if !asks(a) {
        return;
    }
    // Without the protocol (X11, a plain Wayland WM) nothing changes.
    if !supported() {
        return;
    }
    if !window.is_layer_window() {
        // Must precede the window's realization; [`crate::window::apply`]
        // runs before the first `present` of an app's own window.
        window.init_layer_shell();
        if let Some(monitor) = placement(window)
            .and_then(|p| p.display)
            .and_then(crate::window::monitor)
        {
            window.set_monitor(Some(&monitor));
        }
    }
    window.set_layer(layer(a.level));
    let id = placement(window).map(|p| p.id);
    let namespace = namespace(a, id.as_deref());
    // A change remaps the surface: only one that changed is set.
    if window.namespace().as_deref() != Some(namespace.as_str()) {
        window.set_namespace(Some(&namespace));
    }
    window.set_keyboard_mode(keyboard(a));
    // `Auto` is the window's extent along its edges, which the library
    // follows; a fixed `0` is none, and `-1` also keeps the other
    // windows' zones from moving it.
    match a.exclusive_zone.unwrap_or_default() {
        WindowExclusiveZone::None => window.set_exclusive_zone(0),
        WindowExclusiveZone::Auto => window.auto_exclusive_zone_enable(),
        WindowExclusiveZone::Ignore => window.set_exclusive_zone(-1),
    }
    let margin = a
        .screen_margin
        .flatten()
        .map(|s| (round(s.width.0), round(s.height.0)))
        .unwrap_or((0, 0));
    // An unanchored overlay keeps no edge: the compositor centers it.
    let anchor = a.screen_anchor.flatten().unwrap_or_default();
    for (edge, on, m) in edges(anchor, margin) {
        window.set_anchor(edge, on);
        window.set_margin(edge, m);
    }
}

/// Whether `a` asks for a layer surface: anchored, or above the dock
/// (an overlay kind's level).
pub(crate) fn asks(a: &WindowAttributes) -> bool {
    a.screen_anchor
        .flatten()
        .is_some_and(|anchor| anchor != WindowAnchor::None)
        || a.level == Some(WindowLevel::AboveDock)
}

/// The default size of a window with `a`, given the size the app gave it
/// (`given`, its `defaultSize`). A layer surface is the screen's along the
/// edges it is stretched on and its content's along the others (`sizeToContent`,
/// which the core sends as it lays out), so neither gets a default: one only
/// adds area the pointer lands on. Elsewhere the app's size counts. Other
/// windows get `fallback`.
pub(crate) fn default_size(
    a: &WindowAttributes,
    given: Option<(i32, i32)>,
    fallback: (i32, i32),
) -> (i32, i32) {
    if !asks(a) {
        return given.unwrap_or(fallback);
    }
    let anchor = a.screen_anchor.flatten().unwrap_or_default();
    let (fits_width, fits_height) = match a.size_to_content {
        Some(SizeToContent::Both) => (true, true),
        Some(SizeToContent::Width) => (true, false),
        Some(SizeToContent::Height) => (false, true),
        _ => (false, false),
    };
    let axis = |theirs: bool, given: Option<i32>| {
        if theirs { -1 } else { given.unwrap_or(-1) }
    };
    (
        axis(
            fits_width || anchor.has(WindowAnchor::Left) && anchor.has(WindowAnchor::Right),
            given.map(|size| size.0),
        ),
        axis(
            fits_height || anchor.has(WindowAnchor::Top) && anchor.has(WindowAnchor::Bottom),
            given.map(|size| size.1),
        ),
    )
}

/// The layer of a window at `level`: `AboveDock` is what an overlay
/// kind's defaults ask for, above everything; the desktop's levels are
/// under the other windows, the icons' above the wallpaper's.
fn layer(level: Option<WindowLevel>) -> Layer {
    match level {
        Some(WindowLevel::AboveDock) => Layer::Overlay,
        Some(WindowLevel::DesktopIcon) => Layer::Bottom,
        Some(WindowLevel::Desktop) => Layer::Background,
        _ => Layer::Top,
    }
}

/// How `a` takes the keyboard: an overlay never does, an anchored window
/// does on demand when it is focusable, unless the app says otherwise.
fn keyboard(a: &WindowAttributes) -> KeyboardMode {
    match a.layer_keyboard.unwrap_or_default() {
        WindowLayerKeyboard::OnDemand => KeyboardMode::OnDemand,
        WindowLayerKeyboard::Exclusive => KeyboardMode::Exclusive,
        WindowLayerKeyboard::None => KeyboardMode::None,
        WindowLayerKeyboard::Auto if a.focusable == Some(false) => KeyboardMode::None,
        WindowLayerKeyboard::Auto => KeyboardMode::OnDemand,
    }
}

/// The name the compositor's rules know the surface by: the app's, or
/// `id`'s. An empty one names nothing, so it is not one.
fn namespace(a: &WindowAttributes, id: Option<&str>) -> String {
    a.layer_namespace
        .as_ref()
        .and_then(|namespace| namespace.as_deref())
        .filter(|namespace| !namespace.is_empty())
        .map_or_else(|| id.unwrap_or("main").to_owned(), str::to_owned)
}

/// The anchors and margins the four edges get: the edges `anchor` has,
/// each with its gap, the margin's width for the horizontal ones and its
/// height for the vertical ones.
fn edges(anchor: WindowAnchor, margin: (i32, i32)) -> [(Edge, bool, i32); 4] {
    let (h, v) = margin;
    let has = |edge: WindowAnchor| anchor.has(edge);
    [
        (Edge::Top, has(WindowAnchor::Top), v),
        (Edge::Bottom, has(WindowAnchor::Bottom), v),
        (Edge::Left, has(WindowAnchor::Left), h),
        (Edge::Right, has(WindowAnchor::Right), h),
    ]
}

fn round(v: f32) -> i32 {
    (v.round() as i32).max(0)
}

#[cfg(test)]
mod tests {
    use nsh_core::desktop::WindowKind;

    use super::*;

    fn attributes() -> WindowAttributes {
        WindowAttributes::for_kind(WindowKind::Panel)
    }

    #[test]
    fn anchors_follow_the_edges() {
        let all = edges(WindowAnchor::All, (3, 4));
        assert!(all.iter().all(|(_, on, _)| *on));
        let bottom = edges(WindowAnchor::Bottom, (0, 8));
        assert_eq!(bottom[1], (Edge::Bottom, true, 8));
        assert!(!bottom[0].1 && !bottom[2].1 && !bottom[3].1);
        let corner = edges(WindowAnchor::BottomRight, (0, 0));
        assert!(corner[1].1 && corner[3].1 && !corner[0].1 && !corner[2].1);
    }

    #[test]
    fn an_edge_strip_spans_its_edge() {
        let bar = WindowAnchor::Bottom | WindowAnchor::Left | WindowAnchor::Right;
        assert_eq!(
            edges(bar, (12, 6)),
            [
                (Edge::Top, false, 6),
                (Edge::Bottom, true, 6),
                (Edge::Left, true, 12),
                (Edge::Right, true, 12),
            ]
        );
        // An overlay without an anchor keeps no edge.
        assert!(
            edges(WindowAnchor::None, (1, 1))
                .iter()
                .all(|(_, on, _)| !on)
        );
    }

    #[test]
    fn levels_are_layers() {
        assert_eq!(layer(Some(WindowLevel::Normal)), Layer::Top);
        assert_eq!(layer(Some(WindowLevel::Floating)), Layer::Top);
        assert_eq!(layer(None), Layer::Top);
        assert_eq!(layer(Some(WindowLevel::AboveDock)), Layer::Overlay);
        assert_eq!(layer(Some(WindowLevel::DesktopIcon)), Layer::Bottom);
        assert_eq!(layer(Some(WindowLevel::Desktop)), Layer::Background);
    }

    #[test]
    fn the_keyboard_follows_focusable_unless_set() {
        let mut a = attributes();
        assert_eq!(keyboard(&a), KeyboardMode::OnDemand);
        a.focusable = Some(false);
        assert_eq!(keyboard(&a), KeyboardMode::None);
        a.layer_keyboard = Some(WindowLayerKeyboard::Exclusive);
        assert_eq!(keyboard(&a), KeyboardMode::Exclusive);
        a.layer_keyboard = Some(WindowLayerKeyboard::OnDemand);
        assert_eq!(keyboard(&a), KeyboardMode::OnDemand);
        a.focusable = Some(true);
        a.layer_keyboard = Some(WindowLayerKeyboard::None);
        assert_eq!(keyboard(&a), KeyboardMode::None);
    }

    #[test]
    fn the_namespace_is_the_app_s_or_the_window_s() {
        let mut a = attributes();
        assert_eq!(namespace(&a, Some("bar")), "bar");
        assert_eq!(namespace(&a, None), "main");
        a.layer_namespace = Some(Some("osk".to_owned()));
        assert_eq!(namespace(&a, Some("bar")), "osk");
        a.layer_namespace = Some(Some(String::new()));
        assert_eq!(namespace(&a, Some("bar")), "bar");
    }

    #[test]
    fn a_layer_surface_is_its_content_s_where_it_is_not_stretched() {
        let fallback = (480, 360);
        assert_eq!(default_size(&attributes(), None, fallback), fallback);
        assert_eq!(
            default_size(&attributes(), Some((300, 200)), fallback),
            (300, 200)
        );
        let mut a = attributes();
        // A bar across the bottom: the screen's width, its content's height.
        a.screen_anchor = Some(Some(WindowAnchor::FullBottom));
        assert_eq!(default_size(&a, None, fallback), (-1, -1));
        // The app's height counts; the screen's width is the compositor's.
        assert_eq!(default_size(&a, Some((1920, 36)), fallback), (-1, 36));
        // A strip down the left: its content's width, the screen's height.
        a.screen_anchor = Some(Some(WindowAnchor::FullLeft));
        assert_eq!(default_size(&a, Some((300, 0)), fallback), (300, -1));
        // A corner is the app's size, or what its content fits.
        a.screen_anchor = Some(Some(WindowAnchor::BottomLeft));
        assert_eq!(default_size(&a, Some((200, 100)), fallback), (200, 100));
        a.size_to_content = Some(SizeToContent::Both);
        assert_eq!(default_size(&a, Some((200, 100)), fallback), (-1, -1));
        a.size_to_content = Some(SizeToContent::Height);
        assert_eq!(default_size(&a, Some((200, 100)), fallback), (200, -1));
        // An unanchored overlay is its content's.
        a.screen_anchor = Some(None);
        a.level = Some(WindowLevel::AboveDock);
        assert_eq!(default_size(&a, None, fallback), (-1, -1));
    }

    #[test]
    fn margins_round_and_stay_positive() {
        assert_eq!(round(-5.6), 0, "a negative margin is not an inset");
        assert_eq!(round(7.4), 7);
    }

    // The places a strip and its keyboard take on a 1920 × 1080 screen,
    // as Hyprland lays them: the strip's window is anchored left, right
    // and bottom; the keyboard's left, right and bottom, 36 above the
    // strip; a panel anchored nowhere is centered.
    #[test]
    fn an_axis_sits_where_the_layer_shell_lays_it() {
        let strip = (
            axis(true, true, 0, 0, 1920, 1920.0),
            axis(false, true, 0, 0, 1080, 36.0),
        );
        assert_eq!(strip, (0.0, 1044.0));
        let keyboard = (
            axis(true, true, 0, 0, 1920, 1920.0),
            axis(false, true, 0, 36, 1080, 238.0),
        );
        assert_eq!(keyboard, (0.0, 806.0));
        let panel = (
            axis(false, false, 10, 20, 1920, 300.0),
            axis(true, false, 40, 0, 1080, 200.0),
        );
        assert_eq!(panel, (800.0, 40.0), "centered, 10 toward the left of that");
        // A top strip lies off the top edge, not the bottom.
        assert_eq!(axis(true, false, 0, 0, 1080, 36.0), 0.0);
    }
}
