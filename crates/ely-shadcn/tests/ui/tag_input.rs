//! 0025 TagInput: the add key opens a field that adds tags; a chip's key and Backspace remove them.

use ely_nsh_shadcn::tag_input;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .child(
            tag_input()
                .label("tags")
                .tags(vec![SharedString::from("ANALOG"), SharedString::from("STEREO")])
                .add("+ add tag")
                .remove("remove {tag}")
                .on_add(move |t: &String| log.update(|l| l.push_str(&format!("+{t}"))))
                .on_remove(move |i: &u32| log.update(|l| l.push_str(&format!("-{i}")))),
        )
        .child(text(move || format!("log:{}", log.get())))
}

#[test]
fn tags_are_added_and_removed() {
    let (mut app, _) = start::<Probe>();
    app.press("label:remove ANALOG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("log:-0"));
    app.press("label:+ add tag").unwrap();
    assert!(app.settle());
    app.type_text("label:tags", "LOCKED\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("log:-0+LOCKED"));
    assert!(app.shows("LOCKED"));
}
