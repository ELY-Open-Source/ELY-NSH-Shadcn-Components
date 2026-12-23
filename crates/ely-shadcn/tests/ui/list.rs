//! 0146 List: 100 000 items, created only near the screen; a press reports; no items shows the empty text.

use ely_nsh_shadcn::{ListVariant, list};
use nsh_core::prelude::*;

use crate::{Seen, start};

const ITEMS: usize = 100_000;

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(text(move || format!("picked:{:?}", picked.get())))
        .child(list().label("none").empty("nothing here"))
        .child(
            list()
                .label("presets")
                .items((0..ITEMS).map(|i| SharedString::from(format!("preset {i}"))).collect::<Vec<_>>())
                .variant(ListVariant::Index)
                .on_select(move |i: &u32| picked.set(Some(*i))),
        )
}

/// Text views the platforms got.
fn texts(seen: &Seen) -> usize {
    seen.lock().unwrap().iter().filter(|i| matches!(i, nsh_core::MountItem::Create { kind: nsh_core::ViewKind::Text, .. })).count()
}

#[test]
fn only_items_near_the_screen_exist() {
    let (mut app, seen) = start::<Probe>();
    assert!(app.shows("nothing here") && app.shows("000001"), "{:?}", app.screen().texts());
    assert!(texts(&seen) < 200, "{} texts made for {ITEMS} items", texts(&seen));
    app.press("label:preset 2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(2)"), "{:?}", app.screen().texts());
}
