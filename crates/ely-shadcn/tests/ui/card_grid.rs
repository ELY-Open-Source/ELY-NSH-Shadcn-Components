//! 0154 CardGrid: a card press reports and chooses; masonry keeps every card and packs the shortest column first.

use ely_nsh_shadcn::{CardGridVariant, card_grid};
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(card_grid().label("modules").titles(vec!["eq".into(), "comp".into(), "gate".into()]).meta(vec!["4 band".into()]).on_select(move |i: &u32| picked.set(Some(*i))))
        .child(card_grid().label("shots").titles(vec!["a long caption that wraps".into(), "short".into()]).variant(CardGridVariant::Masonry))
        .child(text(move || format!("picked:{:?}", picked.get())))
}

#[test]
fn a_press_reports_and_masonry_shows_all() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("short") && app.shows("a long caption that wraps"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:eq 4 band").unwrap());
    app.press("label:comp").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(1)"), "{:?}", app.screen().texts());
    assert!(app.screen().selected("label:comp").unwrap() && !app.screen().selected("label:gate").unwrap());
}

#[component]
fn Packed() -> impl IntoElement {
    let tall = "a caption long enough to wrap over several lines in a narrow column of the grid, and then some more of it";
    view().w(px(440.0)).child(card_grid().label("shots").titles(vec![tall.into(), "b".into(), "c".into(), "d".into()]).variant(CardGridVariant::Masonry))
}

#[test]
fn a_card_goes_under_the_shortest_column() {
    let app = start_desktop::<Packed>();
    let left = |name: &str| app.screen().layout(&format!("label:{name}")).unwrap().unwrap().bounds.origin.x.0;
    assert!(left("b") > 0.0 && left("b") == left("c") && left("c") == left("d"), "b, c and d stand beside the tall card: {} {} {}", left("b"), left("c"), left("d"));
}

#[component]
fn Empty() -> impl IntoElement {
    view().child(card_grid().label("none")).child(card_grid().label("no shots").variant(CardGridVariant::Masonry)).child(text("under"))
}

#[test]
fn no_cards_take_no_room() {
    let (app, _) = start::<Empty>();
    assert!(app.shows("under"), "{:?}", app.screen().texts());
}
