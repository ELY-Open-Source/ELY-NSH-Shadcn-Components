//! 0078 ProgressRing: the readout clamps to 100.

use ely_nsh_shadcn::progress_ring;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(progress_ring().label("buffer").value(140.0).format("{value}%"))
}

#[test]
fn clamps_the_value() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("100%"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:progressbar[buffer]").unwrap());
}
