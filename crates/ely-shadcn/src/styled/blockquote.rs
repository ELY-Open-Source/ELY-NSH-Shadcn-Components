//! 0067 Blockquote: somebody else's words beside a line, or set large on their own, with who said them.

use nsh_core::prelude::*;

use crate::{
    styled::{look::says, text::resized},
    tokens::{TypeStyle, color, space, stroke, text},
};

/// The look of a [`Blockquote`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BlockquoteVariant {
    /// Body text set in from a line down its left side.
    #[default]
    Default,
    /// Larger type without the line, for words that stand on their own.
    Large,
}

/// The props of [`Blockquote`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BlockquoteProps {
    /// The quotation.
    pub text: Prop<SharedString>,
    /// Who said it, under the quotation; empty shows none.
    #[prop(default)]
    pub cite: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BlockquoteVariant>,
}

/// A quotation, wrapped to its width.
#[component]
pub fn Blockquote(props: BlockquoteProps) -> impl IntoElement {
    let large = move || props.variant.get() == BlockquoteVariant::Large;
    let words = move || if large() { TypeStyle { weight: text::BODY.weight, ..text::H2 } } else { text::BODY };
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .border_color(color::border)
        .style_when(move || !large(), |s| s.border_l(stroke::LINE).pl(space::S6))
        .child(resized(text(props.text), words).text_color(color::foreground))
        .child(dynamic(move || props.cite.with(|c| says(c)).then(|| resized(text(props.cite), || text::BODY).text_color(color::muted_foreground))))
}
