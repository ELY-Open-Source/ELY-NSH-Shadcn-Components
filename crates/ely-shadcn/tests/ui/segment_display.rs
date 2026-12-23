//! 0317 SegmentDisplay: the reading and unit are spoken; the unit shows beside the segments.

use ely_nsh_shadcn::segment_display;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(segment_display().label("freq").value("48.000").unit("hz").places(6))
}

#[test]
fn reading_and_unit_are_spoken() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:freq 48.000 hz").unwrap());
    assert!(app.shows("hz"), "{:?}", app.screen().texts());
}
