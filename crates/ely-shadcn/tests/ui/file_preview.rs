//! 0251 FilePreview: text prints under its line numbers; a file of no known kind shows the plate; the key downloads.

use ely_nsh_shadcn::{FilePreviewVariant, file_preview};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("IMAGE | TEXT | AUDIO | VIDEO | PDF,no preview,get it instead,save");
    view()
        .child(file_preview().label("pane").name("cal.toml").text("rate = 48000\nlock = true").labels(labels.clone()).on_download(move || said.set("download".into())))
        .child(file_preview().label("plate").name("fw.bin").labels(labels).variant(FilePreviewVariant::Plate))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn text_prints_and_others_show_the_plate() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("rate = 48000") && app.shows("2") && app.shows("TEXT") && app.shows("NO PREVIEW") && app.shows("BIN"), "{:?}", app.screen().texts());
    app.press("text:SAVE >> nth=0").unwrap();
    assert!(app.shows("said:download"));
}
