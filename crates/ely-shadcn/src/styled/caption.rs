//! 0062 Caption: a figure number and a muted line under a hairline, or a callout leader before a note (reference image 5 FIG. labels, image 1 callouts).

use nsh_core::prelude::*;

use crate::{
    styled::text::typeset,
    tokens::{color, space, stroke, text},
};

/// The look of a [`Caption`]; `figure` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CaptionVariant {
    /// A hairline across, then the number in ink and the line in muted ink (image 5 FIG.).
    #[default]
    Figure,
    /// An L-shaped leader, then the number and the line (image 1 callouts).
    Note,
}

/// The props of [`Caption`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CaptionProps {
    /// The line.
    pub text: Prop<SharedString>,
    /// The figure number before it; empty shows none.
    #[prop(default)]
    pub index: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CaptionVariant>,
}

/// A caption under a figure or chart.
#[component]
pub fn Caption(props: CaptionProps) -> impl IntoElement {
    let note = move || props.variant.get() == CaptionVariant::Note;
    let line = view()
        .flex_row()
        .flex_wrap()
        .flex_shrink(1.0)
        .items_start()
        .gap(space::S2)
        .child(dynamic(move || (!props.index.with(|i| i.is_empty())).then(|| typeset(text(props.index), text::LABEL).text_color(color::foreground))))
        .child(typeset(text(props.text), text::BODY).flex_1().min_w(auto()).max_w(relative(1.0)).text_color(color::muted_foreground));
    view()
        .gap(space::S2)
        .flex_row()
        .items_start()
        .flex_wrap()
        .flex_shrink(1.0)
        .min_h(auto())
        .child(dynamic(move || {
            if note() {
                view().w(space::S4).h(space::S2).border_l(stroke::HAIRLINE).border_b(stroke::HAIRLINE).border_color(color::foreground).into_element()
            } else {
                view().w_full().h(stroke::HAIRLINE).bg(color::border).into_element()
            }
        }))
        .child(line)
}
