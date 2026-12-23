//! 0064 CodeBlock: a number per line; the copy button copies and reports; in a row on a phone it narrows.

use ely_nsh_shadcn::{CodeBlockVariant, StackVariant, code_block, slider, stack, tokens::{size, stroke, text}};
use nsh_core::{ViewKind, prelude::*};

use crate::{start, start_desktop};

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

#[component]
fn Untitled() -> impl IntoElement {
    view().child(code_block().code("a = 1")).child(code_block().code("b = 2").copy("copy"))
}

#[test]
fn a_panel_without_a_title_has_no_file_mark_and_without_a_button_no_header() {
    let (app, _) = start::<Untitled>();
    let nodes = app.screen().layout_nodes();
    assert_eq!(nodes.iter().filter(|n| n.kind == ViewKind::Canvas).count(), 2, "only the copy button has its glyph and its check");
    assert_eq!(nodes.iter().filter(|n| n.bounds.size.height == size::HEADER).count(), 1);
    assert!(app.screen().texts().iter().all(|t| !t.is_empty()), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().w(px(200.0)).child(code_block().variant(CodeBlockVariant::Bare).code("pnpm install --frozen-lockfile --prefer-offline").copy("copy"))
}

#[test]
fn in_the_bare_look_long_lines_end_before_the_copy_button() {
    let app = start_desktop::<Bare>();
    let nodes = app.screen().layout_nodes();
    let line = nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text.starts_with("pnpm"))).unwrap().id;
    let around = std::iter::successors(Some(line), |id| nodes.iter().find(|n| n.id == *id).map(|n| n.parent));
    let scroller = around.filter_map(|id| nodes.iter().find(|n| n.id == id)).find(|n| n.scroll.is_some()).unwrap().bounds;
    let button = app.screen().layout("label:copy").unwrap().unwrap().bounds;
    assert!(scroller.origin.x + scroller.size.width <= button.origin.x, "{scroller:?} runs under {button:?}");
}
