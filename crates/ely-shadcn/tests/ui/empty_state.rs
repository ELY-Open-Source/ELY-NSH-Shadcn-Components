//! 0083 EmptyState: the button reports; what is not given is not there; the inline look fits a phone.

use ely_nsh_shadcn::{EmptyStateVariant, IconGlyph, empty_state};
use std::time::SystemTime;

use nsh_core::{prelude::*, time::Clock};

use crate::{COLUMN, LONG_LABEL, past_column, start_desktop, start_on};

#[component]
fn Probe() -> impl IntoElement {
    let armed = signal(false);
    view().child(empty_state().title("no takes").body("arm a channel").action("arm").on_action(move || armed.set(true))).child(text(move || format!("armed:{}", armed.get())))
}

#[test]
fn key_reports() {
    let (mut app, _) = start_on::<Probe>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.press("arm").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("armed:true"), "{:?}", app.screen().texts());
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(empty_state().title("no domains").glyph(IconGlyph::Globe)).child(
        empty_state().title("no files").body("files that were uploaded with a deployment show up here").variant(EmptyStateVariant::Inline),
    )
}

#[test]
fn what_is_not_given_is_not_there() {
    let (app, _) = start_on::<Bare>(Clock::manual(SystemTime::UNIX_EPOCH));
    assert_eq!(app.screen().texts().len(), 3, "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("role:button"), Ok(0));
}

#[component]
fn Column() -> impl IntoElement {
    view().w(COLUMN).child(empty_state().title(LONG_LABEL).body(LONG_LABEL)).child(view().flex_row().child(empty_state().title(LONG_LABEL).body(LONG_LABEL))).child(view().flex_row().child(empty_state().title(LONG_LABEL).variant(EmptyStateVariant::Inline)))
}

#[test]
fn a_long_label_stays_in_its_column() {
    let app = start_desktop::<Column>();
    assert_eq!(past_column(&app), [""; 0]);
}
