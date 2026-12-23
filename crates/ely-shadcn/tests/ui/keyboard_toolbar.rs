//! 0298 KeyboardToolbar: next moves the focus and the counter; done reports.

use ely_nsh_shadcn::keyboard_toolbar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            keyboard_toolbar()
                .label("fields")
                .fields(vec!["name".into(), "gain".into(), "notes".into()])
                .labels(["previous", "next", "DONE"].map(SharedString::from).to_vec())
                .on_change(move |e: &ely_nsh_shadcn::KeyboardToolbarEvent| {
                    if let ely_nsh_shadcn::KeyboardToolbarEvent::Change(f, t) = e {
                        said.set(format!("change {f} {t}"));
                    }
                })
                .on_done(move || said.set("done".into())),
        )
}

#[test]
fn next_steps_and_done_reports() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:name", "kick").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 0 kick"), "{:?}", app.screen().texts());
    assert!(app.shows("01 / 03"), "{:?}", app.screen().texts());
    app.press("label:next").unwrap();
    assert!(app.settle());
    assert!(app.shows("02 / 03"), "{:?}", app.screen().texts());
    app.press("label:DONE").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:done"), "{:?}", app.screen().texts());
}
