//! 0177 TableOfContents: a heading reports its index; the current one is named so; section numbers follow the depths.

use ely_nsh_shadcn::{TableOfContentsVariant, table_of_contents};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(table_of_contents().title("contents").headings(vec!["overview".into(), "signal path".into()]).levels(vec![0, 1]).label("{heading}, current").on_jump(move |i: &u32| got.set(*i as i64))).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:overview, current").unwrap(), "{:?}", app.screen().texts());
    app.press("label:signal path").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:1"), "{:?}", app.screen().texts());
}

#[component]
fn Numbered() -> impl IntoElement {
    table_of_contents()
        .title("contents")
        .headings(["start", "connect", "build", "domains", "verify a record that has a long name and wraps", "end"].map(SharedString::from).to_vec())
        .levels(vec![0, 1, 1, 0, 2])
        .variant(TableOfContentsVariant::Numbered)
}

#[test]
fn numbers_count_each_depth_again_and_a_heading_needs_no_words_of_its_own() {
    let (app, _) = start::<Numbered>();
    for number in ["1", "1.1", "1.2", "2", "2.1.1", "3"] {
        assert!(app.shows(number), "{number}: {:?}", app.screen().texts());
    }
    assert!(app.screen().matches("label:start").unwrap(), "without `label` the current heading says its words");
}

#[component]
fn Deep() -> impl IntoElement {
    table_of_contents().title("contents").headings(vec!["start".into(), "abyss".into()]).levels(vec![0, 4000]).variant(TableOfContentsVariant::Numbered)
}

#[test]
fn a_level_past_the_sixth_stands_as_the_sixth() {
    let (app, _) = start::<Deep>();
    assert!(app.shows("1.1.1.1.1.1"), "{:?}", app.screen().texts().iter().map(|t| t.len()).collect::<Vec<_>>());
}
