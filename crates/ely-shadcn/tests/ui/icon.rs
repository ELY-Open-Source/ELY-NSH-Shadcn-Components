//! 0090 Icon: a labelled glyph is an image screen readers name; an unlabelled one is hidden.

use ely_nsh_shadcn::{IconGlyph, icon};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(icon().glyph(IconGlyph::Power).label("power")).child(icon().glyph(IconGlyph::Check))
}

#[test]
fn only_a_labelled_icon_is_an_image() {
    let (app, _) = start::<Probe>();
    assert_eq!(app.screen().count("role:image[power]"), Ok(1));
    assert_eq!(app.screen().count("role:image"), Ok(1));
}
