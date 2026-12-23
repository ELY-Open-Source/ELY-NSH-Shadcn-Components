//! 0059 Text: a paragraph of a page: body text, a larger opening line or a quiet aside.

use nsh_core::prelude::*;

use crate::tokens::{self, TypeStyle, color};

/// The look of a [`Text`]; `body` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TextVariant {
    /// Body text.
    #[default]
    Body,
    /// The opening line of a page: larger and muted.
    Lead,
    /// Secondary text.
    Muted,
}

/// The props of [`Text`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextProps {
    /// The words.
    pub text: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TextVariant>,
}

/// Sets the face, weight, size, line height and letter spacing of `style`.
pub(crate) fn typeset<E: Styled>(element: E, style: TypeStyle) -> E {
    element
        .font_family(style.font)
        .font_weight(FontWeight(style.weight))
        .text_size(style.size)
        .line_height(style.line_height)
        .letter_spacing(style.size * style.tracking)
}

/// [`typeset`] in a style whose size changes; its face and weight stay those of the first one.
pub(crate) fn resized<E: Styled>(element: E, style: impl Fn() -> TypeStyle + Copy + 'static) -> E {
    let first = untracked(style);
    element
        .font_family(first.font)
        .font_weight(FontWeight(first.weight))
        .text_size(move || style().size)
        .line_height(move || style().line_height)
        .letter_spacing(move || style().size * style().tracking)
}

/// The width of `words` on one line in `style`, by the platform's text engine.
pub(crate) fn measure(words: &str, style: TypeStyle) -> f32 {
    let font = format!("{} {}px {}", style.weight, style.size.0, style.font);
    measure_text(&font, words).0 + words.chars().count() as f32 * style.size.0 * style.tracking
}

/// The type of `variant`.
fn face(variant: TextVariant) -> TypeStyle {
    match variant {
        TextVariant::Lead => TypeStyle { weight: tokens::text::BODY.weight, ..tokens::text::H2 },
        TextVariant::Body | TextVariant::Muted => tokens::text::BODY,
    }
}

/// A run of text, wrapped to its width.
#[component]
pub fn Text(props: TextProps) -> impl IntoElement {
    let variant = props.variant;
    resized(nsh_core::prelude::text(props.text), move || face(variant.get()))
        .flex_shrink(1.0)
        .min_h(auto())
        .text_color(move || if variant.get() == TextVariant::Body { color::foreground() } else { color::muted_foreground() })
}
