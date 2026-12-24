//! 0284 WindowControls: minimize, maximize or restore, and close for a window that draws its own title bar, in the order and shape of its platform.

use nsh_core::{
    TransformKind,
    desktop::{WindowControl, WindowMode},
    element::desktop::current_window,
    prelude::*,
};

use crate::{
    IconGlyph, Size,
    adaptive::touch_height,
    icon,
    motion::{animate, state_transition},
    styled::{data_table::ringed_inside, look::{named, ringed, says}},
    tokens::{color, motion, radius, size, space},
};

/// The look of a [`WindowControls`]; `windows` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WindowControlsVariant {
    /// Windows' buttons: minimize, maximize, close, as tall as the bar they end; close fills red under a pointer.
    #[default]
    Windows,
    /// The Mac's round lights: close, minimize, maximize, their glyphs coming up with the pointer.
    Mac,
}

/// The props of [`WindowControls`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WindowControlsProps {
    /// What screen readers call the buttons: minimize, maximize, restore, close.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<WindowControlsVariant>,
    /// The least height of a button, 40, 32 or 48 pt; the lights are 12, 10 or 14 pt wide.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`WindowControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WindowControlsEvent {
    /// Minimize was pressed.
    Minimize,
    /// Maximize (`true`) or restore (`false`) was pressed.
    #[args(on)]
    Maximize(bool),
    /// Close was pressed.
    Close,
}

/// How much smaller a glyph is in a light.
const GLYPH: f32 = 0.5;

/// The height of a button and the side of a light at `size`.
fn metrics(size: Size) -> (Points, Points) {
    match size {
        Size::Small => (size::CONTROL_SMALL, space::S2_5),
        Size::Default => (size::CONTROL_LARGE, space::S3),
        Size::Large => (size::HEADER, space::S3 + space::S0_5),
    }
}

/// The color of the light of `control`, one in light and dark, as the Mac's are.
fn light(control: WindowControl) -> AdaptiveColor {
    let tone = match control {
        WindowControl::Close => color::destructive(),
        WindowControl::Minimize => color::warning(),
        _ => color::success(),
    };
    AdaptiveColor { light: tone.dark, dark: tone.dark }
}

/// The color of a glyph on a light.
fn glyph_tone() -> AdaptiveColor {
    AdaptiveColor { light: color::foreground().light, dark: color::background().dark }
}

/// On the desktops the system takes the buttons for its own, with the snap layouts over maximize on Windows; the maximize glyph turns into restore with the window.
#[component]
pub fn WindowControls(props: WindowControlsProps, cx: Scope<WindowControlsEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let window = current_window();
    let (maxed, focused) = (signal(false), signal(true));
    effect(move || {
        if let Some(state) = window.state() {
            maxed.set(state.mode != WindowMode::Normal);
            focused.set(state.focused);
        }
    });
    // Without a pointer to bring them up, the glyphs of the lights always show.
    let reach = animated_value(if is_desktop() { 0.0 } else { 1.0 });
    let glyph = move |control: WindowControl| match control {
        WindowControl::Minimize => IconGlyph::Minus,
        WindowControl::Close => IconGlyph::Close,
        _ if maxed.get() => IconGlyph::Restore,
        _ => IconGlyph::Maximize,
    };
    let name = move |control: WindowControl| match control {
        WindowControl::Minimize => word(0),
        WindowControl::Close => word(3),
        // One word alone names the button in both states.
        _ => {
            let (now, other) = if maxed.get() { (word(2), word(1)) } else { (word(1), word(2)) };
            if says(&now) { now } else { other }
        }
    };
    let press = move |control: WindowControl| match control {
        WindowControl::Minimize => cx.emit(WindowControlsEvent::Minimize),
        WindowControl::Close => cx.emit(WindowControlsEvent::Close),
        _ => {
            maxed.update(|m| *m = !*m);
            cx.emit(WindowControlsEvent::Maximize(maxed.get_untracked()));
        }
    };
    let button = move |control: WindowControl| {
        let button = nsh_base::button().accessibility_label(move || Some(name(control))).on_press(move || press(control)).items_center().justify_center();
        state_transition(button)
    };
    let native = move |control: WindowControl| view().window_control(control).size_full().items_center().justify_center();
    let caption = move |control: WindowControl| {
        let close = control == WindowControl::Close;
        button(control)
            .min_h(move || touch_height(metrics(props.size.get()).0))
            .w(size::HEADER)
            .text_color(move || if focused.get() { color::foreground() } else { color::muted_foreground() })
            .hover(move |s| if close { s.bg(color::destructive_fill).text_color(color::destructive_foreground) } else { s.bg(color::accent) })
            .focus_visible(ringed_inside)
            .child(native(control).flex_1().child(dynamic(move || icon().glyph(glyph(control)).size(Size::Small))))
    };
    let lamp = move |control: WindowControl| {
        let side = move || metrics(props.size.get()).1;
        let mark = view().bind_opacity(&reach).bind_transform(TransformKind::Scale, &reach.interpolate(&[0.0, 1.0], &[0.0, GLYPH])).child(dynamic(move || icon().glyph(glyph(control)).size(Size::Small)));
        let light = view().size(side).items_center().justify_center().rounded(radius::FULL).bg(move || if focused.get() { light(control) } else { color::input() }).text_color(glyph_tone).child(mark);
        // The lights stand 8 pt apart, each inside a target of its own.
        button(control).size(move || touch_height(side() + space::S2)).rounded(radius::FULL).focus_visible(ringed).child(native(control).child(light))
    };
    let mac = move || props.variant.get() == WindowControlsVariant::Mac;
    let order = move || if mac() { [WindowControl::Close, WindowControl::Minimize, WindowControl::Maximize] } else { [WindowControl::Minimize, WindowControl::Maximize, WindowControl::Close] };
    let show = move |to: f32| {
        if is_desktop() {
            animate(&reach, to, motion::FAST, motion::OUT);
        }
    };
    view()
        .role(AccessibilityRole::Toolbar)
        .self_stretch()
        .flex_row()
        .px(move || if mac() { space::S2 } else { space::S0 })
        .on_mouse_enter(move |_: &MouseEvent| show(1.0))
        .on_mouse_leave(move |_: &MouseEvent| show(0.0))
        .child(dynamic(move || {
            let (mac, order) = (mac(), order());
            view()
                .flex_row()
                .items_stretch()
                .style_when(mac, |s| s.items_center())
                .children(order.map(|control| named(move || name(control), move || if mac { lamp(control).into_element() } else { caption(control).into_element() })))
        }))
}
