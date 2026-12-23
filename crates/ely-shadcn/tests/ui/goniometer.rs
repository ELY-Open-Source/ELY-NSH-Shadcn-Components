//! 0350 Goniometer: an image named by its label and correlation readout.

use ely_nsh_shadcn::goniometer;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(goniometer().label("phase").value(0.5).labels(vec!["L".into(), "R".into(), "Correlation".into(), "Phase {value}".into(), "Phase warning".into()]))
}

#[test]
fn it_reads_the_correlation() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert_eq!(app.screen().count("role:image[phase Phase +0.50]"), Ok(1));
}
