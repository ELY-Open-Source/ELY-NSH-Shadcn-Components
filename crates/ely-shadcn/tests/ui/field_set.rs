//! 0123 FieldSet: the legend names the group; locked, screen readers hear it disabled, the note shows and a field that gets the focus loses it at once.

use ely_nsh_shadcn::field_set;
use nsh_core::{Command, prelude::*};
use nsh_testing::Headless;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(field_set().legend("midi").note("locked while recording").disabled(true).child(text("channel")))
}

#[test]
fn a_locked_set_says_so() {
    let (app, _) = start::<Probe>();
    assert!(!app.screen().enabled("role:group[midi]").unwrap());
    assert!(app.shows("midi") && app.shows("locked while recording") && app.shows("channel"), "{:?}", app.screen().texts());
}

#[component]
fn Open() -> impl IntoElement {
    view().child(field_set().legend("midi").child(nsh_base::input().label("channel").h(px(44.0))))
}

#[component]
fn Locked() -> impl IntoElement {
    view().child(field_set().legend("midi").disabled(true).child(nsh_base::input().label("channel").h(px(44.0))))
}

#[test]
fn the_keyboard_is_sent_away_from_a_locked_set() {
    let sent_away = |mut app: Headless| {
        app.type_text("label:channel", "4").unwrap();
        assert!(app.settle(), "the app never settled");
        app.screen().commands().iter().any(|(_, command)| matches!(command, Command::Blur))
    };
    assert!(!sent_away(start::<Open>().0));
    assert!(sent_away(start::<Locked>().0));
}
