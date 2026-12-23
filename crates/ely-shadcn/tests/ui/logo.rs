//! 0091 Logo: the mark look hides the wordmark; screen readers hear the label.

use ely_nsh_shadcn::{LogoVariant, logo};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(logo().mark("ELY-01").tagline("instrument").label("ely console")).child(logo().mark("HIDDEN").label("mark only").variant(LogoVariant::Mark))
}

#[test]
fn mark_look_hides_the_words() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("ELY-01") && app.shows("instrument") && !app.shows("HIDDEN"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:ely console").unwrap());
}
