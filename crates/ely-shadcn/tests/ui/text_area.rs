//! 0014 TextArea: lines go in, the count follows them and stops at the limit.

use ely_nsh_shadcn::text_area;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let typed = signal(String::new());
    view()
        .child(text_area().label("notes").max(10_u32).on_change(move |t: &String| typed.set(t.clone())))
        .child(text(move || format!("typed:{}", typed.get().replace('\n', "|"))))
}

#[test]
fn lines_are_counted_up_to_the_limit() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:notes", "ab\ncd").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("typed:ab|cd"));
    assert!(app.shows("5 / 10"));
    app.type_text("label:notes", "efghijkl").unwrap();
    assert!(app.settle());
    assert!(app.shows("10 / 10"));
}
