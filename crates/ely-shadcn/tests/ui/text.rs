//! 0059 Text: shows its words in each variant.

use ely_nsh_shadcn::{TextVariant, text};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(text().text("body"))
        .child(text().text("muted").variant(TextVariant::Muted))
        .child(text().text("card").variant(TextVariant::Card))
}

#[test]
fn every_variant_shows_its_words() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("body") && app.shows("muted") && app.shows("card"), "{:?}", app.screen().texts());
}
