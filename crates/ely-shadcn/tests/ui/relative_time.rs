//! 0071 RelativeTime: the age picks the template for its unit.

use ely_nsh_shadcn::relative_time;
use nsh_core::{prelude::*, time::unix_ms};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let units: Vec<SharedString> = vec!["now".into(), "{n}s".into(), "{n}m".into(), "{n}h".into(), "{n}d".into()];
    view().child(relative_time().time(unix_ms() - 3.0 * 3_600_000.0).label("synced").units(units))
}

#[test]
fn hours_use_the_hour_template() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("3H"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:synced 3h").unwrap());
}
