//! 0102 Spacer: it takes the room between its neighbours.

use ely_nsh_shadcn::{Size, button, spacer};
use nsh_core::prelude::*;

use crate::{frame, start};

#[component]
fn Probe() -> impl IntoElement {
    view().w(px(300.0)).flex_row().child(button().label("a").size(Size::Small)).child(spacer()).child(button().label("b").size(Size::Small))
}

#[test]
fn pushes_neighbours_apart() {
    let (app, seen) = start::<Probe>();
    let b = frame(&seen, app.screen().press_target("b").unwrap().unwrap());
    assert_eq!(b.origin.x + b.size.width, px(300.0), "{b:?}");
}
