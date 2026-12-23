//! 0077 ProgressBar: the readout rounds the value; screen readers hear a progress bar.

use ely_nsh_shadcn::progress_bar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(progress_bar().label("flash").value(42.6).format("{value}%"))
}

#[test]
fn rounds_the_readout() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("43%"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:progressbar[flash]").unwrap());
}
