//! 0078 ProgressRing: the readout clamps to 100 and does not reach it early.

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

#[component]
fn Nearly() -> impl IntoElement {
    view().child(progress_ring().label("storage").value(99.6).format("{value}%")).child(progress_ring().label("quiet").value(12.0))
}

#[test]
fn it_reads_as_full_only_once_it_is() {
    let (app, _) = start::<Nearly>();
    assert!(app.shows("99%") && !app.shows("100%"), "{:?}", app.screen().texts());
}
