//! 0254 AttachmentBar: chips past the most fold into +N, which opens them; the clip button adds, a chip's button removes the file it stands for.

use ely_nsh_shadcn::{AttachmentBarVariant, attachment_bar};
use nsh_core::prelude::*;

use crate::{file_list::nameless, start};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

fn labels() -> Vec<SharedString> {
    names("clip,drop {name},{n} on,more {n},B | KB | MB | GB")
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let files = names("a.txt,b.toml,c.png,d.pdf");
    view()
        .child(attachment_bar().label("bar").files(files.clone()).sizes(vec![10.0, 20.0, 30.0, 40.0]).max(2).labels(labels()).on_add(move || said.set("add".into())).on_remove(move |i: &u32| said.set(format!("remove {i}"))).on_open(move |i: &u32| said.set(format!("open {i}"))))
        .child(attachment_bar().label("rail").files(files).labels(labels()).variant(AttachmentBarVariant::Rail))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_fold_opens_and_chips_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("more 2") && app.shows("4 on"), "{:?}", app.screen().texts());
    app.press("label:more 2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("more 2"), "{:?}", app.screen().texts());
    app.press("label:a.txt 10 B >> nth=0").unwrap();
    assert!(app.shows("said:open 0"));
    app.press("label:clip >> nth=0").unwrap();
    assert!(app.shows("said:add"));
    app.press("label:drop b.toml >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:remove 1"), "{:?}", app.screen().texts());
}

#[component]
fn Editing() -> impl IntoElement {
    let files = signal(names("a.txt,b.toml,c.png"));
    view().child(attachment_bar().label("bar").files(files).max(1).labels(labels()).on_remove(move |i: &u32| files.update(|f| drop(f.remove(*i as usize)))))
}

#[test]
fn the_fold_follows_the_files() {
    let (mut app, _) = start::<Editing>();
    assert!(app.shows("more 2") && app.shows("a.txt") && !app.shows("b.toml"), "{:?}", app.screen().texts());
    app.press("label:drop a.txt").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("more 1") && app.shows("b.toml") && app.shows("2 on"), "{:?}", app.screen().texts());
    app.press("label:drop b.toml").unwrap();
    app.press("label:drop c.png").unwrap();
    assert!(app.settle());
    assert!(!app.screen().texts().iter().any(|t| t.contains("on") || t.contains("more")), "an empty bar counts nothing: {:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(attachment_bar().label("bar").files(names("a.txt,b.txt")).sizes(vec![f64::NAN]).max(1))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, seen) = start::<Wordless>();
    assert!(nameless(&app, &seen).is_empty(), "a control has no name: {:?}", app.screen().texts());
    assert!(app.shows("a.txt") && app.shows("b.txt"), "nothing folds without a name for the rest: {:?}", app.screen().texts());
}