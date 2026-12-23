//! 0060 Heading: screen readers hear the title as a heading; the number shows in its cell; a display title keeps its words whole on a phone.

use ely_nsh_shadcn::{HeadingVariant, heading};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(heading().text("routing").index("01"))
        .child(heading().text("Arrival").index("01").variant(HeadingVariant::Display))
        .child(heading().text("Substation 4").index("Power Outage").variant(HeadingVariant::Display))
        .child(heading().text("Interconnector").variant(HeadingVariant::Display))
}

#[test]
fn it_reads_as_a_heading() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("ROUTING") && app.shows("01"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:header[routing]").unwrap());
}

#[test]
fn a_display_number_sits_beside_its_title_until_the_title_would_not_fit() {
    let (app, _) = start::<Probe>();
    let nodes = app.screen().layout_nodes();
    let top = |s: &str| nodes.iter().filter(|n| n.text.as_ref().is_some_and(|t| t.text.text == s)).map(|n| n.bounds.origin.y).last().unwrap_or_else(|| panic!("no {s:?}"));
    assert_eq!(top("ARRIVAL"), top("01"));
    assert!(top("POWER OUTAGE") > top("SUBSTATION 4"), "{} {}", top("POWER OUTAGE").0, top("SUBSTATION 4").0);
}
