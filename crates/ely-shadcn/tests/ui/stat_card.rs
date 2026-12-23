//! 0156 StatCard: screen readers hear the reading with a rise or a fall from the sign of the change.

use ely_nsh_shadcn::stat_card;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(stat_card().label("load").value("42%").delta("+4%").up("up {delta}").down("down {delta}").period("vs hour").trend(vec![1.0, 3.0, 2.0]))
        .child(stat_card().label("temp").value("44 C").delta("-2 C").up("up {delta}").down("down {delta}"))
}

#[test]
fn the_sign_picks_rise_or_fall() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("42%") && app.shows("+4%") && app.shows("vs hour"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:load 42% up +4% vs hour").unwrap());
    assert!(app.screen().matches("label:temp 44 C down -2 C").unwrap());
}
