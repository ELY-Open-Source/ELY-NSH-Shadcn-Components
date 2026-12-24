//! 0322 LedBar: the level reads as a percent.

use ely_nsh_shadcn::led_bar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(led_bar().label("bar").value(0.42).readout("{value}%"))
}

#[test]
fn level_is_read_as_percent() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("42%"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:bar 42%").unwrap());
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(200.0)).child(led_bar().label("bar").value(0.5).readout("{value}%").segments(20).variant(ely_nsh_shadcn::LedBarVariant::Dot))
}

#[test]
fn lights_stay_round_where_they_shrink() {
    let (app, _) = start::<Narrow>();
    let nodes = app.screen().layout_nodes();
    let cells: Vec<_> = nodes.iter().filter(|n| nodes.iter().filter(|c| c.parent == n.parent).count() == 20).map(|n| n.id).collect();
    let lights: Vec<_> = nodes.iter().filter(|n| cells.contains(&n.parent)).map(|n| n.bounds.size).collect();
    assert_eq!(lights.len(), 20);
    assert!(lights.iter().all(|s| s.width.0 < 12.0 && (s.width.0 - s.height.0).abs() <= 1.0), "{lights:?}");
}
