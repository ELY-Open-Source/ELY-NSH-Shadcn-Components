//! 0250 FileBrowser: folders enter, files open, the path and the up key climb; the grid key swaps the rows for stamped sheets.

use ely_nsh_shadcn::{FileBrowserVariant, file_browser};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let rows = vec![names("a.wav,2048,mon,wav audio")];
    let labels = names("name | size | when | kind,up,as list,as grid,empty,B | KB | MB | GB");
    view()
        .child(file_browser().label("disk").path(names("root,sub")).folders(names("docs")).rows(rows).labels(labels.clone()).on_enter(move |i: &u32| said.set(format!("enter {i}"))).on_open(move |i: &u32| said.set(format!("open {i}"))).on_navigate(move |d: &u32| said.set(format!("go {d}"))))
        .child(file_browser().label("bare").path(names("root")).labels(labels).variant(FileBrowserVariant::Grid))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn entries_open_and_the_path_climbs() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.shows("2.0 KB") && !app.shows("WAV") && app.shows("empty"), "{:?}", app.screen().texts());
    app.press("label:docs").unwrap();
    assert!(app.shows("said:enter 0"));
    app.press("label:a.wav").unwrap();
    assert!(app.shows("said:open 0"));
    app.press("label:up >> nth=0").unwrap();
    assert!(app.shows("said:go 1"));
    app.press("label:as grid >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("WAV"), "{:?}", app.screen().texts());
}
