//! 0247 FileList: the head counts and sums the files; a row opens, its key removes; no files shows the plate.

use ely_nsh_shadcn::{FileListVariant, file_list};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("open {name},del {name},nothing here,add some,{n} files,B | KB | MB | GB");
    view()
        .child(file_list().label("files").files(names("a.wav,b.txt")).sizes(vec![1024.0, 10.0]).modified(names("mon,tue")).labels(labels.clone()).on_open(move |i: &u32| said.set(format!("open {i}"))).on_remove(move |i: &u32| said.set(format!("remove {i}"))))
        .child(file_list().label("none").labels(labels).variant(FileListVariant::Compact))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn rows_open_and_remove() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2 files") && app.shows("1.0 KB") && app.shows("WAV") && app.shows("nothing here"), "{:?}", app.screen().texts());
    app.press("label:open a.wav").unwrap();
    assert!(app.shows("said:open 0"));
    app.press("label:del b.txt").unwrap();
    assert!(app.shows("said:remove 1"));
}
