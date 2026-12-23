//! 0275 ReactionBar: a press adds or takes back a reaction and the count follows.

use ely_nsh_shadcn::reaction_bar;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            reaction_bar()
                .label("reactions")
                .emojis(vec!["A".into(), "B".into()])
                .counts(vec![4, 2])
                .mine(vec![1])
                .labels(vec!["add".into(), "{emoji}, {n}".into(), "yours".into()])
                .on_toggle(move |e: &ely_nsh_shadcn::ReactionBarEvent| said.set(format!("{e:?}"))),
        )
}

#[test]
fn a_press_toggles_and_counts() {
    let (mut app, _) = start::<Probe>();
    app.press("label:A, 4").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Toggle(0, true)"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:A, 5, yours").unwrap());
    app.press("label:B, 2, yours").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:B, 1").unwrap());
}
