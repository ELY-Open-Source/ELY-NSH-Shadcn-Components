//! 0265 WhiteboardCanvas: a drag draws a shape, undo takes it back, and the tool in hand is the one pressed.

use ely_nsh_shadcn::whiteboard_canvas;
use nsh_core::{Checked, prelude::*};
use nsh_testing::{DragOptions, Headless};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            whiteboard_canvas()
                .label("board")
                .names(["select", "pen", "line", "rect", "ellipse", "text", "eraser"].map(SharedString::from).to_vec())
                .labels(vec!["undo".into(), "redo".into(), "clear".into(), "zoom".into()])
                .on_change(move |n: &u32| said.set(format!("{n} shapes"))),
        )
}

/// Whether the button of the tool `name` is pressed in.
fn held(app: &Headless, name: &str) -> bool {
    app.screen().accessibility_state(&format!("label:{name}")).unwrap().pressed == Some(Checked::True)
}

#[test]
fn a_drag_draws_and_undo_takes_it_back() {
    let (mut app, _) = start::<Probe>();
    assert!(held(&app, "pen") && !held(&app, "rect"));
    app.press("label:rect").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(held(&app, "rect") && !held(&app, "pen"));
    app.drag("role:image[board]", point(px(64.0), px(48.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("said:1 shapes"), "{:?}", app.screen().texts());
    app.press("label:undo").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:0 shapes"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::whiteboard_canvas().label("board")
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
