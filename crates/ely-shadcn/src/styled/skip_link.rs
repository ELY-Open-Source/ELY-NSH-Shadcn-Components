//! 0120 SkipLink: the first stop of the keyboard, hidden until Tab reaches it, that takes the user past the navigation.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        look::ringed,
        text::typeset,
    },
    tokens::{color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`SkipLink`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SkipLinkVariant {
    /// A raised button at the top left corner.
    #[default]
    Default,
    /// A bar in the primary color across the top.
    Bar,
}

/// The props of [`SkipLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkipLinkProps {
    /// The label; screen readers hear a link.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SkipLinkVariant>,
}

/// What a [`SkipLink`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SkipLinkEvent {
    /// It was pressed; the app moves the focus to the main content.
    Press,
}

/// Placed at the top of a relative parent; it slides in over `BASE` while it has the focus.
#[component]
pub fn SkipLink(props: SkipLinkProps, cx: Scope<SkipLinkEvent>) -> impl IntoElement {
    let bar = move || props.variant.get() == SkipLinkVariant::Bar;
    let focused = signal(false);
    let shown = animated_value(0.0);
    effect(move || animate(&shown, if focused.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let node = element_ref();
    node.on_focus_in(move || focused.set(true));
    node.on_focus_out(move || focused.set(false));
    let inset = move || if bar() { space::S0 } else { space::S2 };
    let link = nsh_base::link()
        .element_ref(&node)
        .accessibility_label(move || Some(props.label.get()))
        .on_press(move || cx.emit(SkipLinkEvent::Press))
        .hit_slop(touch_slop(nsh_core::Size::new(size::TOUCH_MIN, size::CONTROL)))
        .absolute()
        .top(inset)
        .left(inset)
        .style_when(bar, |s| s.right(space::S0))
        .z_index(1)
        .flex_row()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .h(size::CONTROL)
        .px(space::S4)
        .bg(move || if bar() { color::primary() } else { color::popover() })
        .text_color(move || if bar() { color::primary_foreground() } else { color::popover_foreground() })
        .style_when(move || !bar(), |s| ringed(s.rounded(radius::MD).border(stroke::BORDER).shadow(shadow::LG)))
        .bind_opacity(&shown)
        .bind_transform(TransformKind::TranslateY, &shown.interpolate(&[0.0, 1.0], &[-size::CONTROL.0, 0.0]))
        .child(typeset(text(props.label).number_of_lines(1), text::LABEL))
        .child(icon().glyph(IconGlyph::Enter).size(Size::Small));
    state_transition(link)
}
