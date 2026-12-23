//! 0245 FileUpload: the button asks for the picker, an oversize file says so in both looks, a row's button removes the file it stands on.

use ely_nsh_shadcn::{FileUploadVariant, file_upload};
use nsh_core::{EllipsizeMode, prelude::*};

use crate::{start};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

fn labels() -> Vec<SharedString> {
    names("choose,none yet,any file,drop {name},{name} over {limit},{n} files,B | KB | MB | GB")
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(file_upload().label("stems").files(names("a.wav,big.bin")).sizes(vec![2048.0, 30_000_000.0]).limit(25_000_000.0).labels(labels()).on_choose(move || said.set("choose".into())).on_remove(move |i: &u32| said.set(format!("remove {i}"))))
        .child(file_upload().label("one").labels(labels()).variant(FileUploadVariant::Compact).on_choose(move || said.set("choose compact".into())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_button_asks_and_a_row_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2.0 KB") && app.shows("2 files") && app.shows("big.bin over 23.8 MB") && app.shows("none yet"), "{:?}", app.screen().texts());
    app.press("text:choose >> nth=0").unwrap();
    assert!(app.shows("said:choose"));
    app.press("text:choose >> nth=1").unwrap();
    assert!(app.shows("said:choose compact"));
    app.press("label:drop big.bin").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:remove 1"), "{:?}", app.screen().texts());
}

#[component]
fn Editing() -> impl IntoElement {
    let files = signal(names("a.csv,b.csv,b.csv,c.csv"));
    view().child(file_upload().label("in").files(files).labels(labels()).on_remove(move |i: &u32| files.update(|f| drop(f.remove(*i as usize))))).child(text(move || format!("left:{}", files.with(|f| f.join(" ")))))
}

#[test]
fn removing_goes_by_the_row_as_it_stands() {
    let (mut app, _) = start::<Editing>();
    app.press("label:drop a.csv").unwrap();
    app.press("label:drop c.csv").unwrap();
    app.press("label:drop b.csv >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("left:b.csv") && !app.shows("0 B"), "a file without a size shows none: {:?}", app.screen().texts());
}

#[component]
fn Compact() -> impl IntoElement {
    view()
        .child(file_upload().label("one").files(names("only.csv")).labels(labels()).variant(FileUploadVariant::Compact))
        .child(file_upload().label("two").files(names("a.csv,big.zip")).sizes(vec![10.0, 2_000_000.0]).limit(1_048_576.0).labels(labels()).variant(FileUploadVariant::Compact))
}

#[test]
fn the_compact_field_names_the_choice_and_its_faults() {
    let (app, _) = start::<Compact>();
    assert!(app.shows("only.csv") && app.shows("2 files") && app.shows("big.zip over 1.0 MB"), "{:?}", app.screen().texts());
}

#[test]
fn long_names_are_cut_in_the_middle() {
    let (app, _) = start::<Probe>();
    let name = app.screen().layout_nodes().into_iter().find_map(|n| n.text.filter(|t| t.text.text == "big.bin")).unwrap();
    assert_eq!((name.text.max_lines, name.text.ellipsize), (1, EllipsizeMode::Middle));
}

#[component]
fn Braces() -> impl IntoElement {
    view().child(file_upload().label("in").files(names("{limit}.csv,b.csv")).sizes(vec![30_000_000.0, f64::INFINITY]).limit(25_000_000.0).labels(labels()))
}

#[test]
fn a_name_like_a_placeholder_stays_as_it_is() {
    let (app, _) = start::<Braces>();
    assert!(app.shows("{limit}.csv over 23.8 MB"), "{:?}", app.screen().texts());
    assert!(!app.screen().texts().iter().any(|t| t.contains("inf")), "no size is infinite: {:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    let over = || file_upload().sizes(vec![9.0]).limit(1.0);
    view().child(over().label("a").files(names("a.csv"))).child(over().label("b").files(names("b.csv")).variant(FileUploadVariant::Compact))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, _) = start::<Wordless>();
    assert_eq!(app.screen().texts(), ["a", "a.csv", "b", "b.csv"]);
    assert_eq!(app.screen().count("role:alert"), Ok(0), "an alert without words says nothing");
}
