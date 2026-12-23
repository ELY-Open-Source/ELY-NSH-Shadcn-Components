//! 0120 SkipLink: the first stop of the keyboard, hidden until Tab reaches it, then dropping in over the page as an ink strip or a framed key; a press takes the user past the navigation (reference image 2 status strips, image 6 key legends).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
    Size,
};

/// The look of a [`SkipLink`]; `strip` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SkipLinkVariant {
    /// An ink strip across the top of the page.
    #[default]
    Strip,
    /// A framed key at the top-left corner.
    Key,
}

/// The props of [`SkipLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkipLinkProps {
    /// The words, upper case; screen readers hear a link.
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

/// Placed at the top of a relative parent; it drops in over `BASE` while it has the keyboard focus.
#[component]
pub fn SkipLink(props: SkipLinkProps, cx: Scope<SkipLinkEvent>) -> impl IntoElement {
    let strip = move || props.variant.get() == SkipLinkVariant::Strip;
    let focused = signal(false);
    let drop = animated_value(0.0);
    effect(move || animate(&drop, if focused.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let node = element_ref();
    node.on_focus_in(move || focused.set(true));
    node.on_focus_out(move || focused.set(false));
    state_transition(nsh_base::link())
        .element_ref(&node)
        .accessibility_label(move || Some(props.label.get()))
        .on_press(move || cx.emit(SkipLinkEvent::Press))
        .hit_slop(touch_slop(nsh_core::Size::new(space::S9, text::LABEL.line_height + space::S2 * 2.0)))
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .style_when(strip, |s| s.right(space::S0))
        .z_index(1)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .px(space::S4)
        .py(space::S2)
        .rounded(move || if strip() { radius::NONE } else { radius::KEY })
        .border(move || if strip() { space::S0 } else { stroke::BORDER })
        .border_color(color::ring)
        .bg(move || if strip() { color::inverse() } else { color::card() })
        .text_color(move || if strip() { color::inverse_foreground() } else { color::foreground() })
        .bind_opacity(&drop)
        .bind_transform(TransformKind::TranslateY, &drop.interpolate(&[0.0, 1.0], &[-space::S7.0, 0.0]))
        .child(icon().glyph(IconGlyph::Enter).size(Size::Small))
        .child(typeset(text(props.label).number_of_lines(1), text::LABEL))
        .child(dynamic(move || strip().then(|| view().size(space::S2).bg(color::inverse_accent))))
}
