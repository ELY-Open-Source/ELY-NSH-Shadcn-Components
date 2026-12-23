//! 0022 MaskedInput: digits go into the pattern's slots with its fixed characters between them.

use ely_nsh_shadcn::masked_input;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (digits, done) = (signal(String::new()), signal(String::new()));
    view()
        .child(
            masked_input()
                .label("date")
                .mask("####-##-##")
                .on_change(move |d: &String| digits.set(d.clone()))
                .on_complete(move |d: &String| done.set(d.clone())),
        )
        .child(text(move || format!("digits:{} done:{}", digits.get(), done.get())))
}

#[test]
fn digits_fill_the_pattern_and_complete_it() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:date", "20261209").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("digits:20261209 done:2026-12-09"));
    assert_eq!(app.screen().input_text("label:date").unwrap(), Some("2026-12-09"));
}
