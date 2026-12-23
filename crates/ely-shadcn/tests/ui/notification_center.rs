//! 0191 NotificationCenter: mark-all reports; clear empties the list.

use ely_nsh_shadcn::{notification_center, NotificationCenterVariant};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(notification_center().label("alerts").open("{n} unread").title("inbox").actions(vec!["mark all".into(), "clear".into()]).empty("nothing here").items(vec![vec!["rail fault".into(), "rail dipped".into(), "1m".into()], vec!["stored".into(), "slot 04".into(), "1h".into()]]).variant(NotificationCenterVariant::Inline).on_mark_all(move || said.set("mark".into())).on_clear(move || said.set("clear".into()))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    app.press("MARK ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:mark"), "{:?}", app.screen().texts());
    app.press("CLEAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("nothing here"), "{:?}", app.screen().texts());
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:clear"), "{:?}", app.screen().texts());
}
