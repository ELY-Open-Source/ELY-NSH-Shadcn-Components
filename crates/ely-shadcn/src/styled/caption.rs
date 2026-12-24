//! 0062 Caption: the line under a figure after its number, or a note beside an information mark.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::says,
        text::typeset,
    },
    tokens::{TypeStyle, color, space, text},
};

/// The look of a [`Caption`]; `figure` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CaptionVariant {
    /// The line alone, for under a figure, a chart or a table.
    #[default]
    Figure,
    /// An information mark before the line, for a note about what stands above.
    Note,
}

/// The props of [`Caption`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CaptionProps {
    /// The line.
    pub text: Prop<SharedString>,
    /// The figure's number before it, in medium type; empty shows none.
    #[prop(default)]
    pub index: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CaptionVariant>,
}

/// A muted line; it moves under its number where the longest word would not fit beside it.
#[component]
pub fn Caption(props: CaptionProps) -> impl IntoElement {
    let note = move || props.variant.get() == CaptionVariant::Note;
    let line = view()
        .flex_row()
        .flex_wrap()
        .flex_1()
        .min_w(space::S0)
        .items_start()
        .gap_x(space::S2)
        .child(dynamic(move || {
            let number = TypeStyle { weight: text::LABEL.weight, ..text::BODY };
            props.index.with(|i| says(i)).then(|| typeset(text(props.index), number).max_w(relative(1.0)).text_color(color::foreground))
        }))
        .child(typeset(text(props.text), text::BODY).flex_1().min_w(auto()).max_w(relative(1.0)).text_color(color::muted_foreground));
    view()
        .flex_row()
        .items_start()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .child(dynamic(move || {
            note().then(|| view().h(text::BODY.line_height).justify_center().child(icon().glyph(IconGlyph::Info).variant(IconVariant::Muted).size(Size::Small)))
        }))
        .child(line)
}
