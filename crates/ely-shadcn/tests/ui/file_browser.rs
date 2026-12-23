//! 0250 FileBrowser: folders enter, files open, the path and the up button climb; the grid button swaps the rows for tiles.

use ely_nsh_shadcn::{FileBrowserVariant, file_browser};
use nsh_core::{Size, prelude::*};

use crate::{blanks, start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

fn labels() -> Vec<SharedString> {
    names("name | size | when | kind,up,as list,as grid,empty,B | KB | MB | GB")
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let rows = vec![names("a.wav,2048,mon,wav audio")];
    view()
        .child(file_browser().label("disk").path(names("root,sub")).folders(names("docs")).rows(rows).labels(labels()).on_enter(move |i: &u32| said.set(format!("enter {i}"))).on_open(move |i: &u32| said.set(format!("open {i}"))).on_navigate(move |d: &u32| said.set(format!("go {d}"))))
        .child(file_browser().label("bare").path(names("root")).labels(labels()).variant(FileBrowserVariant::Grid))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn entries_open_and_the_path_climbs() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.shows("2.0 KB") && !app.shows("WAV") && app.shows("empty"), "{:?}", app.screen().texts());
    assert!(app.shows("2.0 KB · mon · wav audio"), "a phone has the details under the name: {:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_description("label:a.wav").unwrap().as_deref(), Some("2.0 KB · mon · wav audio"));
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

#[test]
fn a_level_of_the_path_reports_and_the_last_does_not() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().enabled("role:link[sub]").unwrap(), "the folder shown is no way to itself");
    app.press("role:link[root] >> nth=0").unwrap();
    assert!(app.shows("said:go 1"), "{:?}", app.screen().texts());
    assert!(!app.screen().enabled("label:up >> nth=1").unwrap(), "there is nothing above the top");
}

#[test]
fn the_view_in_use_is_checked() {
    let (mut app, _) = start::<Probe>();
    let checked = |app: &nsh_testing::Headless, view: &str| app.screen().accessibility_state(&format!("role:radio[{view}] >> nth=0")).unwrap().checked;
    assert_eq!(checked(&app, "as list"), Some(nsh_core::Checked::True));
    app.press("label:as grid >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(checked(&app, "as list"), Some(nsh_core::Checked::False));
    assert_eq!(checked(&app, "as grid"), Some(nsh_core::Checked::True));
}

#[component]
fn Short() -> impl IntoElement {
    view().w(px(700.0)).child(file_browser().label("disk").path(names("root")).rows(vec![names("b.txt"), names("c.txt,many")]).labels(labels()))
}

#[test]
fn missing_cells_stay_empty() {
    let mut app = start_desktop::<Short>();
    app.set_viewport(Size::new(px(900.0), px(844.0))).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("b.txt") && app.shows("c.txt") && app.shows("when"), "{:?}", app.screen().texts());
    assert!(!app.shows("0 B"), "{:?}", app.screen().texts());
}

#[component]
fn Tiles() -> impl IntoElement {
    let browser = move || file_browser().path(names("root")).folders(names("a,b,c")).rows(vec![names("d.txt,inf"), names("e.txt"), vec![]]).labels(labels());
    view().child(browser().label("tiles").variant(FileBrowserVariant::Grid)).child(browser().label("rows"))
}

#[test]
fn tiles_are_the_cells_of_a_grid_and_rows_a_list() {
    let (app, _) = start::<Tiles>();
    assert!(app.screen().matches("role:grid[tiles] >> role:row >> role:cell >> role:button[a]").unwrap());
    assert_eq!((app.screen().count("role:row"), app.screen().count("role:cell")), (Ok(3), Ok(5)), "five entries, two to a row on a phone");
    assert!(app.screen().matches("role:list[rows] >> role:button[a]").unwrap());
    assert_eq!(app.screen().count("role:grid"), Ok(1));
}

#[component]
fn Wordless() -> impl IntoElement {
    let browser = move || file_browser().path(names("root,,sub")).folders(names("a")).rows(vec![names("b.txt,2048"), vec![]]);
    view().child(browser().label("rows")).child(browser().label("tiles").variant(FileBrowserVariant::Grid))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, _) = start::<Wordless>();
    assert_eq!(app.screen().count("role:radio"), Ok(0), "views without names cannot be told apart");
    assert_eq!(app.screen().count("role:link"), Ok(4), "a folder of the path without a name is no way to it");
    assert_eq!(blanks(&app), 0, "a text that is not given leaves no blank line");
}

#[component]
fn Headless() -> impl IntoElement {
    view().w(px(700.0)).child(file_browser().label("disk").folders(names("a"))).child(file_browser().label("none"))
}

#[test]
fn columns_without_names_have_no_head() {
    let mut app = start_desktop::<Headless>();
    app.set_viewport(Size::new(px(900.0), px(844.0))).unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().texts().iter().filter(|t| t.is_empty()).count(), 0, "a column without a name or a cell is not there: {:?}", app.screen().texts());
}
