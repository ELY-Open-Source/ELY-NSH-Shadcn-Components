//! What a table, a list or a desktop frame remembers of an entry goes with that entry, follows what the user moved, and is worked out from what shows.

use ely_nsh_shadcn::{KeyboardShortcutHelpVariant, PivotTableVariant, PreferencesWindowVariant, WindowControlsVariant, button, data_table, dock_layout, json_viewer, kanban, keyboard_shortcut_help, log_viewer, pivot_table, preferences_window, tabbed_document, timeline, window_controls};
use nsh_core::{Size, platform::Os, prelude::*};
use nsh_testing::Headless;

use crate::{LONG_LABEL, broken_words, past, past_width, start, start_desktop};

const PHONE: Points = Points(320.0);

/// `list` as shared strings.
fn names(list: &[&'static str]) -> Vec<SharedString> {
    list.iter().map(|n| SharedString::from(*n)).collect()
}

/// A button that takes the next of a probe's lists.
fn next(at: Signal<usize>) -> impl IntoElement {
    button().label("next").on_press(move || at.update(|a| *a += 1))
}

/// Presses each of `at` in turn.
fn press(app: &mut Headless, at: &[&str]) {
    for one in at {
        app.press(one).unwrap_or_else(|e| panic!("{one}: {e} in {:?}", app.screen().texts()));
        assert!(app.settle(), "{one}: the app never settled");
    }
}

fn top(app: &Headless, of: &str) -> Points {
    app.screen().layout(of).unwrap().unwrap_or_else(|| panic!("no {of} in {:?}", app.screen().texts())).bounds.origin.y
}

#[component]
fn BlankClose() -> impl IntoElement {
    keyboard_shortcut_help().groups(names(&["view"])).members(vec![0]).actions(names(&["Zoom"])).keys(names(&["Ctrl+F5"])).labels(names(&["shortcuts", "filter", "none", " "])).open(true)
}

#[test]
fn a_dialog_whose_close_word_is_a_space_has_no_close_button() {
    start::<BlankClose>();
}

#[component]
fn OneKey() -> impl IntoElement {
    let help = keyboard_shortcut_help().groups(names(&["view"])).members(vec![7, 0, 0]).actions(names(&["Lost", "Reload", "Renew"])).keys(names(&["Ctrl+F5", "Ctrl+F5", "Ctrl+F5"]));
    help.labels(names(&["shortcuts", "filter", "nothing"])).variant(KeyboardShortcutHelpVariant::Card)
}

#[test]
fn a_shortcut_lights_the_first_of_the_rows_that_show() {
    let (mut app, _) = start::<OneKey>();
    app.set_environment("linux", |e| e.os = Os::Linux).unwrap();
    app.press_key("tab").unwrap();
    let look = |app: &Headless, of: &str| format!("{:?}", app.screen().span_style(of).unwrap());
    let resting = look(&app, "text:Reload");
    app.press_key("ctrl+f5").unwrap();
    assert_ne!(look(&app, "text:Reload"), resting, "one of no group takes the key");
    app.type_text("label:filter", "renew").unwrap();
    assert!(app.settle());
    app.press_key("ctrl+f5").unwrap();
    assert_ne!(look(&app, "text:Renew"), resting, "one the filter hides takes the key");
}

#[test]
fn an_action_of_no_group_does_not_count_as_found() {
    let (mut app, _) = start::<OneKey>();
    app.type_text("label:filter", "lost").unwrap();
    assert!(app.settle());
    assert!(app.shows("nothing"), "{:?}", app.screen().texts());
}

const SHORTENED: &[&[&str]] = &[&["A", "B"], &["A", " "], &["A"], &["A", "C"]];
const REPLACED: &[&[&str]] = &[&["A", "B"], &["A", " "], &["A", "C"]];

/// A dock and a row of files, both of the list of `steps` the button is at.
fn both(steps: &'static [&'static [&'static str]]) -> View {
    let at = signal(0_usize);
    let list = move || names(steps[at.get()]);
    view()
        .child(next(at))
        .child(dock_layout().label("dock").panels(list).labels(names(&["dock off {panel}"])))
        .child(tabbed_document().label("files").names(list).labels(names(&["file off {name}"])))
}

#[component]
fn Shortened() -> impl IntoElement {
    both(SHORTENED)
}

#[component]
fn Replaced() -> impl IntoElement {
    both(REPLACED)
}

#[test]
fn one_that_takes_the_place_of_a_closed_one_opens() {
    for (mut app, steps) in [(start::<Shortened>().0, SHORTENED), (start::<Replaced>().0, REPLACED)] {
        press(&mut app, &["label:dock off B", "text:B", "label:file off B"]);
        assert_eq!(app.screen().count("text:B").unwrap(), 0, "{:?}", app.screen().texts());
        press(&mut app, &["next"].repeat(steps.len() - 1));
        assert_eq!(app.screen().count("text:C").unwrap(), 2, "{:?}", app.screen().texts());
    }
}

#[component]
fn Dragged() -> impl IntoElement {
    dock_layout().label("dock").panels(names(&["A", "B", " ", "logs"])).bodies(names(&["first", "second", "", "events"])).labels(names(&["close {panel}"]))
}

#[test]
fn a_panel_dragged_to_the_dock_opens_from_there_on_a_phone() {
    let mut app = start_desktop::<Dragged>();
    app.set_viewport(Size { width: px(900.0), height: px(844.0) }).unwrap();
    assert!(app.settle());
    let middle = |app: &Headless, of: &str| {
        let b = app.screen().layout(of).unwrap().unwrap().bounds;
        Point::new(b.origin.x + b.size.width / 2.0, b.origin.y + b.size.height / 2.0)
    };
    let by = middle(&app, "text:events") - middle(&app, "text:A");
    app.drag("text:A", Point::new(by.x, by.y), Default::default()).unwrap();
    assert!(app.settle());
    press(&mut app, &["label:close logs"]);
    app.set_viewport(Size { width: px(390.0), height: px(844.0) }).unwrap();
    assert!(app.settle());
    let shows = |app: &Headless| app.screen().layout("text:first").unwrap().is_some_and(|l| !l.clipped);
    assert!(!shows(&app), "the dragged panel is still in the center: {:?}", app.screen().texts());
    press(&mut app, &["label:A"]);
    assert!(shows(&app), "{:?}", app.screen().texts());
}

const EVENTS: &[&str] = &["A", "B", "C", "D"];

#[component]
fn Vanishing() -> impl IntoElement {
    let gone = signal(Vec::<usize>::new());
    let picked = signal(Vec::<u32>::new());
    let events = move || EVENTS.iter().enumerate().map(|(i, e)| if gone.with(|g| g.contains(&i)) { " ".into() } else { SharedString::from(*e) }).collect::<Vec<_>>();
    let take = move |label: &'static str, which: &'static [usize]| button().label(label).on_press(move || gone.set(which.to_vec()));
    view()
        .child(timeline().label("t").events(events).on_select(move |i: &u32| picked.update(|p| p.push(*i))))
        .child(take("no A", &[0]))
        .child(take("no BC", &[1, 2]))
        .child(take("no B", &[1]))
        .child(take("no D", &[3]))
        .child(take("no one", &[0, 1, 2, 3]))
        .child(text(move || format!("picked:{:?}", picked.get())))
}

#[test]
fn the_arrow_keys_go_on_from_where_a_vanished_event_was() {
    for (open, take, key, picked) in [
        ("B", "no B", "down", "[1, 2]"),
        ("B", "no B", "up", "[1, 0]"),
        ("B", "no BC", "down", "[1, 3]"),
        ("C", "no BC", "up", "[2, 0]"),
        ("A", "no A", "down", "[0, 1]"),
        ("A", "no A", "up", "[0]"),
        ("D", "no D", "up", "[3, 2]"),
        ("D", "no D", "down", "[3]"),
        ("B", "no one", "down", "[1]"),
    ] {
        let (mut app, _) = start::<Vanishing>();
        app.set_environment("linux", |e| e.os = Os::Linux).unwrap();
        press(&mut app, &[&format!("label:{open}"), take]);
        app.press_keys(&["tab", key]).unwrap();
        assert!(app.settle());
        // With no event left the first Tab stop is a button, which takes no arrows.
        assert!(app.shows(&format!("picked:{picked}")), "{open}, {take}, {key}: {:?}", app.screen().texts());
    }
}

#[component]
fn OneWord() -> impl IntoElement {
    let said = signal(Vec::<String>::new());
    let bar = move |max: &'static str, back: &'static str, variant| window_controls().labels(names(&["min", max, back, "close"])).variant(variant).on_maximize(move |on: &bool| said.update(|s| s.push(on.to_string())));
    view()
        .child(bar("wide", " ", WindowControlsVariant::Windows))
        .child(bar(" ", "tall", WindowControlsVariant::Mac))
        .child(text(move || format!("said:{}", said.get().join(" "))))
}

#[test]
fn a_window_goes_back_by_the_one_word_given() {
    let (mut app, _) = start::<OneWord>();
    press(&mut app, &["label:wide", "label:wide", "label:tall", "label:tall"]);
    assert!(app.shows("said:true false true false"), "{:?}", app.screen().texts());
}

#[component]
fn Logs() -> impl IntoElement {
    let log = |line: &'static str| log_viewer().label("log").lines(names(&[line]));
    view()
        .w(PHONE)
        .child(log("INFO: up").follow("WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW"))
        .child(log("2026-12-23T14:02:05.123456789+08:00 WARN: up"))
        .child(log("2026-12-23T14:02:05.123456789+08:00 ABCDEFGHIJKLMNOPQRSTUVWXABCDEFGHIJKLMNOPQRSTUVWX: up"))
}

#[test]
fn a_long_word_time_or_level_keeps_to_a_phone() {
    let app = start_desktop::<Logs>();
    let past = past(&app, PHONE);
    assert!(past.is_empty(), "{past:?}");
    let cut = broken_words(&app);
    assert!(!cut.iter().any(|w| w.contains("Warn")), "{cut:?}");
}

#[component]
fn Sorted() -> impl IntoElement {
    let at = signal(0_usize);
    let titles = move |lists: &'static [&'static [&'static str]]| move || names(lists[at.get().min(lists.len() - 1)]);
    let rows = || vec![names(&["x", "b"]), names(&["y", "a"])];
    let sums = || vec![vec![1.0, 1.0], vec![2.0, 2.0]];
    view()
        .child(next(at))
        .child(data_table().label("blanked").columns(titles(&[&["n", "k1"], &["n", " "], &["n", "k1"]])).rows(rows()))
        .child(data_table().label("cut").columns(titles(&[&["n2", "k2"], &["n2"], &["n2", "k2"]])).rows(vec![names(&["x2", "b"]), names(&["y2", "a"])]))
        .child(pivot_table().label("p").rows(names(&["low", "high"])).columns(titles(&[&["q", "k3"], &["q", " "], &["q", "k3"]])).values(sums()))
        .child(pivot_table().label("s").rows(names(&["low2", "high2"])).columns(names(&["q2", "r2"])).values(sums()).total(move || SharedString::from(if at.get() == 1 { " " } else { "k4" })))
}

#[test]
fn a_sort_goes_with_the_title_that_takes_it_back() {
    let (mut app, _) = start::<Sorted>();
    let pairs = [("text:x", "text:y"), ("text:x2", "text:y2"), ("text:low", "text:high"), ("text:low2", "text:high2")];
    press(&mut app, &["text:k1", "text:k2", "text:k3", "text:k4"]);
    for (first, second) in pairs {
        assert!(top(&app, first) > top(&app, second), "{first} is not sorted after {second}");
    }
    for when in ["gone", "back"] {
        press(&mut app, &["next"]);
        for (first, second) in pairs {
            assert!(top(&app, first) < top(&app, second), "{when}: {first} is still sorted after {second}");
        }
    }
}

fn heat(values: Vec<Vec<f64>>) -> View {
    view().child(pivot_table().label("p").rows(names(&["r"])).columns(names(&["c"])).values(values).variant(PivotTableVariant::Heat))
}

#[component]
fn Shown() -> impl IntoElement {
    heat(vec![vec![5.0]])
}

#[component]
fn WithMore() -> impl IntoElement {
    heat(vec![vec![5.0, 10000.125], vec![7000.5]])
}

#[test]
fn numbers_in_no_column_or_row_change_nothing() {
    let drawn = |seen: crate::Seen| seen.lock().unwrap().iter().map(|i| format!("{i:?}")).collect::<Vec<_>>();
    assert_eq!(drawn(start::<Shown>().1), drawn(start::<WithMore>().1));
}

#[component]
fn Stuck() -> impl IntoElement {
    let board = |card: &'static str, columns: &[&'static str], shift: &'static str| kanban().label("board").columns(names(columns)).cards(names(&[card])).lanes(vec![0]).shift(shift);
    view().child(board("plain", &["A"], "")).child(board("alone", &["A"], "to {column}")).child(board("nameless", &["A", " "], "{column}"))
}

#[test]
fn a_card_with_nowhere_to_go_has_no_row_for_buttons() {
    let (app, _) = start::<Stuck>();
    let tall = |of: &str| app.screen().layout(of).unwrap().unwrap().bounds.size.height;
    assert_eq!([tall("label:alone"), tall("label:nameless")], [tall("label:plain"); 2]);
}

#[component]
fn Narrow() -> impl IntoElement {
    let source = format!(r#"{{"{LONG_LABEL}":"value"}}"#);
    let settings = preferences_window().labels(names(&["settings", "restore", "close"])).categories(names(&["General", "Privacy"])).members(vec![0]).rows(names(&[LONG_LABEL])).hints(names(&[LONG_LABEL]));
    view().w(PHONE).child(json_viewer().label("json").source(source)).child(settings.variant(PreferencesWindowVariant::Window))
}

#[test]
fn a_long_key_and_a_side_bar_keep_to_a_narrow_window() {
    for app in [start_desktop::<Narrow>(), start::<Narrow>().0] {
        let past = past_width(&app, &[], PHONE);
        assert!(past.is_empty() && app.shows("\"value\""), "{past:?}");
        let value = app.screen().layout("text:\"value\"").unwrap().unwrap().bounds;
        assert!(value.origin.x + value.size.width <= PHONE && value.size.width >= px(44.0), "{value:?}");
    }
}
