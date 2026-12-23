//! 0086 Counter: past its digits it shows nines and a plus, not a wrong number; screen readers hear the true count.

use ely_nsh_shadcn::{CounterVariant, counter};
use nsh_core::prelude::*;

use crate::start;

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
