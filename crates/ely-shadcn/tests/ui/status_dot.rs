//! 0075 StatusDot: screen readers hear the state word; each state has a shape of its own.

use ely_nsh_shadcn::{StatusDotVariant, status_dot};
use std::time::SystemTime;

use nsh_core::{prelude::*, time::Clock};

use crate::{COLUMN, LONG_LABEL, past_column, start_desktop, start_on};

#[component]
fn Probe() -> impl IntoElement {
    view().child(status_dot().label("busy").variant(StatusDotVariant::Busy))
}

#[test]
fn reads_the_state() {
    let (app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert!(app.screen().matches("label:busy").unwrap());
    assert!(app.shows("busy"), "{:?}", app.screen().texts());
}

#[component]
fn States() -> impl IntoElement {
    use StatusDotVariant::{Busy, Idle, Offline, Online};
    view().children([Online, Idle, Busy, Offline].map(|state| status_dot().label(format!("{state:?}")).variant(state)))
}

#[test]
fn no_two_states_differ_by_color_alone() {
    let (app, _) = start_on::<States>(Clock::manual(SystemTime::UNIX_EPOCH));
    let nodes = app.screen().layout_nodes();
    let shape = |state: &str| {
        let root = app.screen().id(&format!("label:{state}")).unwrap();
        let dot = nodes.iter().find(|n| n.parent == root && n.text.is_none()).unwrap().id;
        let inside: Vec<_> = nodes.iter().filter(|n| n.parent == dot).map(|n| (n.bounds.size.width.0 as u32, n.bounds.size.height.0 as u32)).collect();
        let look = app.screen().view_style(&format!("view:{dot}")).unwrap().unwrap();
        (look.background_color.is_some(), look.border_widths[0].0 as u32, inside)
    };
    let shapes = ["Online", "Idle", "Busy", "Offline"].map(shape);
    for (i, one) in shapes.iter().enumerate() {
        assert!(shapes[i + 1..].iter().all(|other| other != one), "{shapes:?}");
    }
}

#[component]
fn Column() -> impl IntoElement {
    view().w(COLUMN).child(status_dot().label(LONG_LABEL).variant(StatusDotVariant::Busy)).child(view().flex_row().child(status_dot().label(LONG_LABEL).variant(StatusDotVariant::Busy)))
}

#[test]
fn a_long_label_stays_in_its_column() {
    let app = start_desktop::<Column>();
    assert_eq!(past_column(&app), [""; 0]);
}
