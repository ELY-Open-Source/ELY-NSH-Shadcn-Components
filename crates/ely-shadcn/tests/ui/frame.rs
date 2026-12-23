//! 0110 Frame: the tag shows over the content; without one only the content does.

use ely_nsh_shadcn::{FrameVariant, frame};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(frame().tag("unit 04").child(text("preamp"))).child(frame().variant(FrameVariant::Muted).child(text("ruled")))
}

#[test]
fn tag_and_content_show() {
    let (app, _) = start::<Probe>();
    assert_eq!(app.screen().texts(), ["unit 04", "preamp", "ruled"]);
}
