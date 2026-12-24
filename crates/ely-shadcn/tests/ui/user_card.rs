//! 0282 UserCard: figures read with their names and show whole on a phone; the keys report.

use ely_nsh_shadcn::user_card;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            user_card()
                .name("ada lin")
                .bio("leads the bench")
                .stats(vec!["channels".into(), "reviews".into(), "spent".into()])
                .values(vec!["64".into(), "128".into(), "$12,480.50".into()])
                .labels(vec!["lead".into(), "online".into(), "bench 2".into(), "message".into(), "call".into()])
                .on_message(move || said.set("message".into()))
                .on_call(move || said.set("call".into())),
        )
}

#[test]
fn figures_read_and_keys_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:channels: 64").unwrap());
    app.press("text:message").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:message"), "{:?}", app.screen().texts());
    app.press("text:call").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:call"), "{:?}", app.screen().texts());
}

#[component]
fn Uneven() -> impl IntoElement {
    user_card().name("ada").stats(vec!["channels".into()]).values(vec!["64".into(), "a figure nobody sees because it has no name of its own at all".into()])
}

#[test]
fn a_figure_without_a_name_does_not_shrink_the_others() {
    let (app, _) = start::<Uneven>();
    let shown = app.screen().layout("text:64").unwrap().unwrap().bounds.size.height;
    assert_eq!(shown, ely_nsh_shadcn::tokens::text::H2.line_height);
}
