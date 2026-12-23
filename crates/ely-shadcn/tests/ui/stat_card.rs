//! 0156 StatCard: screen readers hear the figure with a rise or a fall from the sign of the change.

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

#[component]
fn Edges() -> impl IntoElement {
    view()
        .child(stat_card().label("bare"))
        .child(stat_card().label("minus").value("1").delta("−3").up("up {delta}").down("down {delta}"))
        .child(stat_card().label("flat").value("5").trend(vec![5.0, 5.0, 5.0]))
}

#[test]
fn a_typeset_minus_falls_and_missing_parts_leave_nothing() {
    let (app, _) = start::<Edges>();
    assert!(app.screen().matches("label:bare").unwrap(), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:minus 1 down −3").unwrap(), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:flat 5").unwrap());
}
