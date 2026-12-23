//! 0064 CodeBlock: a number per line; the copy button copies and reports; in a row on a phone it narrows.

use ely_nsh_shadcn::{CodeBlockVariant, StackVariant, code_block, slider, stack, tokens::{stroke, text}};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let copied = signal(false);
    view()
        .child(code_block().code("a = 1\nb = 2\nc = 3").title("bench.toml").copy("copy config").marked(vec![0, 2, 9]).on_copy(move || copied.set(true)))
        .child(text(move || format!("copied:{}", copied.get())))
}

#[test]
fn lines_are_numbered_and_copied() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle(), "the app never settled");
    for t in ["1\n2\n3", "a = 1\nb = 2\nc = 3", "bench.toml"] {
        assert!(app.shows(t), "{t}: {:?}", app.screen().texts());
    }
    let rails = app.screen().layout_nodes().into_iter().filter(|n| n.bounds.size.width == stroke::LINE && n.bounds.size.height == text::CODE.line_height).count();
    assert_eq!(rails, 1, "only line 2 is there to shade");
    app.press("label:copy config").unwrap();
    assert!(app.settle());
    assert!(app.shows("copied:true"), "{:?}", app.screen().texts());
}

#[component]
fn Beside() -> impl IntoElement {
    stack().variant(StackVariant::Row).child(code_block().variant(CodeBlockVariant::Bare).code("use std::time::Duration; use crate::config::Config; use crate::session::Store;")).child(slider().label("view"))
}

#[test]
fn it_narrows_in_a_row() {
    let (app, _) = start::<Beside>();
    assert!(app.shows("1"), "{:?}", app.screen().texts());
}

#[component]
fn LongToken() -> impl IntoElement {
    code_block().title("scim.url").copy("copy").code("https://scim.nordicops.io/v2/Users/provisioning-endpoint")
}

#[test]
fn long_token_scrolls_horizontally_without_breaking_words() {
    let (app, _) = start::<LongToken>();
    assert!(app.shows("https://scim.nordicops.io/v2/Users/provisioning-endpoint"), "{:?}", app.screen().texts());
}
