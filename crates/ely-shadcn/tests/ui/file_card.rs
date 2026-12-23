//! 0248 FileCard: the card shows the extension until it has a picture; it opens, its buttons download and delete.

use ely_nsh_shadcn::{FileCardVariant, file_card, tokens::size::TOUCH_MIN};
use nsh_core::{ViewKind, prelude::*};

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("open {name},get {name},del {name},B | KB | MB | GB");
    view()
        .child(file_card().name("take.wav").kind("wav audio").bytes(3_145_728.0).modified("today").labels(labels.clone()).on_open(move || said.set("open".into())).on_download(move || said.set("download".into())).on_remove(move || said.set("remove".into())))
        .child(file_card().name("log.txt").kind("text").bytes(10.0).modified("monday").labels(labels.clone()).variant(FileCardVariant::Row))
        .child(file_card().name("cal.toml").kind("config").labels(labels.clone()).variant(FileCardVariant::Row))
        .child(file_card().name("shot.png").src("asset:/shot.png").labels(labels))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_card_and_its_buttons_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("WAV") && app.shows("TOML") && app.shows("cal.toml") && app.shows("wav audio · 3.0 MB") && app.shows("today"), "{:?}", app.screen().texts());
    app.press("label:open take.wav").unwrap();
    assert!(app.shows("said:open"));
    app.press("label:get take.wav").unwrap();
    assert!(app.shows("said:download"));
    app.press("label:del take.wav").unwrap();
    assert!(app.shows("said:remove"));
}

#[test]
fn what_is_not_given_leaves_nothing() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("text · 10 B · monday"), "a wide row has all of it on one line: {:?}", app.screen().texts());
    assert!(app.shows("config"), "no size, no date, no dot: {:?}", app.screen().texts());
    assert!(!app.shows("PNG"), "a picture takes the extension's place: {:?}", app.screen().texts());
    assert_eq!(app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Image).count(), 1);
}

#[test]
fn a_touch_reaches_one_target_only() {
    let (app, _) = start::<Probe>();
    let at = |label: &str| app.screen().layout(&format!("label:{label}")).unwrap().unwrap().bounds;
    let (open, get) = (at("open log.txt"), at("get log.txt"));
    let slop = (TOUCH_MIN - get.size.width) / 2.0;
    assert!(get.origin.x - slop >= open.origin.x + open.size.width, "{get:?} grows by {slop:?} into {open:?}");
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(file_card().name("a.txt").bytes(f64::INFINITY)).child(file_card().name("b.txt").variant(FileCardVariant::Row))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, _) = start::<Wordless>();
    assert_eq!(app.screen().texts(), ["TXT", "a.txt", "TXT", "b.txt"]);
}

#[component]
fn Alone() -> impl IntoElement {
    let height = signal(0.0_f32);
    view()
        .child(view().on_layout(move |b: &Bounds<Points>| height.set(b.size.height.0)).child(file_card().name("a.txt").kind("text")))
        .child(text(move || format!("tall:{}", height.get())))
}

#[test]
fn a_card_without_a_foot_keeps_its_padding() {
    let app = start_desktop::<Alone>();
    let words = app.screen().layout("text:text").unwrap().unwrap().bounds;
    let bottom = (words.origin.y + words.size.height).0;
    assert!(app.shows(&format!("tall:{}", bottom + 13.0)), "12 pt and the border under {bottom}: {:?}", app.screen().texts());
}
