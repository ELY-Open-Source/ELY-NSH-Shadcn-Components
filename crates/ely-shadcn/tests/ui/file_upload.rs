//! 0245 FileUpload: the key asks for the picker, an oversize file says so, a removed row folds then reports.

use ely_nsh_shadcn::{FileUploadVariant, file_upload};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("choose,none yet,any file,drop {name},{name} over {limit},{n} files,B | KB | MB | GB");
    view()
        .child(file_upload().label("stems").files(names("a.wav,big.bin")).sizes(vec![2048.0, 30_000_000.0]).limit(25_000_000.0).labels(labels.clone()).on_choose(move || said.set("choose".into())).on_remove(move |i: &u32| said.set(format!("remove {i}"))))
        .child(file_upload().label("one").labels(labels).variant(FileUploadVariant::Compact))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_key_asks_and_a_row_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2.0 KB") && app.shows("2 files") && app.shows("big.bin over 23.8 MB") && app.shows("none yet"), "{:?}", app.screen().texts());
    app.press("text:choose >> nth=0").unwrap();
    assert!(app.shows("said:choose"));
    app.press("label:drop big.bin").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:remove 1"), "{:?}", app.screen().texts());
}
