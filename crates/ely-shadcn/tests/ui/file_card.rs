//! 0248 FileCard: the sheet stamps the extension; the card opens, its keys download and remove.

use ely_nsh_shadcn::{FileCardVariant, file_card};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("open {name},get {name},del {name},B | KB | MB | GB");
    view()
        .child(file_card().name("take.wav").kind("wav audio").bytes(3_145_728.0).modified("today").labels(labels.clone()).on_open(move || said.set("open".into())).on_download(move || said.set("download".into())).on_remove(move || said.set("remove".into())))
        .child(file_card().name("cal.toml").labels(labels).variant(FileCardVariant::Row))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_card_and_its_keys_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("WAV") && app.shows("TOML") && app.shows("3.0 MB  today"), "{:?}", app.screen().texts());
    app.press("label:open take.wav").unwrap();
    assert!(app.shows("said:open"));
    app.press("label:get take.wav").unwrap();
    assert!(app.shows("said:download"));
    app.press("label:del take.wav").unwrap();
    assert!(app.shows("said:remove"));
}
