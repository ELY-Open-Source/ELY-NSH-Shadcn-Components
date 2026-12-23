//! 0350 Goniometer: an image named by its label and correlation readout.

use ely_nsh_shadcn::goniometer;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(goniometer().label("phase").value(0.5).labels(vec!["L".into(), "R".into(), "CORR".into(), "PHASE {value}".into(), "PHASE WARN".into()]))
}

#[test]
fn it_reads_the_correlation() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert_eq!(app.screen().count("role:image[phase PHASE +0.50]"), Ok(1));
}
