//! 0298 KeyboardToolbar: next and Return move the focus and the count; done reports; the fields keep what is typed.

use ely_nsh_shadcn::{KeyboardToolbarEvent, keyboard_toolbar};
use nsh_core::{platform::Os, prelude::*};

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
                .labels(["previous", "next", "done"].map(SharedString::from).to_vec())
                .on_change(move |e: &KeyboardToolbarEvent| {
                    if let KeyboardToolbarEvent::Change(f, t) = e {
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
    assert!(app.shows("said:change 0 kick") && app.shows("1/3"), "{:?}", app.screen().texts());
    app.press("label:next").unwrap();
    assert!(app.settle());
    assert!(app.shows("2/3"), "{:?}", app.screen().texts());
    app.submit("label:gain").unwrap();
    assert!(app.settle());
    assert!(app.shows("3/3"), "{:?}", app.screen().texts());
    app.press("label:done").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:done") && !app.shows("3/3"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().input_text("label:name").unwrap(), Some("kick"));
}

#[test]
fn the_ends_stop_the_arrows() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("web", |e| e.os = Os::Web).unwrap();
    assert!(app.settle());
    let on = |app: &nsh_testing::Headless| ["label:previous", "label:next"].map(|s| app.screen().enabled(s).unwrap());
    assert_eq!(on(&app), [false, false], "an arrow works with no field in use");
    app.type_text("label:name", "k").unwrap();
    assert!(app.settle());
    assert_eq!(on(&app), [false, true]);
    app.type_text("label:notes", "k").unwrap();
    assert!(app.settle());
    assert_eq!(on(&app), [true, false]);
}
