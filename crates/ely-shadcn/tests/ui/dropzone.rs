//! 0246 Dropzone: dropped files split into taken and refused by extension; the button asks for the picker; the title follows a drag over it.

use ely_nsh_shadcn::{DropzoneVariant, dropzone};
use nsh_core::{EventKind, EventPayload, platform::Os, prelude::*};

use crate::{blanks, listens, start};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("drop here,stems only,let go,browse,{n} refused,25 MB max");
    view()
        .child(dropzone().label("zone").labels(labels.clone()).accept(names("wav,toml")).on_drop(move |f: &Vec<SharedString>| said.update(|s| s.push_str(&format!(" drop {}", f.join(" "))))).on_reject(move |n: &u32| said.update(|s| s.push_str(&format!(" reject {n}")))).on_browse(move || said.set("browse".into())))
        .child(dropzone().label("strip").labels(labels).variant(DropzoneVariant::Row))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn drops_split_by_extension() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("drop here") && app.shows("WAV") && app.shows("TOML"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.drop_files("label:zone", vec!["file:///c/take%2001.wav".into(), "file:///c/fw.bin".into()]).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said: reject 1 drop file:///c/take%2001.wav") && app.shows("1 refused"), "{:?}", app.screen().texts());
    app.drop_files("label:zone", vec!["file:///c/take02.WAV".into()]).unwrap();
    assert!(app.settle());
    assert!(!app.shows("1 refused"), "a clean drop clears the refusal: {:?}", app.screen().texts());
    app.press("text:browse >> nth=0").unwrap();
    assert!(app.shows("said:browse"));
}

#[test]
fn its_parts_are_reached_one_by_one() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("role:group[zone] >> role:button[browse]").unwrap());
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(dropzone().label("zone"))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, _) = start::<Wordless>();
    assert_eq!(app.screen().count("role:button"), Ok(0));
    assert_eq!(blanks(&app), 0, "a text that is not given leaves no blank line");
}

#[component]
fn Titled() -> impl IntoElement {
    let taken = signal(0_usize);
    view()
        .child(dropzone().label("zone").labels(names("drop here")).accept(names("csv,.TAR.GZ")).on_drop(move |f: &Vec<SharedString>| taken.update(|n| *n += f.len())))
        .child(text(move || format!("taken:{}", taken.get())))
}

#[test]
fn a_title_stays_while_files_are_over_it() {
    let (mut app, seen) = start::<Titled>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    let zone = app.screen().layout_nodes().iter().map(|n| n.id).find(|&id| listens(&seen.lock().unwrap(), id, EventKind::FileDragEnter)).unwrap();
    app.engine().control().dispatch_event(zone, EventKind::FileDragEnter, EventPayload::FileDrop(vec!["file:///c/a.csv".into()]));
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("drop here"), "{:?}", app.screen().texts());
}

#[test]
fn an_extension_counts_whole_and_in_any_case() {
    let (mut app, _) = start::<Titled>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    let mut taken = 0;
    for stem in ["a", "a.b", "\u{e9}t\u{e9}", "csv", "100%"] {
        for (end, ok) in [(".csv", true), (".CSV", true), (".tar.gz", true), (".Tar.Gz", true), (".gz", false), (".xcsv", false), ("csv", false), (".", false), ("", false)] {
            app.drop_files("label:zone", vec![format!("file:///c/{stem}{end}")]).unwrap();
            assert!(app.settle(), "the app never settled");
            taken += usize::from(ok);
            assert!(app.shows(&format!("taken:{taken}")), "{stem}{end}: {:?}", app.screen().texts());
        }
    }
    assert_eq!(app.screen().count("role:alert"), Ok(0), "a refusal without words says nothing");
}

#[component]
fn Loose() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(dropzone().label("zone").accept(vec![" csv ".into(), ".".into()]).on_drop(move |f: &Vec<SharedString>| said.update(|s| s.push_str(&f.join(" ")))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn spaces_and_dots_around_an_extension_do_not_count() {
    let (mut app, _) = start::<Loose>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.drop_files("label:zone", vec!["file:///a.csv".into(), "file:///b.".into()]).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:file:///a.csv"), "{:?}", app.screen().texts());
}
