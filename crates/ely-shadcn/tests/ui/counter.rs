//! 0086 Counter: the cells hold all nines above their reach; screen readers hear the true count.

use ely_nsh_shadcn::counter;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(counter().label("takes").value(12345).places(3))
}

#[test]
fn caps_the_cells() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:takes 12345").unwrap());
}
