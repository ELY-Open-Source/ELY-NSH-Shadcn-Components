//! 0065 Kbd: each legend shows on its cap; screen readers hear the legends and the action.

use ely_nsh_shadcn::kbd;
use nsh_core::prelude::*;

use crate::{COLUMN, LONG_LABEL, past_column, start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    view().child(kbd().keys(vec!["cmd".into(), "r".into()]).action("reset"))
}

#[test]
fn caps_and_label() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("cmd") && app.shows("r") && app.shows("reset"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:cmd r reset").unwrap());
}

#[component]
fn Column() -> impl IntoElement {
    view().w(COLUMN).child(kbd().keys(vec!["Ctrl".into(), "K".into()]).action(LONG_LABEL)).child(view().flex_row().child(kbd().keys(vec!["Ctrl".into(), "K".into()]).action(LONG_LABEL)))
}

#[test]
fn a_long_label_stays_in_its_column() {
    let app = start_desktop::<Column>();
    assert_eq!(past_column(&app), [""; 0]);
}

#[component]
fn Gaps() -> impl IntoElement {
    view().items_start().child(kbd().keys(vec!["".into(), "K".into(), "".into()])).child(kbd().keys(vec!["K".into()])).child(kbd().keys(vec![]).action("reset"))
}

#[test]
fn a_key_without_a_legend_leaves_no_cap_and_no_gap() {
    let (app, _) = start::<Gaps>();
    assert_eq!(app.screen().texts(), ["K", "K", "reset"]);
    let nodes = app.screen().layout_nodes();
    let left = nodes.iter().filter(|n| n.text.is_some()).map(|n| n.bounds.origin.x.0).collect::<Vec<_>>();
    assert_eq!(left[0], left[1]);
    assert_eq!(left[2], 0.0, "a gap stands before the action");
}
