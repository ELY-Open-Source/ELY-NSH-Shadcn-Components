//! 0247 FileList: the head counts and sums the files; a row opens, its button deletes; no files shows the empty words.

use ely_nsh_shadcn::{FileListVariant, file_list};
use nsh_core::{EllipsizeMode, EventKind, MountItem, NodeId, Size, prelude::*};
use nsh_testing::Headless;

use crate::{Seen, inside, listens, start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

fn labels() -> Vec<SharedString> {
    names("open {name},del {name},nothing here,add some,{n} files,B | KB | MB | GB")
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(file_list().label("files").files(names("a.wav,b.txt")).sizes(vec![1024.0, 10.0]).modified(names("mon,tue")).labels(labels()).on_open(move |i: &u32| said.set(format!("open {i}"))).on_remove(move |i: &u32| said.set(format!("remove {i}"))))
        .child(file_list().label("none").labels(labels()).variant(FileListVariant::Compact))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn rows_open_and_remove() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2 files") && app.shows("1.0 KB") && app.shows("a.wav") && app.shows("1.0 KB · mon") && app.shows("nothing here"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:list[files] >> role:button[del a.wav]").unwrap());
    assert_eq!(app.screen().accessibility_description("label:open a.wav").unwrap().as_deref(), Some("1.0 KB · mon"));
    app.press("label:open a.wav").unwrap();
    assert!(app.shows("said:open 0"));
    app.press("label:del b.txt").unwrap();
    assert!(app.shows("said:remove 1"));
}

#[component]
fn NamesOnly() -> impl IntoElement {
    view().child(file_list().label("files").files(names("a.wav,b.txt")).labels(labels()))
}

#[test]
fn names_alone_have_no_second_line() {
    let (app, _) = start::<NamesOnly>();
    assert_eq!(app.screen().texts(), ["2 files", "a.wav", "b.txt"]);
}

#[component]
fn Sparse() -> impl IntoElement {
    view().w(px(700.0)).child(file_list().label("files").files(names("a.wav,b.txt")).sizes(vec![1023.99 * 1024.0]).labels(labels()))
}

#[test]
fn missing_sizes_and_dates_stay_empty() {
    let mut app = start_desktop::<Sparse>();
    app.set_viewport(Size::new(px(900.0), px(844.0))).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("0 B") && !app.screen().texts().iter().any(|t| t.contains('·')), "{:?}", app.screen().texts());
    assert!(app.shows("1.0 MB") && !app.shows("1024.0 KB"), "what rounds up to a unit reads as that unit: {:?}", app.screen().texts());
}

#[component]
fn Ahead() -> impl IntoElement {
    view().child(file_list().label("files").files(names("a.wav")).sizes(vec![10.0, 90.0]).labels(labels()))
}

#[test]
fn a_size_without_a_file_is_not_counted() {
    let (app, _) = start::<Ahead>();
    assert_eq!(app.screen().texts(), ["1 files", "10 B", "a.wav", "10 B"]);
}

#[component]
fn Odd() -> impl IntoElement {
    let sizes = vec![2048.0, -1024.0, f64::NAN, f64::INFINITY, 1023.75];
    view().child(file_list().label("odd").files(names("a,b,c,d,e")).sizes(sizes).labels(labels()))
}

#[test]
fn the_total_is_of_the_sizes_shown() {
    let (app, _) = start::<Odd>();
    assert_eq!(app.screen().texts(), ["5 files", "3.0 KB", "a", "2.0 KB", "b", "c", "d", "e", "1.0 KB"]);
}

/// The views on screen that take presses and have neither a label nor a text inside.
pub(crate) fn nameless(app: &Headless, seen: &Seen) -> Vec<NodeId> {
    let items = seen.lock().unwrap();
    let nodes = app.screen().layout_nodes();
    let labeled = |id: NodeId| items.iter().rev().find_map(|i| match i {
        MountItem::ViewProps { id: of, props } if *of == id => Some(props.accessibility.label.as_ref().is_some_and(|l| !l.trim().is_empty())),
        _ => None,
    });
    let worded = |id: NodeId| nodes.iter().any(|n| n.id == id && n.text.as_ref().is_some_and(|t| !t.text.text.trim().is_empty()));
    let nameless = |id: NodeId| labeled(id) != Some(true) && !inside(&items, id).into_iter().any(worded);
    nodes.iter().filter(|n| !n.hidden && listens(&items, n.id, EventKind::Press) && nameless(n.id)).map(|n| n.id).collect()
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(file_list().label("files").files(names("a.wav"))).child(file_list().label("some").files(names("b.wav")).labels(names("open {name}")))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, seen) = start::<Wordless>();
    assert!(nameless(&app, &seen).is_empty(), "a control has no name: {:?}", app.screen().texts());
    assert!(app.shows("a.wav") && app.screen().matches("role:button[open b.wav]").unwrap(), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("role:button"), Ok(1), "a list without words opens and deletes nothing");
}

#[test]
fn columns_need_their_room() {
    let app = start_desktop::<Probe>();
    assert!(app.shows("1.0 KB · mon"), "a list narrower than its columns stacks them: {:?}", app.screen().texts());
    let name = app.screen().layout_nodes().into_iter().find_map(|n| n.text.filter(|t| t.text.text == "a.wav")).unwrap();
    assert_eq!((name.text.max_lines, name.text.ellipsize), (1, EllipsizeMode::Middle));
}
