//! 0059 Text: body copy in the monospace face of reference image 1.

use nsh_core::prelude::*;

use crate::tokens::{self, TypeStyle, color};

/// The look of a [`Text`]; `body` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TextVariant {
    /// Foreground ink on the page (image 1 BODY).
    #[default]
    Body,
    /// Muted ink, for secondary lines (image 1 captions).
    Muted,
    /// Card ink, on panels and dialogs (image 2 panel copy).
    Card,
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

/// Sets the face, weight, size and line height of `style`, upper case when it is.
pub(crate) fn typeset<E: Styled>(element: E, style: TypeStyle) -> E {
    let element = element.font_family(style.font).font_weight(FontWeight(style.weight)).text_size(style.size).line_height(style.line_height);
    if style.upper { element.uppercase() } else { element }
}

/// The width of `words` on one line in `style`, by the platform's text engine.
pub(crate) fn measure(words: &str, style: TypeStyle) -> f32 {
    let font = format!("{} {}px {}", style.weight, style.size.0, style.font);
    measure_text(&font, &if style.upper { words.to_uppercase() } else { words.to_owned() }).0
}

/// A run of body text, wrapped to its width.
#[component]
pub fn Text(props: TextProps) -> impl IntoElement {
    let body = tokens::text::BODY;
    nsh_core::prelude::text(props.text)
        .flex_shrink(1.0)
        .min_h(auto())
        .font_family(body.font)
        .font_weight(FontWeight(body.weight))
        .text_size(body.size)
        .line_height(body.line_height)
        .text_color(move || match props.variant.get() {
            TextVariant::Body => color::foreground(),
            TextVariant::Muted => color::muted_foreground(),
            TextVariant::Card => color::card_foreground(),
        })
}
