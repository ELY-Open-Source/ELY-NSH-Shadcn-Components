//! 0196 Callout: a note that points at what stands over it.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        icon::{IconGlyph, icon},
        look::{self, says},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`Callout`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CalloutVariant {
    /// The words alone.
    #[default]
    Default,
    /// A warning triangle before the title.
    Warning,
}

/// The props of [`Callout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CalloutProps {
    /// The title.
    pub title: Prop<SharedString>,
    /// The note under it; empty shows none.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CalloutVariant>,
}

/// The widest it gets.
const WIDTH: f32 = 5.0 * space::S16.0;

/// The side of the square whose upper corner is the arrow, and how high that corner stands over the box.
const SQUARE: Points = space::S2_5;
const TIP: f32 = SQUARE.0 * std::f32::consts::FRAC_1_SQRT_2;

/// As wide as its words, up to 320 pt; the arrow stands over the start of the title.
#[component]
pub fn Callout(props: CalloutProps) -> impl IntoElement {
    let mark = dynamic(move || {
        (props.variant.get() == CalloutVariant::Warning)
            .then(|| view().h(text::LABEL.line_height).justify_center().text_color(color::warning).child(icon().glyph(IconGlyph::Warning).size(Size::Small)))
    });
    let words = view()
        .flex_shrink(1.0)
        .gap(space::S0_5)
        .child(typeset(text(props.title), text::LABEL))
        .child(dynamic(move || props.body.with(|b| says(b)).then(|| typeset(text(props.body), text::BODY).text_color(color::muted_foreground))));
    let arrow = view()
        .absolute()
        .top(px(TIP) - SQUARE / 2.0)
        .left(space::S5)
        .size(SQUARE)
        .rotate(Radians(std::f32::consts::FRAC_PI_4))
        .border_t(stroke::BORDER)
        .border_l(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card);
    view()
        .role(AccessibilityRole::Group)
        .label(props.title)
        .self_start()
        .max_w(px(WIDTH))
        .flex_shrink(1.0)
        .min_h(auto())
        .pt(px(TIP))
        .child(look::card(view()).flex_row().items_start().gap(space::S2).px(space::S4).py(space::S3).rounded(|| radius::LG).child(mark).child(words))
        .child(arrow)
}
