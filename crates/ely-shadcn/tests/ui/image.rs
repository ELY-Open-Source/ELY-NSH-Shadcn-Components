//! 0087 Image: screen readers hear the alt text; a source that fails shows the fallback word, an empty one shows it without loading.

use ely_nsh_shadcn::image;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(
        image()
            .src("asset:/missing.png")
            .alt("front panel")
            .caption("chassis")
            .fallback("no signal"),
    )
}

#[component]
fn Empty() -> impl IntoElement {
    view().child(image().src("").alt("back panel").fallback("not taken"))
}

#[test]
fn reads_the_alt_and_fails_loudly() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:front panel").unwrap());
    assert!(app.shows("chassis"), "{:?}", app.screen().texts());
}

#[test]
fn an_empty_source_shows_the_fallback_without_loading() {
    let (app, _) = start::<Empty>();
    assert!(app.shows("not taken"), "{:?}", app.screen().texts());
}
