//! 0110 Frame: the tag shows on its edge, the content inside.

use ely_nsh_shadcn::{FrameVariant, frame};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(frame().tag("unit 04").child(text("preamp"))).child(frame().variant(FrameVariant::Ruler).child(text("ruled")))
}

#[test]
fn tag_and_content_show() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("UNIT 04") && app.shows("preamp") && app.shows("ruled"), "{:?}", app.screen().texts());
}
