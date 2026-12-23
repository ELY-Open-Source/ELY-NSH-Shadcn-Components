//! 0068 Truncate: the button opens and closes a text that is cut, and its word follows; a text that fits has no button; both words are asked for.

use ely_nsh_shadcn::{TruncateProps, truncate};
use nsh_core::{element::TsTypes, prelude::*};

use crate::start;

const LONG: &str = "Environment variables can now be pulled into a local file with one command. The output shows how long each region took to build. Logs can be filtered by status code.";

#[component]
fn Probe() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(truncate().text(LONG).lines(1).more("more").less("less").on_toggle(move |v: &bool| open.set(*v)))
        .child(text(move || format!("open:{}", open.get())))
}

#[test]
fn the_key_opens_and_closes() {
    let (mut app, _) = start::<Probe>();
    let height = |app: &nsh_testing::Headless| app.screen().layout(&format!("text:{LONG} >> nth=0")).unwrap().unwrap().bounds.size.height.0;
    let folded = height(&app);
    assert!(app.shows("more"));
    app.press("label:more").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("open:true") && app.shows("less"), "{:?}", app.screen().texts());
    assert!(height(&app) > folded, "it opened without showing more");
    app.press("label:less").unwrap();
    assert!(app.settle());
    assert!(app.shows("open:false"), "{:?}", app.screen().texts());
    assert_eq!(height(&app), folded);
}

#[component]
fn Fits() -> impl IntoElement {
    let words = signal(SharedString::from("one two three"));
    view()
        .child(truncate().text(words).lines(2).more("more").less("less"))
        .child(ely_nsh_shadcn::button().label("write on").on_press(move || words.set(LONG.into())))
        .child(truncate().text(LONG).lines(0).more("unfold").less("fold"))
}

#[test]
fn the_button_is_there_only_while_text_is_cut() {
    let (mut app, _) = start::<Fits>();
    assert!(!app.shows("more"), "{:?}", app.screen().texts());
    app.press("write on").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("more"), "{:?}", app.screen().texts());
}

#[test]
fn no_lines_read_as_one() {
    let (app, _) = start::<Fits>();
    assert!(app.shows("unfold"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(truncate().text(LONG).more("").less("")).child(truncate().text(LONG).more("unfold").less(""))
}

#[test]
fn a_button_that_would_lose_its_name_is_not_there() {
    let (app, _) = start::<Wordless>();
    assert!(!app.screen().matches("role:button").unwrap(), "{:?}", app.screen().texts());
}

#[test]
fn its_button_cannot_be_left_without_a_name() {
    let spec = <TruncateProps as nsh_core::element::Props>::spec(&mut TsTypes::default());
    let optional: Vec<_> = spec.iter().filter(|p| p.optional).map(|p| p.name).collect();
    assert_eq!(optional, ["lines"]);
}
