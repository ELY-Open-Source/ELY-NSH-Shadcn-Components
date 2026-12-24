//! 0200 DatePicker: the box opens the month; a day sets the value; a range takes two days, and a start alone goes as the calendar closes; the clear button empties it.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{DatePickerVariant, date_picker};
use nsh_core::{platform::Os, prelude::*, time::Clock};

use crate::{closed_controls, short_targets, start, start_desktop, start_on};

fn words() -> Vec<SharedString> {
    ["back", "on", "clear date", "time", "pick a day"].map(SharedString::from).to_vec()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::from("none"));
    view()
        .child(date_picker().label("session").value("2026-12-09").words(words()).on_change(move |v: &String| said.set(v.clone())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_day_sets_the_value() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("2026-12-09"), "{:?}", app.screen().texts());
    app.press("role:combobox").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:2026-12-15").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2026-12-15") && app.shows("2026-12-15"), "{:?}", app.screen().texts());
}

#[test]
fn the_clear_button_empties_it() {
    let (mut app, _) = start::<Probe>();
    app.press("label:clear date").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:") && app.shows("pick a day"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("label:clear date").unwrap(), 0, "an empty box has a clear button");
}

#[test]
fn delete_empties_it() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("delete").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:") && app.shows("pick a day"), "{:?}", app.screen().texts());
}

#[component]
fn Window() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(date_picker().label("window").value("2026-12-01/2026-12-03").variant(DatePickerVariant::Range).on_change(move |v: &String| said.set(v.clone())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_range_takes_two_days() {
    let (mut app, _) = start::<Window>();
    assert!(app.shows("2026-12-01 – 2026-12-03"), "{:?}", app.screen().texts());
    app.press("role:combobox").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:2026-12-10").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:2026-12-12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2026-12-10/2026-12-12"), "{:?}", app.screen().texts());
}

#[test]
fn a_start_without_an_end_goes_as_the_calendar_closes() {
    let mut app = start_desktop::<Window>();
    app.press("role:combobox").unwrap();
    assert!(app.settle());
    app.press("label:2026-12-10").unwrap();
    assert!(app.settle());
    assert!(app.shows("2026-12-10 –"), "{:?}", app.screen().texts());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:") && app.shows("2026-12-01 – 2026-12-03"), "the box shows a range nobody heard of: {:?}", app.screen().texts());
}

#[component]
fn Slot() -> impl IntoElement {
    let months = "ja fe ma ap my jn jl au se oc no de".split(' ').map(|w| SharedString::from(w.to_string())).collect::<Vec<_>>();
    view()
        .child(date_picker().label("slot").value("2026-12-09T09:30").variant(DatePickerVariant::Time))
        .child(date_picker().label("named").value("2026-12-09T09:30").months(months).variant(DatePickerVariant::Time))
        .child(date_picker().label("off").value("2026-12-09").words(words()).disabled(true))
}

#[test]
fn a_time_shows_with_the_date_and_a_disabled_box_has_no_clear_button() {
    let (app, _) = start::<Slot>();
    assert!(app.shows("2026-12-09 09:30") && app.shows("de 9, 2026, 09:30"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("label:clear date").unwrap(), 0);
}

#[component]
fn Unnamed() -> impl IntoElement {
    view().w(px(320.0)).child(date_picker().label("session").value("2026-12-09T09:30").variant(DatePickerVariant::Time))
}

#[test]
fn a_time_without_words_is_named_by_the_box() {
    let (mut app, seen) = start::<Unnamed>();
    app.press("role:combobox").unwrap();
    assert!(app.settle());
    // The engine gives the time field a name and no role.
    let roles: Vec<_> = seen.lock().unwrap().iter().filter_map(|item| match item {
        nsh_core::MountItem::ViewProps { props, .. } if props.accessibility.label.as_deref() == Some("session") => Some(props.accessibility.role),
        _ => None,
    }).collect();
    assert!(roles.contains(&nsh_core::AccessibilityRole::None), "the time field does not take the name of the box: {roles:?}");
    let short = short_targets(&seen.lock().unwrap());
    assert!(short.is_empty(), "{short:?}");
    let closed = closed_controls(&mut app, &seen, "shift+tab");
    assert!(closed.is_empty(), "{closed:?}");
}

#[component]
fn Halted() -> impl IntoElement {
    let minutes = signal(0);
    set_interval(Duration::from_secs(60), move || minutes.update(|n| *n += 1));
    view().child(date_picker().label("window").value("2026-12-01/2026-12-03").variant(DatePickerVariant::Range).disabled(Prop::bind(move || minutes.get() == 1)))
}

#[test]
fn disabling_drops_half_a_range() {
    let (mut app, _) = start_on::<Halted>(Clock::manual(SystemTime::UNIX_EPOCH));
    let whole = app.screen().texts().join("|");
    app.press("role:combobox").unwrap();
    assert!(app.settle());
    app.press("label:2026-12-15").unwrap();
    assert!(app.settle());
    app.run_for(Duration::from_secs(61)).unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().texts().join("|"), whole);
}

#[component]
fn Until() -> impl IntoElement {
    let said = signal(String::from("none"));
    view()
        .child(date_picker().label("window").value("/2026-12-09").words(words()).variant(DatePickerVariant::Range).on_change(move |v: &String| said.set(v.clone())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_range_with_just_an_end_is_emptied_by_the_button_and_by_delete() {
    let clears: [fn(&mut nsh_testing::Headless); 2] = [
        |app| app.press("label:clear date").unwrap(),
        |app| {
            app.press_key("tab").unwrap();
            app.press_key("delete").unwrap();
        },
    ];
    for clear in clears {
        let (mut app, _) = start::<Until>();
        app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
        assert!(app.shows("– 2026-12-09"), "{:?}", app.screen().texts());
        assert_eq!(app.screen().count("label:clear date").unwrap(), 1, "a box with a date has no clear button");
        clear(&mut app);
        assert!(app.settle());
        assert!(app.shows("said:") && app.shows("pick a day"), "{:?}", app.screen().texts());
    }
}

#[test]
fn a_range_with_just_an_end_starts_anew_at_the_day_picked() {
    let (mut app, _) = start::<Until>();
    app.press("role:combobox").unwrap();
    assert!(app.settle());
    for day in ["2026-12-15", "2026-12-17"] {
        app.press(&format!("label:{day}")).unwrap();
        assert!(app.settle());
    }
    assert!(app.shows("said:2026-12-15/2026-12-17"), "{:?}", app.screen().texts());
}
