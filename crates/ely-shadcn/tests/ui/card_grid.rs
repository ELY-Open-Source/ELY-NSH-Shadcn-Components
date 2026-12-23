//! 0154 CardGrid: a card press reports; masonry keeps every card.

use ely_nsh_shadcn::{CardGridVariant, card_grid};
use nsh_core::prelude::*;

use crate::start;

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
    app.press("label:comp").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(1)"), "{:?}", app.screen().texts());
}
