//! 0074 Tag: the remove key reports after the chip punches out.

use ely_nsh_shadcn::tag;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let removed = signal(0);
    view().child(tag().label("xlr").remove("remove {label}").on_remove(move || removed.update(|n| *n += 1))).child(text(move || format!("removed:{}", removed.get())))
}

#[test]
fn remove_key_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("xlr"), "{:?}", app.screen().texts());
    app.press("label:remove xlr").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("removed:1"), "{:?}", app.screen().texts());
}
