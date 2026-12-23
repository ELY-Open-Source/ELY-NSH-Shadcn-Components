//! 0067 Blockquote: a quotation beside a vermilion rail that grows down, or under a two-block mark, with its source after a dash rule (reference image 1 pull quotes, image 3 rails).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`Blockquote`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BlockquoteVariant {
    /// A vermilion rail down the left (image 3 rails).
    #[default]
    Rail,
    /// Two ink blocks above the quote, an orthographic quote mark.
    Mark,
}

/// The props of [`Blockquote`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BlockquoteProps {
    /// The quotation.
    pub text: Prop<SharedString>,
    /// Its source; empty shows none.
    #[prop(default)]
    pub cite: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BlockquoteVariant>,
}

/// A quotation; the rail or mark grows in over `EMPHASIS` when it mounts.
#[component]
pub fn Blockquote(props: BlockquoteProps) -> impl IntoElement {
    let grow = animated_value(0.0);
    animate(&grow, 1.0, motion::EMPHASIS, motion::OUT);
    let rail = move || props.variant.get() == BlockquoteVariant::Rail;
    let quote = view()
        .flex_shrink(1.0)
        .gap(space::S3)
        .child(typeset(text(props.text), text::INPUT).text_color(color::foreground))
        .child(dynamic(move || {
            (!props.cite.with(|c| c.is_empty())).then(|| {
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(view().w(space::S4).h(stroke::HAIRLINE).bg(color::muted_foreground))
                    .child(typeset(text(props.cite), text::LABEL).flex_shrink(1.0).text_color(color::muted_foreground))
            })
        }));
    view().flex_row().gap(space::S4).child(dynamic(move || {
        if rail() {
            view().w(stroke::BORDER * 2.0).bg(color::accent).origin_top().bind_transform(TransformKind::ScaleY, &grow).into_element()
        } else {
            view()
                .flex_row()
                .gap(space::S1)
                .origin_top_left()
                .bind_transform(TransformKind::Scale, &grow)
                .child(view().size(space::S2).bg(color::foreground))
                .child(view().size(space::S2).bg(color::accent))
                .into_element()
        }
    }))
    .child(quote)
}
