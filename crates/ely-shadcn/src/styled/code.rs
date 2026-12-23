//! 0063 Code: a command, a name or an id in the mono face, inside a sentence or on its own.

use nsh_core::prelude::*;

use crate::{
    styled::text::typeset,
    tokens::{color, radius, space, text},
};

/// The look of a [`Code`]; `muted` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CodeVariant {
    /// On a quiet fill, for a command in a sentence.
    #[default]
    Muted,
    /// The mono face alone, for ids and hashes in lists and tables.
    Plain,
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
    let filled = move || props.variant.get() == CodeVariant::Muted;
    typeset(text(props.text).number_of_lines(1), text::CODE)
        .flex_shrink(1.0)
        .min_h(auto())
        .px(move || if filled() { space::S1 } else { space::S0 })
        .rounded(radius::SM)
        .bg(move || if filled() { color::muted() } else { AdaptiveColor::TRANSPARENT })
        .text_color(color::foreground)
}
