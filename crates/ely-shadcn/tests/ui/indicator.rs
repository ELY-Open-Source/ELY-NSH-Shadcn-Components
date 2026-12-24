//! 0084 Indicator: past the most the mark shows a plus; screen readers hear the count, with words for it or without; the mark keeps its last count while it goes.

use ely_nsh_shadcn::{IndicatorVariant, indicator};
use nsh_core::prelude::*;

use crate::{COLUMN, LONG_LABEL, past_column, start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    view().child(indicator().label("alerts").count(120).announce("{n} unread"))
}

#[test]
fn caps_the_mark() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("99+"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:alerts 120 unread").unwrap());
}

#[component]
fn Read() -> impl IntoElement {
    let unread = signal(5_u32);
    view().child(indicator().label("inbox").count(unread).announce("{n} unread").on_press(move || unread.set(0)))
}

#[test]
fn reading_all_takes_the_mark_away_without_showing_a_zero() {
    let (mut app, _) = start::<Read>();
    assert!(app.shows("5"), "{:?}", app.screen().texts());
    app.press("label:inbox 5 unread").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:inbox 0 unread").unwrap());
    assert!(!app.shows("0"), "{:?}", app.screen().texts());
}

#[component]
fn Unannounced() -> impl IntoElement {
    let left = signal(2_u32);
    view()
        .child(indicator().label("inbox").count(left).on_press(move || left.set(left.get_untracked() - 1)))
        .child(indicator().label("alerts").count(120).variant(IndicatorVariant::Dot))
        .child(indicator().label("team").variant(IndicatorVariant::Dot))
        .child(indicator().label("blank").count(3).announce(" "))
}

#[test]
fn without_words_for_it_the_count_itself_follows_the_label() {
    let (mut app, _) = start::<Unannounced>();
    for name in ["inbox 2", "alerts 120", "team", "blank 3"] {
        assert!(app.screen().matches(&format!("role:button[{name}]")).unwrap(), "{name}: {:?}", app.screen().accessibility(None));
    }
    for name in ["inbox 1", "inbox"] {
        app.press("label:/^inbox/").unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.screen().matches(&format!("role:button[{name}]")).unwrap(), "{name}: {:?}", app.screen().accessibility(None));
    }
}

#[component]
fn Column() -> impl IntoElement {
    view().w(COLUMN).child(indicator().label(LONG_LABEL)).child(view().flex_row().child(indicator().label(LONG_LABEL)))
}

#[test]
fn a_long_label_stays_in_its_column() {
    let app = start_desktop::<Column>();
    assert_eq!(past_column(&app), [""; 0]);
}

#[component]
fn Nameless() -> impl IntoElement {
    view().child(indicator().label(" ")).child(indicator().label(" ").count(3)).child(indicator().label("").count(3).announce("{n} unread").variant(IndicatorVariant::Dot))
}

#[test]
fn a_button_without_a_label_is_not_there_whatever_it_counts() {
    let app = start_desktop::<Nameless>();
    assert_eq!(app.screen().count("role:button").unwrap(), 0, "{:?}", app.screen().texts());
}
