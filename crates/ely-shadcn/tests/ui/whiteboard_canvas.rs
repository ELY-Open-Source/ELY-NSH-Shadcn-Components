//! 0265 WhiteboardCanvas: a drag draws a shape, undo takes it back, and the tool in hand names itself.

use ely_nsh_shadcn::whiteboard_canvas;
use nsh_core::prelude::*;
use nsh_testing::DragOptions;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            whiteboard_canvas()
                .label("board")
                .tools(["select", "pen", "line", "rect", "ellipse", "text", "eraser"].map(SharedString::from).to_vec())
                .names(["select", "pen", "line", "rect", "ellipse", "text", "eraser"].map(SharedString::from).to_vec())
                .labels(vec!["undo".into(), "redo".into(), "clear".into(), "zoom".into()])
                .on_change(move |n: &u32| said.set(format!("{n} shapes"))),
        )
}

#[test]
fn a_drag_draws_and_undo_takes_it_back() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("pen"), "{:?}", app.screen().texts());
    app.press("label:rect").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("rect"));
    app.drag("role:image[board]", point(px(64.0), px(48.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.shows("said:1 shapes"), "{:?}", app.screen().texts());
    app.press("label:undo").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:0 shapes"), "{:?}", app.screen().texts());
}
