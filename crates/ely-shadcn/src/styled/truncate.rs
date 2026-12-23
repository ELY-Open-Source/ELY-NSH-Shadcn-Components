//! 0068 Truncate: text clipped to a few lines under a dotted fold, with a key that opens and closes it (reference image 1 dot grid, image 3 MORE keys).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, dot, motion, radius, space, text},
};

/// The props of [`Truncate`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TruncateProps {
    /// The text.
    pub text: Prop<SharedString>,
    /// How many lines show while closed.
    #[prop(default = 2)]
    pub lines: Prop<u32>,
    /// The key that opens it.
    #[prop(default)]
    pub more: Prop<SharedString>,
    /// The key that closes it.
    #[prop(default)]
    pub less: Prop<SharedString>,
}

/// What a [`Truncate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TruncateEvent {
    /// It opened (true) or closed.
    Toggle(bool),
}

/// The dots of the fold row.
const DOTS: usize = 24;

/// Text that narrows to the width given; a press, Enter or Space on the key opens or closes it; the chevron turns and the fold dots fade over `BASE`.
#[component]
pub fn Truncate(props: TruncateProps, cx: Scope<TruncateEvent>) -> impl IntoElement {
    let open = signal(false);
    let turn = animated_value(0.0);
    effect(move || animate(&turn, if open.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    view()
        .gap(space::S2)
        .items_start()
        .flex_shrink(1.0)
        .min_h(auto())
        .child(typeset(text(props.text), text::BODY).number_of_lines(move || if open.get() { 0 } else { props.lines.get() }).text_color(color::foreground))
        .child(
            view()
                .w_full()
                .flex_row()
                .justify_between()
                .bind_opacity(&turn.interpolate(&[0.0, 1.0], &[1.0, 0.0]))
                .children((0..DOTS).map(|_| view().size(dot::DIAMETER).rounded(radius::PILL).bg(color::muted_foreground)).collect::<Vec<_>>()),
        )
        .child(
            state_transition(nsh_base::button())
                .accessibility_label(move || Some(if open.get() { props.less.get() } else { props.more.get() }))
                .on_press(move || {
                    let next = !open.get_untracked();
                    open.set(next);
                    cx.emit(TruncateEvent::Toggle(next));
                })
                .hit_slop(touch_slop(nsh_core::Size::new(space::S9, space::S5)))
                .flex_row()
                .items_center()
                .gap(space::S1)
                .h(space::S5)
                .px(space::S2)
                .rounded(radius::KEY)
                .text_color(color::foreground)
                .hover(|s| s.bg(color::muted))
                .active(|s| s.bg(color::primary).text_color(color::primary_foreground))
                .focus_visible(|s| s.text_color(color::ring))
                .child(typeset(text(move || if open.get() { props.less.get() } else { props.more.get() }), text::LABEL))
                .child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small).bind_transform(TransformKind::Rotate, &turn.interpolate(&[0.0, 1.0], &[0.0, std::f32::consts::PI]))),
        )
}
