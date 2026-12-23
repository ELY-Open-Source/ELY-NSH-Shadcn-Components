//! 0092 AspectRatio: a box held at a width-to-height ratio, ruled with crop marks and a corner tag naming the frame (reference image 1 frame corners, image 7 chart panels).

use nsh_core::prelude::*;

use crate::{
    styled::text::typeset,
    tokens::{color, space, stroke, text},
};

/// The look of an [`AspectRatio`]; `frame` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AspectRatioVariant {
    /// Hairline frame, crop marks off its corners, the tag in its top left.
    #[default]
    Frame,
    /// The box alone.
    Plain,
}

/// The props of [`AspectRatio`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AspectRatioProps {
    /// Width over height.
    #[prop(default = 1.777_777_8)]
    pub ratio: Prop<f32>,
    /// The tag in the corner; empty shows none.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AspectRatioVariant>,
    /// What fills the box.
    pub children: Prop<Children>,
}

/// `e` placed `dx` and `dy` in from a corner of its parent.
fn corner<E: Styled>(e: E, top: bool, left: bool, dx: Points, dy: Points) -> E {
    let e = if top { e.top(dy) } else { e.bottom(dy) };
    if left { e.left(dx) } else { e.right(dx) }
}

/// A box at `ratio` across the width, a frame's crop marks in the padding around it; its children are clipped to it.
#[component]
pub fn AspectRatio(props: AspectRatioProps) -> impl IntoElement {
    let framed = move || props.variant.get() == AspectRatioVariant::Frame;
    let out = -(space::S2 + space::S1);
    let crop = move |top: bool, left: bool| {
        view()
            .absolute()
            .inset(space::S0)
            .child(corner(view().absolute().w(space::S2).h(stroke::HAIRLINE).bg(color::foreground), top, left, out, space::S0))
            .child(corner(view().absolute().h(space::S2).w(stroke::HAIRLINE).bg(color::foreground), top, left, space::S0, out))
    };
    view()
        .relative()
        .w_full()
        .p(move || if framed() { -out } else { space::S0 })
        .child(
            view()
                .w_full()
                .aspect_ratio(props.ratio)
                .border(move || if framed() { stroke::HAIRLINE } else { space::S0 })
                .border_color(color::foreground)
                .child(view().size_full().overflow_hidden().child(props.children)),
        )
        .child(dynamic(move || {
            framed().then(|| {
                view()
                    .absolute()
                    .inset(-out)
                    .child(crop(true, true))
                    .child(crop(true, false))
                    .child(crop(false, true))
                    .child(crop(false, false))
                    .child(dynamic(move || (!props.label.with(|l| l.is_empty())).then(|| typeset(text(props.label), text::MICRO).absolute().top(space::S0).left(space::S0).px(space::S1).bg(color::foreground).text_color(color::background))))
            })
        }))
}
