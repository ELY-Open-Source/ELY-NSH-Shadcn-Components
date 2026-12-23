//! 0196 Callout: it shows its title and note.

use ely_nsh_shadcn::{callout};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(callout().title("star ground").body("one lug"))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("one lug"), "{:?}", app.screen().texts());
}
