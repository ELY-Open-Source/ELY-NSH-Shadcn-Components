//! 0065 Kbd: each legend shows on its cap; screen readers hear the legends and the action.

use ely_nsh_shadcn::kbd;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(kbd().keys(vec!["cmd".into(), "r".into()]).action("reset"))
}

#[test]
fn caps_and_label() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("cmd") && app.shows("r") && app.shows("reset"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:cmd r reset").unwrap());
}
