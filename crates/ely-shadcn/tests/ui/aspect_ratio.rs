//! 0092 AspectRatio: the box keeps its ratio across the width.

use ely_nsh_shadcn::aspect_ratio;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let ratio = signal(0.0_f32);
    view()
        .w(px(320.0))
        .child(aspect_ratio().ratio(2.0).label("wide").child(view().size_full().on_layout(move |b: &Bounds<Points>| ratio.set(b.size.width.0 / b.size.height.0))))
        .child(text(move || format!("ratio:{:.1}", ratio.get())))
}

#[test]
fn holds_the_ratio() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("ratio:2.0") && app.shows("wide"), "{:?}", app.screen().texts());
}
