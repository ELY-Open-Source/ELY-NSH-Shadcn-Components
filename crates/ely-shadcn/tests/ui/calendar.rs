//! 0199 Calendar: a press picks a day; a range takes two presses, a band between its ends; the picked day looks picked under the pointer; the header opens the months.

use ely_nsh_shadcn::{CalendarVariant, calendar};
use nsh_core::prelude::*;
use nsh_testing::Headless;

use crate::{start, start_desktop};

fn names(words: &str) -> Vec<SharedString> {
    words.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

const MONTHS: &str = "ja fe ma ap my jn jl au se oc no de";

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(calendar().label("bookings").value("2026-12-09").controls(names("back on")).weekdays(names("su mo tu we th fr sa")).months(names(MONTHS)).on_change(move |v: &String| said.set(format!("one {v}"))))
        .child(text(move || format!("said:{}", said.get())))
}

/// The fill of the box around the number of `day`, and of the cell it stands in.
fn fills(app: &Headless, day: &str) -> (Option<u32>, Option<u32>) {
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let number = nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == day)).unwrap();
    let up = |id| nodes.iter().find(|n| n.id == id).unwrap().parent;
    let face = up(number.parent);
    let fill = |id: nsh_core::NodeId| screen.view_style(&format!("view:{id}")).unwrap().and_then(|s| s.background_color);
    let cell = screen.press_target(&format!("text:{day}")).unwrap().unwrap();
    (fill(face), fill(cell))
}

#[test]
fn a_press_picks_a_day_and_the_header_turns_and_opens() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("de") && app.shows("su"), "{:?}", app.screen().texts());
    app.press("label:on").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("ja"), "{:?}", app.screen().texts());
    app.press("label:back").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:15").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:one 2026-12-15"), "{:?}", app.screen().texts());
    app.press("text:de").unwrap();
    assert!(app.settle());
    app.press("text:fe").unwrap();
    assert!(app.settle());
    assert!(app.shows("28") && !app.shows("ja"), "the months stay open after a pick: {:?}", app.screen().texts());
}

#[component]
fn Window() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(calendar().label("window").value("2026-12-15/2026-12-18").weekdays(names("su mo tu we th fr sa")).months(names(MONTHS)).variant(CalendarVariant::Ghost).on_change(move |v: &String| said.set(v.clone())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_range_ends_on_the_second_press() {
    let (mut app, _) = start::<Window>();
    app.press("text:10").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
    app.press("text:12").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:2026-12-10/2026-12-12"), "{:?}", app.screen().texts());
}

#[test]
fn a_band_runs_under_a_range_and_its_ends_are_filled() {
    let app = start_desktop::<Window>();
    let (start, middle, end, off) = (fills(&app, "15"), fills(&app, "16"), fills(&app, "18"), fills(&app, "20"));
    assert_eq!(start.1, middle.1, "the band breaks at the start");
    assert_eq!(end.1, middle.1, "the band breaks at the end");
    assert_eq!(start.0, end.0);
    assert_ne!(start.0, middle.0, "the days between look like the ends");
    assert_ne!(middle.1, off.1, "there is no band");
}

#[test]
fn the_picked_day_looks_picked_under_the_pointer() {
    let mut app = start_desktop::<Probe>();
    let resting = fills(&app, "9").0;
    assert_ne!(resting, fills(&app, "10").0, "the picked day looks like the others");
    app.hover("text:9").unwrap();
    assert!(app.settle());
    assert_eq!(fills(&app, "9").0, resting, "the picked day loses its fill under the pointer, under its light number");
}

#[test]
fn a_day_is_as_large_as_in_shadcn() {
    let app = start_desktop::<Probe>();
    let day = app.screen().press_target("text:15").unwrap().unwrap();
    let frame = app.screen().layout_nodes().iter().find(|n| n.id == day).unwrap().bounds.size;
    assert_eq!((frame.width, frame.height), (px(32.0), px(32.0)));
}

#[component]
fn Ends() -> impl IntoElement {
    let said = signal(String::from("none"));
    let one = move |label: &'static str, value: &'static str, controls: &'static str| calendar().label(label).value(value).controls(names(controls)).on_change(move |v: &String| said.set(v.clone()));
    view().child(one("last", "9999-12-31", "a on")).child(one("first", "0000-01-01", "back b")).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_day_outside_the_iso_years_takes_no_press() {
    let (mut app, _) = start::<Ends>();
    for (turn, day) in [("label:on", "text:15 >> nth=0"), ("label:back", "text:15 >> nth=1")] {
        app.press(turn).unwrap();
        assert!(app.settle());
        let _ = app.press(day);
        assert!(app.settle());
        assert!(app.shows("said:none"), "{turn}: {:?}", app.screen().texts());
    }
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(320.0)).child(calendar().label("narrow").value("2026-12-09").controls(vec![" ".into(), " ".into()]))
}

#[test]
fn a_narrow_phone_has_whole_days_and_named_arrows() {
    start::<Narrow>();
}
