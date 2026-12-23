//! 0089 AvatarGroup: past the most it counts the rest; screen readers hear the shown names and the count.

use ely_nsh_shadcn::avatar_group;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let names: Vec<SharedString> = vec!["ada lin".into(), "bo chen".into(), "cy dee".into(), "di eve".into()];
    view().child(avatar_group().names(names).max(2).label("ops").overflow("+{n}").more("{n} more"))
}

#[test]
fn counts_the_rest() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("+2") && app.shows("AL") && !app.shows("CD"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:ops: ada lin, bo chen, 2 more").unwrap());
}
