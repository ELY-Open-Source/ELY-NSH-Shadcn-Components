//! 0332 PianoRoll: Enter erases the note under the cursor and draws where there is none.

use ely_nsh_shadcn::piano_roll;
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            piano_roll()
                .label("roll")
                .notes(vec![60, 0, 1])
                .labels(vec!["Note {note} at beat {beat}".into(), "1/16".into(), "TAP GRID".into()])
                .on_add(move |e: &ely_nsh_shadcn::PianoRollEvent| {
                    if let ely_nsh_shadcn::PianoRollEvent::Add(p, s) = e {
                        said.set(format!("add {p} {s}"))
                    }
                })
                .on_remove(move |e: &ely_nsh_shadcn::PianoRollEvent| {
                    if let ely_nsh_shadcn::PianoRollEvent::Remove(p, s) = e {
                        said.set(format!("remove {p} {s}"))
                    }
                }),
        )
}

#[test]
fn keys_erase_and_draw_at_the_cursor() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:Note C4 at beat 1.1").unwrap());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:remove 60 0") && app.shows("TAP GRID"), "{:?}", app.screen().texts());
    app.press_key("right").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:add 60 1"), "{:?}", app.screen().texts());
}
