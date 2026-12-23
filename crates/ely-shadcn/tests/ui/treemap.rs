//! 0225 Treemap: names each tile with its value; a name in the list, or the keys, pick a tile and read its share.

use ely_nsh_shadcn::{TreemapVariant, treemap};
use nsh_core::{platform::Os, prelude::*};

use crate::{start, start_desktop};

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
fn a_name_picks_a_tile_and_lets_it_go() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("30 gb") && app.shows("drums") && app.shows("40 gb"), "{:?}", app.screen().texts());
    app.press("label:bass").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(1)") && app.shows("10 gb · 25.0%"), "{:?}", app.screen().texts());
    app.press("label:bass").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:None") && app.shows("40 gb"), "{:?}", app.screen().texts());
}

#[test]
fn the_keys_pick_a_tile() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("home").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Some(0)") && app.shows("30 gb · 75.0%"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    view().child(treemap().label("odd").items(names("a b c")).values(vec![4.0, 0.0, f64::NAN])).child(treemap().label("none"))
}

#[test]
fn a_part_without_a_value_reads_none() {
    let mut app = start_desktop::<Odd>();
    app.press("label:b").unwrap();
    assert!(app.settle());
    assert!(app.shows("0 · 0.0%"), "{:?}", app.screen().texts());
    app.press("label:c").unwrap();
    assert!(app.settle());
    assert!(app.shows("– · 0.0%") && !app.screen().texts().iter().any(|t| t.contains("NaN")), "{:?}", app.screen().texts());
}
