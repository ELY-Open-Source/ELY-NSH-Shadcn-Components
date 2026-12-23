//! 0254 AttachmentBar: chips past the limit fold into +N, which opens them; the clip key adds, a chip's key removes after it shuts.

use ely_nsh_shadcn::{AttachmentBarVariant, attachment_bar};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("clip,drop {name},{n} on,more {n},B | KB | MB | GB");
    let files = names("a.txt,b.toml,c.png,d.pdf");
    view()
        .child(attachment_bar().label("bar").files(files.clone()).sizes(vec![10.0, 20.0, 30.0, 40.0]).max(2).labels(labels.clone()).on_add(move || said.set("add".into())).on_remove(move |i: &u32| said.set(format!("remove {i}"))).on_open(move |i: &u32| said.set(format!("open {i}"))))
        .child(attachment_bar().label("rail").files(files).labels(labels).variant(AttachmentBarVariant::Rail))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_fold_opens_and_chips_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("MORE 2") && app.shows("4 ON"), "{:?}", app.screen().texts());
    app.press("label:more 2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("MORE 2"), "{:?}", app.screen().texts());
    app.press("label:a.txt 10 B >> nth=0").unwrap();
    assert!(app.shows("said:open 0"));
    app.press("label:clip >> nth=0").unwrap();
    assert!(app.shows("said:add"));
    app.press("label:drop b.toml >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:remove 1"), "{:?}", app.screen().texts());
}
