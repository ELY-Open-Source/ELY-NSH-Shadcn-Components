//! 0123 FieldSet: the legend names the group; locked, screen readers hear it disabled and the note shows.

use ely_nsh_shadcn::field_set;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(field_set().legend("midi").note("locked while recording").disabled(true).child(text("channel")))
}

#[test]
fn a_locked_set_says_so() {
    let (app, _) = start::<Probe>();
    assert!(!app.screen().enabled("role:group[midi]").unwrap());
    assert!(app.shows("MIDI") && app.shows("locked while recording") && app.shows("channel"), "{:?}", app.screen().texts());
}
