//! 0069 Highlight: text with every match of a query marked by a vermilion block or a heavy underline (reference image 6 search hits, image 3 vermilion fills).

use nsh_core::prelude::*;

use crate::{
    styled::text::typeset,
    tokens::{color, text},
};

/// The look of a [`Highlight`]; `fill` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HighlightVariant {
    /// Vermilion block behind each match, bone type on it.
    #[default]
    Fill,
    /// Ink type, a vermilion underline under each match.
    Underline,
}

/// The props of [`Highlight`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HighlightProps {
    /// The text.
    pub text: Prop<SharedString>,
    /// What to mark, matched without regard to case; empty marks nothing.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HighlightVariant>,
}

/// `text` cut into runs, each with whether it matches `query`.
fn runs(text: &str, query: &str) -> Vec<(String, bool)> {
    let (lower, needle) = (text.to_lowercase(), query.to_lowercase());
    if needle.is_empty() || lower.len() != text.len() {
        return vec![(text.to_string(), false)];
    }
    let (mut out, mut at) = (Vec::new(), 0);
    for (start, _) in lower.match_indices(&needle) {
        if start > at {
            out.push((text[at..start].to_string(), false));
        }
        out.push((text[start..start + needle.len()].to_string(), true));
        at = start + needle.len();
    }
    if at < text.len() {
        out.push((text[at..].to_string(), false));
    }
    out
}

/// Body text with the matches marked as spans, so it wraps as one paragraph.
#[component]
pub fn Highlight(props: HighlightProps) -> impl IntoElement {
    let underline = move || props.variant.get() == HighlightVariant::Underline;
    dynamic(move || {
        let parts = runs(&props.text.get(), &props.query.get());
        typeset(text(""), text::BODY).flex_shrink(1.0).min_h(auto()).text_color(color::foreground).children(
            parts
                .into_iter()
                .map(|(run, hit)| {
                    let span = text(run);
                    if !hit {
                        span
                    } else if underline() {
                        span.underline().text_decoration_color(color::primary).text_decoration_thickness(crate::tokens::stroke::BORDER)
                    } else {
                        span.bg(color::primary).text_color(color::primary_foreground)
                    }
                })
                .collect::<Vec<_>>(),
        )
    })
}
