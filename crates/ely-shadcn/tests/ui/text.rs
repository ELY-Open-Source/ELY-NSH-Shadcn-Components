//! 0059 Text: shows its words in each variant; the opening line of a page is larger than its body.

use ely_nsh_shadcn::{TextVariant, text, tokens};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(text().text("lead").variant(TextVariant::Lead))
        .child(text().text("body"))
        .child(text().text("muted").variant(TextVariant::Muted))
}

#[test]
fn every_variant_shows_its_words() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("lead") && app.shows("body") && app.shows("muted"), "{:?}", app.screen().texts());
}

#[test]
fn the_opening_line_is_larger_than_the_body() {
    let (app, _) = start::<Probe>();
    let size = |words: &str| app.screen().span_style(&format!("text:{words}")).unwrap().font_size;
    assert_eq!((size("lead"), size("body")), (tokens::text::H2.size, tokens::text::BODY.size));
}
