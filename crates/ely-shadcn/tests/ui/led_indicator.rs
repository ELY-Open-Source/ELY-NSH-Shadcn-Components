//! 0085 LedIndicator: screen readers hear the legend and the lit state.

use ely_nsh_shadcn::led_indicator;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let lit = signal(false);
    view().child(led_indicator().label("clip").lit(lit).on("on").off("off")).child(ely_nsh_shadcn::button().label("toggle").on_press(move || lit.update(|l| *l = !*l)))
}

#[test]
fn reads_the_state() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:clip off").unwrap());
    app.press("TOGGLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:clip on").unwrap());
}
