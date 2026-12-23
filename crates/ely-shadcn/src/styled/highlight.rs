//! 0069 Highlight: a text with every match of a query on a tint, in heavier type.

use nsh_core::prelude::*;

use crate::{
    styled::text::typeset,
    tokens::{color, opacity, radius, space, stroke, text},
};

/// The look of a [`Highlight`]; `fill` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HighlightVariant {
    /// Each match on a tint of the text color, which shows in every theme.
    #[default]
    Fill,
    /// Each match underlined in the primary color.
    Underline,
}

/// The props of [`Highlight`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HighlightProps {
    /// The text.
    pub text: Prop<SharedString>,
    /// What to mark, in upper or lower case; empty marks nothing.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HighlightVariant>,
}

/// `c` as it is compared: in lower case, a sigma in the form it has inside a word.
fn folded(c: char) -> impl Iterator<Item = char> {
    c.to_lowercase().map(|c| if c == 'ς' { 'σ' } else { c })
}

/// How many bytes of `text` match `needle`, already folded, from its start on.
fn matching(text: &str, needle: &[char]) -> Option<usize> {
    let mut wanted = needle.iter().copied().peekable();
    for (at, c) in text.char_indices() {
        if wanted.peek().is_none() {
            return Some(at);
        }
        if !folded(c).all(|c| wanted.next() == Some(c)) {
            return None;
        }
    }
    wanted.peek().is_none().then_some(text.len())
}

/// `text` cut into runs, each with whether it matches `query`.
fn runs(text: &str, query: &str) -> Vec<(String, bool)> {
    let needle: Vec<char> = query.chars().flat_map(folded).collect();
    if needle.is_empty() {
        return vec![(text.to_string(), false)];
    }
    let (mut out, mut from, mut at) = (Vec::new(), 0, 0);
    while let Some(c) = text[at..].chars().next() {
        let Some(length) = matching(&text[at..], &needle) else {
            at += c.len_utf8();
            continue;
        };
        if at > from {
            out.push((text[from..at].to_string(), false));
        }
        out.push((text[at..at + length].to_string(), true));
        at += length;
        from = at;
    }
    if from < text.len() {
        out.push((text[from..].to_string(), false));
    }
    out
}

/// Body text with the matches marked as spans, so that it wraps as one paragraph.
#[component]
pub fn Highlight(props: HighlightProps) -> impl IntoElement {
    let underline = move || props.variant.get() == HighlightVariant::Underline;
    let mark = move |run: String| {
        let mark = text(run).font_weight(FontWeight(text::LABEL.weight));
        if underline() {
            mark.underline().underline_offset(space::S1).text_decoration_thickness(stroke::LINE).text_decoration_color(color::primary)
        } else {
            mark.rounded(radius::SM).bg(|| color::foreground().opacity(opacity::TINT))
        }
    };
    dynamic(move || {
        let runs = runs(&props.text.get(), &props.query.get());
        let spans = runs.into_iter().map(|(run, hit)| if hit { mark(run) } else { text(run) }).collect::<Vec<_>>();
        typeset(text(""), text::BODY).flex_shrink(1.0).min_h(auto()).text_color(color::foreground).children(spans)
    })
}
