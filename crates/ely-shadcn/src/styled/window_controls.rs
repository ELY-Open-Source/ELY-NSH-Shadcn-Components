//! 0284 WindowControls: minimize, maximize or restore, and close for a window that draws its own title bar (reference image 4 transport keys, image 7 hazard red).

use nsh_core::{
    TransformKind,
    desktop::{WindowControl, WindowMode},
    element::desktop::current_window,
    prelude::*,
};

use crate::{
    IconGlyph, Size, icon,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    tokens::{color, motion, radius, size, space, stroke},
};

/// The look of a [`WindowControls`]; `caption` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WindowControlsVariant {
    /// Flat keys as tall as the bar at its right edge; close fills red under the pointer.
    #[default]
    Caption,
    /// Three square lamps whose glyphs come up when the pointer reaches the group.
    Lamps,
}

/// The props of [`WindowControls`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WindowControlsProps {
    /// What screen readers call the keys: minimize, maximize, restore, close.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<WindowControlsVariant>,
    /// The key height: 32, 24 or 40 pt.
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

/// Window keys: on the desktops the system hit-tests them as its own buttons (snap layouts over maximize on Windows); the maximize glyph turns into restore with the window's mode.
#[component]
pub fn WindowControls(props: WindowControlsProps, cx: Scope<WindowControlsEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let lamps = move || props.variant.get() == WindowControlsVariant::Lamps;
    let window = current_window();
    let maxed = signal(false);
    effect(move || {
        if let Some(state) = window.state() {
            maxed.set(state.mode != WindowMode::Normal);
        }
    });
    let reach = animated_value(0.0);
    let height = move || match props.size.get() {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    };
    let key = move |control: WindowControl, glyph: Box<dyn Fn() -> IconGlyph>, name: Box<dyn Fn() -> SharedString>, press: Box<dyn Fn()>| {
        let close = control == WindowControl::Close;
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(name()))
            .on_press(move || press())
            .items_center()
            .justify_center()
            .text_color(color::foreground)
            .focus_visible(|s| s.border(stroke::BORDER).border_color(color::ring))
            .hit_slop(move || touch_slop(nsh_core::Size::new(space::S4, space::S4)))
            .h(move || if lamps() { space::S4 } else { touch_height(height()) })
            .w(move || if lamps() { space::S4 } else { height() * 1.5 })
            .hover(move |h| if close { h.bg(color::primary()).text_color(color::primary_foreground()) } else { h.bg(color::muted()) })
            .style_when(lamps, move |s| {
                s.rounded(radius::SM)
                    .border(stroke::BORDER)
                    .border_color(if close { color::primary() } else { color::foreground() })
                    .bg(if close { color::primary() } else { color::card() })
                    .text_color(if close { color::primary_foreground() } else { color::foreground() })
            })
            .child(view().window_control(control).size_full().items_center().justify_center().child(dynamic(move || {
                if lamps() {
                    view().bind_opacity(&reach).bind_transform(TransformKind::Scale, &reach).child(icon().glyph(glyph()).size(Size::Small)).into_element()
                } else {
                    icon().glyph(glyph()).size(Size::Small).into_element()
                }
            })))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Toolbar)
        .flex_row()
        .items_center()
        .gap(move || if lamps() { space::S2 } else { space::S0 })
        .px(move || if lamps() { space::S3 } else { space::S0 })
        .min_h(move || touch_height(height()))
        .on_mouse_enter(move |_: &MouseEvent| animate(&reach, 1.0, motion::FAST, motion::OUT))
        .on_mouse_leave(move |_: &MouseEvent| animate(&reach, 0.0, motion::FAST, motion::OUT))
        .child(key(WindowControl::Minimize, Box::new(|| IconGlyph::Minus), Box::new(move || word(0)), Box::new(move || cx.emit(WindowControlsEvent::Minimize))))
        .child(key(
            WindowControl::Maximize,
            Box::new(move || if maxed.get() { IconGlyph::Restore } else { IconGlyph::Maximize }),
            Box::new(move || word(if maxed.get() { 2 } else { 1 })),
            Box::new(move || {
                let next = !maxed.get_untracked();
                maxed.set(next);
                cx.emit(WindowControlsEvent::Maximize(next));
            }),
        ))
        .child(key(WindowControl::Close, Box::new(|| IconGlyph::Close), Box::new(move || word(3)), Box::new(move || cx.emit(WindowControlsEvent::Close))))
}
