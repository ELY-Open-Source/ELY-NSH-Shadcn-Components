//! 0138 SignaturePad: a drag draws a stroke and reports it; undo takes it back, clear takes them all.

use ely_nsh_shadcn::signature_pad;
use nsh_core::prelude::*;
use nsh_testing::DragOptions;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let strokes = signal(0_u32);
    view()
        .child(signature_pad().label("pad").prompt("sign here").clear("clear").undo("undo").signed("recorded").baseline("operator").on_change(move |n: &u32| strokes.set(*n)))
        .child(text(move || format!("strokes:{}", strokes.get())))
}

#[test]
fn draws_and_undoes() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("role:image[pad]").unwrap());
    assert!(app.shows("sign here") && !app.shows("recorded"));
    app.drag("label:pad", point(px(80.0), px(10.0)), DragOptions::default()).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("strokes:1") && app.shows("recorded"), "{:?}", app.screen().texts());
    app.press("undo").unwrap();
    assert!(app.settle());
    assert!(app.shows("strokes:0") && !app.shows("recorded"), "{:?}", app.screen().texts());
}

#[test]
fn clear_takes_every_stroke() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().enabled("label:clear").unwrap() && !app.screen().enabled("label:undo").unwrap());
    for n in 1..=2 {
        app.drag("label:pad", point(px(60.0), px(20.0)), DragOptions::default()).unwrap();
        assert!(app.settle());
        assert!(app.shows(&format!("strokes:{n}")), "{:?}", app.screen().texts());
    }
    app.press("clear").unwrap();
    assert!(app.settle());
    assert!(app.shows("strokes:0"), "{:?}", app.screen().texts());
}
