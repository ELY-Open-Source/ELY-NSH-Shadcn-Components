//! 0063 Code: a command or identifier set in mono on a muted chip or an ink chip (reference image 6 inline commands).

use nsh_core::prelude::*;

use crate::{
    styled::text::typeset,
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`Code`]; `muted` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CodeVariant {
    /// Muted chip with a hairline border.
    #[default]
    Muted,
    /// Ink chip with bone type (image 6 terminal cells).
    Ink,
}

/// The props of [`Code`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeProps {
    /// The code.
    pub text: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CodeVariant>,
}

/// Inline code that keeps its spaces and never wraps; in a row it narrows to the space left, its end cut.
#[component]
pub fn Code(props: CodeProps) -> impl IntoElement {
    let ink = move || props.variant.get() == CodeVariant::Ink;
    typeset(text(props.text).number_of_lines(1), text::BODY)
        .flex_shrink(1.0)
        .min_h(auto())
        .px(space::S1)
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(move || if ink() { color::foreground() } else { color::border() })
        .bg(move || if ink() { color::foreground() } else { color::muted() })
        .text_color(move || if ink() { color::background() } else { color::foreground() })
}
