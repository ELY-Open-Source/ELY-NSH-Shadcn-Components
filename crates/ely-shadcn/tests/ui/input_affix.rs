//! 0023 InputAffix: the prefix and suffix stand beside the text, which the field reports without them.

use ely_nsh_shadcn::input_affix;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (typed, sent) = (signal(String::new()), signal(String::new()));
    view()
        .child(input_affix().label("price").prefix("$").suffix("USD").on_change(move |t: &String| typed.set(t.clone())).on_submit(move |t: &String| sent.set(t.clone())))
        .child(text(move || format!("typed:{} sent:{}", typed.get(), sent.get())))
}

#[test]
fn the_affixes_show_around_the_text() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("$") && app.shows("USD"));
    app.type_text("label:price", "42.50\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("typed:42.50 sent:42.50"), "{:?}", app.screen().texts());
}

#[component]
fn Blank() -> impl IntoElement {
    input_affix().label("price").prefix(" ").suffix(" ")
}

#[test]
fn a_blank_affix_takes_no_room() {
    let (app, _) = start::<Blank>();
    let nodes = app.screen().layout_nodes();
    let blank = nodes.iter().filter(|n| n.text.as_ref().is_some_and(|t| t.text.text == " ")).count();
    assert_eq!(blank, 0, "a blank affix still stands in the box");
}
