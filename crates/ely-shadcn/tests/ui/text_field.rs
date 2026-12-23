//! 0013 TextField: typing and return report the text; an invalid value reaches screen readers.

use ely_nsh_shadcn::{TextFieldVariant, text_field};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (typed, sent) = (signal(String::new()), signal(String::new()));
    view()
        .child(
            text_field()
                .label("name")
                .on_change(move |t: &String| typed.set(t.clone()))
                .on_submit(move |t: &String| sent.set(t.clone())),
        )
        .child(text_field().label("mail").variant(TextFieldVariant::Email).invalid(true).hint("bad address"))
        .child(text(move || format!("typed:{} sent:{}", typed.get(), sent.get())))
}

#[test]
fn typing_and_return_report_the_text() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:name", "bench\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("typed:bench sent:bench"));
}

#[test]
fn an_invalid_field_says_so_and_shows_its_error() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().accessibility_state("label:mail").unwrap().invalid);
    assert!(app.shows("bad address"));
}
