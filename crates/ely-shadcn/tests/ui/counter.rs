//! 0086 Counter: past its digits it shows nines and a plus, not a wrong number; screen readers hear the true count; the widest tiles shrink to their column.

use ely_nsh_shadcn::{CounterVariant, Size, counter};
use nsh_core::prelude::*;

use crate::{number_display::drawn, start};

#[component]
fn Probe() -> impl IntoElement {
    let count = signal(12345_u32);
    view()
        .child(counter().label("takes").value(count).places(3))
        .child(counter().label("tiles").value(999).places(3).variant(CounterVariant::Cells))
        .child(counter().label("wide").value(u32::MAX).places(40))
        .child(ely_nsh_shadcn::button().label("reset").on_press(move || count.set(7)))
}

#[test]
fn caps_the_cells() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:takes 12345").unwrap());
    assert_eq!(app.screen().count("text:+"), Ok(2), "only the counts past their digits have a plus");
    app.press("reset").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:takes 7").unwrap());
    assert_eq!(app.screen().count("text:+"), Ok(1));
}

#[component]
fn Column() -> impl IntoElement {
    let room = signal(288.0_f32);
    view()
        .child(view().w(move || px(room.get())).items_start().child(counter().label("wide").value(u32::MAX).places(9).variant(CounterVariant::Cells).size(Size::Large)))
        .child(ely_nsh_shadcn::button().label("widen").on_press(move || room.set(380.0)))
}

#[test]
fn nine_large_tiles_fit_a_small_phone_and_grow_back_where_there_is_room() {
    let (mut app, seen) = start::<Column>();
    let small = drawn(&app, &seen);
    assert_eq!(small.len(), 10, "{small:?}");
    assert!(small.iter().all(|(left, right)| *left >= 0.0 && *right <= 288.5), "{small:?}");
    app.press("widen").unwrap();
    assert!(app.settle(), "the app never settled");
    let whole = drawn(&app, &seen);
    assert!(whole[9].1 > 300.0 && whole[9].1 <= 380.5, "{whole:?}");
}
