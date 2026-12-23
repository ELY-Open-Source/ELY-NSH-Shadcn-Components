//! 0094 QrCode: screen readers hear the label; the caption shows.

use std::time::SystemTime;

use ely_nsh_shadcn::qr_code;
use nsh_core::{prelude::*, time::Clock};

use crate::start_on;

#[component]
fn Probe() -> impl IntoElement {
    view().child(qr_code().value("https://example.com/ely").label("pairing code").caption("scan to pair"))
}

#[test]
fn reads_the_label() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.screen().matches("label:pairing code").unwrap());
    assert!(app.shows("scan to pair"), "{:?}", app.screen().texts());
}
