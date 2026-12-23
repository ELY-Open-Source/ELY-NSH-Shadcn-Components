//! 0108 Panel: the header shows the title and meta over the body; screen readers hear a group named by the title, its parts one by one.

use std::time::SystemTime;

use ely_nsh_shadcn::{PanelVariant, button, panel};
use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(panel().title("signal matrix").meta("8x8").child(text("routes")).child(button().label("clear")))
        .child(panel().title("inner").variant(PanelVariant::Muted).child(text("levels")))
}

#[test]
fn shows_header_and_body() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.shows("signal matrix") && app.shows("8x8") && app.shows("routes") && app.shows("levels"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:group[signal matrix] >> role:button[clear]").unwrap());
    assert!(app.screen().matches("role:header[inner]").unwrap());
}
