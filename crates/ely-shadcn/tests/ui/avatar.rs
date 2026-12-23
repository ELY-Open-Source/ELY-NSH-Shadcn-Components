//! 0088 Avatar: the initials come from the first two words of the name.

use ely_nsh_shadcn::avatar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(avatar().name("mira van tanaka"))
}

#[test]
fn shows_the_initials() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("MV"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:mira van tanaka").unwrap());
}
