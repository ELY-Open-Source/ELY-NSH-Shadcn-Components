//! 0225 Treemap: tags each tile with its value; a chip picks a tile and the readout gives its share.

use ely_nsh_shadcn::{TreemapVariant, treemap};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(treemap().label("bank").items(names("drums bass")).values(vec![30.0, 10.0]).unit("gb").on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(treemap().label("free").items(names("a")).values(vec![1.0]).variant(TreemapVariant::Outline))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_chip_picks_a_tile() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("30") && app.shows("DRUMS"), "{:?}", app.screen().texts());
    app.press("label:bass").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(1)") && app.shows("10.0 GB · 25.0%"), "{:?}", app.screen().texts());
}
