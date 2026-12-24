//! 0264 FindReplace: a query counts its matches and return steps through them, none says so, the replace field opens and replaces, and close reports.

use ely_nsh_shadcn::find_replace;
use nsh_core::prelude::*;

use crate::start;

fn bar(query: &'static str) -> impl IntoElement {
    let said = signal(String::new());
    let labels = ["find", "replace with", "{n} of {total}", "no matches", "prev", "next", "replace", "replace all", "case", "word", "regex", "close", "toggle"];
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            find_replace()
                .label("search")
                .value("ch1 gain\nch2 gain\nch3 mute")
                .query(query)
                .labels(labels.map(SharedString::from).to_vec())
                .on_change(move |t: &String| said.set(t.replace('\n', "|")))
                .on_close(move || said.set("close".into())),
        )
}

#[component]
fn Empty() -> impl IntoElement {
    bar("")
}

#[component]
fn Asked() -> impl IntoElement {
    bar("gain")
}

#[test]
fn a_query_counts_and_close_reports() {
    let (mut app, _) = start::<Empty>();
    assert!(!app.screen().enabled("label:next").unwrap());
    app.type_text("label:find", "gain\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("1 of 2"), "{:?}", app.screen().texts());
    app.type_text("label:find", "z").unwrap();
    assert!(app.settle());
    assert!(app.shows("no matches"), "{:?}", app.screen().texts());
    app.press("label:close").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:close"));
}

#[test]
fn the_chevron_opens_the_replace_field_which_replaces_every_match() {
    let (mut app, _) = start::<Asked>();
    assert!(app.shows("0 of 2") && !app.shows("replace all"), "{:?}", app.screen().texts());
    app.press("label:toggle").unwrap();
    assert!(app.settle(), "the app never settled");
    app.type_text("label:replace with", "level").unwrap();
    app.press("text:replace all").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:ch1 level|ch2 level|ch3 mute") && app.shows("no matches"), "{:?}", app.screen().texts());
}

#[test]
fn escape_in_the_field_asks_to_close() {
    let (mut app, _) = start::<Asked>();
    app.type_text("label:find", "x").unwrap();
    app.press_key("escape").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:close"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::find_replace().label("text").value("one two").variant(ely_nsh_shadcn::FindReplaceVariant::Replace)
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}

#[test]
fn the_search_box_is_the_field_itself() {
    let (app, seen) = start::<Empty>();
    let items = seen.lock().unwrap();
    let boxes: Vec<_> = app.screen().layout_nodes().iter().map(|n| n.id).filter(|&id| items.iter().rev().any(|item| matches!(item, nsh_core::MountItem::ViewProps { id: of, props } if *of == id && props.accessibility.role == AccessibilityRole::Search))).collect();
    let field = |id: &nsh_core::NodeId| items.iter().any(|item| matches!(item, nsh_core::MountItem::Create { id: of, kind: nsh_core::ViewKind::Input, .. } if of == id));
    assert!(boxes.len() == 1 && field(&boxes[0]), "{boxes:?}");
}
