//! 0027 Select: the box opens the list, a row chooses its value, the clear button empties it; the focused row is highlighted.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::select;
use ely_nsh_shadcn::SelectItem;
use nsh_core::{platform::Os, prelude::*, time::Clock};

use crate::{slop, start, start_on};

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(
            select()
                .label("output")
                .items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")])
                .placeholder("pick")
                .clear("clear output")
                .on_change(move |v: &String| value.set(v.clone())),
        )
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_row_chooses_and_the_clear_key_empties() {
    let (mut app, _) = start::<Probe>();
    app.press("label:output").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:beta").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b"), "{:?}", app.screen().texts());
    assert!(app.shows("beta"));
    app.press("label:clear output").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:"), "{:?}", app.screen().texts());
    assert!(app.shows("pick"));
}

#[component]
fn Chosen() -> impl IntoElement {
    view().child(select().label("output").items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")]).value(Some(SharedString::from("b"))))
}

#[test]
fn the_focused_row_is_highlighted_until_the_focus_moves_on() {
    let (mut app, _) = start::<Chosen>();
    app.press("label:output").unwrap();
    assert!(app.settle());
    app.press_key("up").unwrap();
    assert!(app.settle());
    let row = format!("view:{}", app.screen().press_target("label:beta").unwrap().unwrap());
    let resting = app.screen().view_style(&row).unwrap().unwrap().background_color;
    app.press_key("down").unwrap();
    assert!(app.settle());
    assert_ne!(app.screen().view_style(&row).unwrap().unwrap().background_color, resting, "the focused row looks like the others");
    app.press_key("up").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().view_style(&row).unwrap().unwrap().background_color, resting, "a row stays highlighted after the focus left it");
}

#[test]
fn a_box_takes_no_touches_meant_for_what_is_around_it() {
    let (app, seen) = start::<Chosen>();
    assert_eq!(slop(&app, &seen, "label:output"), nsh_core::EdgeInsets::default());
}

#[component]
fn Losing() -> impl IntoElement {
    let (minutes, value) = (signal(0), signal(String::from("none")));
    set_interval(Duration::from_secs(60), move || minutes.update(|n| *n += 1));
    let items = move || match minutes.get() {
        2 => vec![SelectItem::new("a", " "), SelectItem::new("b", "beta")],
        4 => vec![SelectItem::new("b", "beta")],
        _ => vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")],
    };
    view()
        .child(select().label("output").items(Prop::bind(items)).value(Prop::bind(move || (minutes.get() > 0).then(|| SharedString::from("a")))).placeholder("pick").clear("clear output").on_change(move |v: &String| value.set(v.clone())))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn the_clear_button_is_there_just_while_the_box_shows_a_choice_and_delete_does_the_same() {
    for minutes in 1..=5 {
        let (mut app, _) = start_on::<Losing>(Clock::manual(SystemTime::UNIX_EPOCH));
        app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
        for _ in 0..minutes {
            app.run_for(Duration::from_secs(60)).unwrap();
            assert!(app.settle());
        }
        let shown = app.shows("alpha");
        assert_eq!(shown, minutes % 2 == 1, "{:?}", app.screen().texts());
        assert_eq!(app.screen().count("label:clear output").unwrap(), usize::from(shown), "after {minutes} minutes: {:?}", app.screen().texts());
        app.press_key("tab").unwrap();
        app.press_key("delete").unwrap();
        assert!(app.settle());
        assert_eq!(app.shows("value:"), shown, "after {minutes} minutes: {:?}", app.screen().texts());
        assert!(app.shows("pick"));
    }
}
