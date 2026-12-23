//! 0320 VuMeter: the loudest channel is read out and spoken.

use ely_nsh_shadcn::vu_meter;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(vu_meter().label("vu").channels(vec!["L".into(), "R".into()]).values(vec![-3.0, 1.0]).readout("{value} vu"))
}

#[test]
fn loudest_channel_is_read() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("+1.0 VU"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:vu +1.0 vu").unwrap());
}
