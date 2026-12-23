//! 0246 Dropzone: dropped files split into taken and refused by extension; the key asks for the picker.

use ely_nsh_shadcn::{DropzoneVariant, dropzone};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("drop here,stems only,let go,browse,{n} refused,25 MB max");
    view()
        .child(dropzone().label("zone").labels(labels.clone()).accept(names("wav,toml")).on_drop(move |f: &Vec<SharedString>| said.update(|s| s.push_str(&format!(" drop {}", f.join(" "))))).on_reject(move |n: &u32| said.update(|s| s.push_str(&format!(" reject {n}")))).on_browse(move || said.set("browse".into())))
        .child(dropzone().label("strip").labels(labels).variant(DropzoneVariant::Strip))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn drops_split_by_extension() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("DROP HERE") && app.shows("WAV") && app.shows("TOML"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.drop_files("label:zone", vec!["file:///c/take%2001.wav".into(), "file:///c/fw.bin".into()]).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said: reject 1 drop file:///c/take%2001.wav") && app.shows("1 refused"), "{:?}", app.screen().texts());
    app.press("text:BROWSE >> nth=0").unwrap();
    assert!(app.shows("said:browse"));
}
