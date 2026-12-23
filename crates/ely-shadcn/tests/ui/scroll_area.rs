//! 0106 ScrollArea: it keeps its height and names its region for screen readers.

use ely_nsh_shadcn::scroll_area;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let tall = signal(0.0_f32);
    view()
        .child(scroll_area().label("event log").children((0..40).map(|i| text(format!("line {i}"))).collect::<Vec<_>>()).on_layout(move |b: &Bounds<Points>| tall.set(b.size.height.0)))
        .child(text(move || format!("tall:{}", tall.get())))
}

#[test]
fn keeps_its_height() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("tall:320"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:event log").unwrap());
}
