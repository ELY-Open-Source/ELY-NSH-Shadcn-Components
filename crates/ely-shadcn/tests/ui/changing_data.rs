//! Tables, lists and desktop frames whose names, words and filters come and go keep what shows, what is told and what filters in step.

use ely_nsh_shadcn::{KeyboardShortcutHelpVariant, button, dock_layout, editable_table, inspector, json_viewer, kanban, keyboard_shortcut_help, log_viewer, preferences_window, property_grid, stat_card, tabbed_document, tree_table};
use nsh_core::{ViewKind, prelude::*};

use crate::{blanks, reach, start, start_desktop};

/// `list` as shared strings.
fn names<const N: usize>(list: [&'static str; N]) -> Vec<SharedString> {
    list.map(SharedString::from).to_vec()
}

/// A button that turns `on` over.
fn turn(on: Signal<bool>) -> impl IntoElement {
    button().label("turn").on_press(move || on.update(|o| *o = !*o))
}

#[component]
fn Unworded() -> impl IntoElement {
    view()
        .child(tabbed_document().label("files").names(names(["a.toml"])).edited(vec![0]))
        .child(json_viewer().label("json").source(r#"{"a":[1]}"#))
        .child(stat_card().label("load").value("42%").delta("+4%"))
        .child(stat_card().label("temp").value("44 C").delta("-2 C"))
}

#[test]
fn what_lacks_a_phrase_is_named_by_what_it_shows() {
    let (app, _) = start::<Unworded>();
    for said in ["label:a.toml", "label:{ 1 }", "label:load 42% +4%", "label:temp 44 C -2 C"] {
        assert!(app.screen().matches(said).unwrap(), "{said}: {:?}", app.screen().texts());
    }
}

#[component]
fn NamelessColumn() -> impl IntoElement {
    kanban().label("board").columns(names(["A", " "])).cards(names(["x"])).lanes(vec![0]).shift("{column}")
}

#[test]
fn a_card_has_no_nameless_button_towards_a_nameless_column() {
    start::<NamelessColumn>();
}

#[component]
fn Fields() -> impl IntoElement {
    view()
        .child(editable_table().label("t").columns(names(["ch", "gain"])).rows(vec![names(["CH01", "12"])]))
        .child(inspector().label("i").sections(names(["size"])).counts(vec![1]).fields(names(["w"])).values(names(["1"])))
        .child(property_grid().title("p").groups(names(["g"])).members(vec![0]).properties(names(["q"])).values(names(["1"])).placeholder("filter"))
}

#[test]
fn a_finger_has_44_points_of_every_field() {
    let (app, seen) = start::<Fields>();
    let fields: Vec<_> = app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Input).map(|n| n.id).collect();
    assert_eq!(fields.len(), 4);
    for id in fields {
        let tall = reach(&seen.lock().unwrap(), id).height;
        assert!(tall >= px(44.0), "a field takes only {tall:?}");
    }
}

#[component]
fn Shortcuts() -> impl IntoElement {
    let said = signal(String::new());
    let help = keyboard_shortcut_help().groups(names(["view"])).members(vec![0]).actions(names(["Zoom"])).keys(names(["Ctrl+F5"])).labels(names(["shortcuts", "filter", "none", "close help"])).open(true);
    view().child(text(move || format!("said:{}", said.get()))).child(help.on_close(move || said.set("close".into())))
}

#[test]
fn the_dialog_of_shortcuts_has_its_close_button() {
    let (mut app, _) = start::<Shortcuts>();
    app.press("label:close help").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:close"), "{:?}", app.screen().texts());
}

#[component]
fn Unseen() -> impl IntoElement {
    let rows = || vec![names([" ", "900"]), names(["b", "1"])];
    view()
        .child(ely_nsh_shadcn::data_table().label("d").columns(names(["name"])).rows(rows()))
        .child(tree_table().label("t").columns(names(["name"])).rows(rows()))
}

#[test]
fn a_row_whose_words_are_in_no_column_is_left_out() {
    let (app, _) = start::<Unseen>();
    assert!(blanks(&app) == 0 && !app.shows("900"), "{:?}", app.screen().texts());
}

#[component]
fn Lifted() -> impl IntoElement {
    let rows = ["A", "a", " ", "b"].map(|n| names([n])).to_vec();
    view().child(tree_table().label("t").columns(names(["name"])).rows(rows).depths(vec![0, 1, 0, 1])).child(text("foot"))
}

#[test]
fn a_row_lifted_out_of_a_nameless_one_has_its_room() {
    let (mut app, _) = start::<Lifted>();
    app.press("A").unwrap();
    assert!(app.settle(), "the app never settled");
    let box_of = |of: &str| app.screen().layout(of).unwrap().unwrap();
    assert!(!app.shows("a") && app.shows("b") && !box_of("text:b").clipped, "{:?}", app.screen().texts());
}

#[component]
fn NoCategory() -> impl IntoElement {
    preferences_window().labels(names(["settings"])).categories(names([" "])).members(vec![0]).rows(names(["orphan"]))
}

#[test]
fn a_setting_of_a_nameless_category_is_left_out() {
    let (app, _) = start::<NoCategory>();
    assert!(!app.shows("orphan"), "{:?}", app.screen().texts());
}

#[component]
fn BottomOnly() -> impl IntoElement {
    dock_layout().label("dock").panels(names([" ", " ", " ", "logs"])).bodies(names(["", "", "", "events"]))
}

#[test]
fn the_dock_opens_on_a_phone_also_with_nothing_over_it() {
    let (mut app, _) = start::<BottomOnly>();
    app.press("label:logs").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().layout("text:events").unwrap().is_some_and(|l| !l.clipped), "{:?}", app.screen().texts());
}

#[component]
fn NamedLater() -> impl IntoElement {
    let on = signal(false);
    let cards = move || names([if on.get() { "first" } else { " " }, "second"]);
    view().child(turn(on)).child(kanban().label("board").columns(names(["A"])).cards(cards).lanes(vec![0, 0]))
}

#[test]
fn a_card_named_later_stands_at_its_own_place() {
    let (mut app, _) = start::<NamedLater>();
    app.press("turn").unwrap();
    assert!(app.settle(), "the app never settled");
    let top = |of: &str| app.screen().layout(of).unwrap().unwrap().bounds.origin.y;
    assert!(top("text:first") < top("text:second"), "{:?}", app.screen().texts());
}

#[component]
fn ClosedThenNameless() -> impl IntoElement {
    let on = signal(false);
    let said = signal(Vec::<String>::new());
    let files = tabbed_document()
        .label("files")
        .names(move || names(["a", if on.get() { " " } else { "b" }]))
        .labels(names(["close {name}", "new"]))
        .on_select(move |i: &u32| said.update(|s| s.push(format!("select {i}"))))
        .on_new(move || said.update(|s| s.push("new".into())));
    view().child(turn(on)).child(files).child(text(move || format!("said:{}", said.get().join(", "))))
}

#[test]
fn a_closed_file_that_lost_its_name_does_not_come_back() {
    let (mut app, _) = start::<ClosedThenNameless>();
    for at in ["label:b", "label:close b", "turn", "label:new"] {
        app.press(at).unwrap();
        assert!(app.settle(), "{at}: the app never settled");
    }
    assert!(app.shows("said:select 1, select 0, new"), "{:?}", app.screen().texts());
}

#[component]
fn FollowOnly() -> impl IntoElement {
    log_viewer().label("log").lines(names(["INFO: up"])).follow("follow")
}

#[test]
fn a_paused_log_without_a_word_for_it_goes_on_by_the_same_button() {
    let (mut app, _) = start::<FollowOnly>();
    app.press("label:follow").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:follow").unwrap();
}

#[component]
fn Filters() -> impl IntoElement {
    let on = signal(true);
    let word = move || SharedString::from(if on.get() { "filter" } else { " " });
    view()
        .child(turn(on))
        .child(log_viewer().label("log").lines(names(["INFO: line one"])).placeholder(word))
        .child(property_grid().title(move || SharedString::from(if on.get() { "find" } else { " " })).groups(names(["g"])).members(vec![0]).properties(names(["quality"])).values(names(["1"])))
        .child(
            keyboard_shortcut_help()
                .groups(names(["view"]))
                .members(vec![0])
                .actions(names(["Zoom"]))
                .keys(names(["Ctrl+F5"]))
                .labels(move || vec!["shortcuts".into(), SharedString::from(if on.get() { "sought" } else { " " })])
                .variant(KeyboardShortcutHelpVariant::Card),
        )
}

#[test]
fn a_filter_goes_with_its_field() {
    let (mut app, _) = start::<Filters>();
    let all = ["line one", "quality", "Zoom"];
    for field in ["label:filter", "label:find", "label:sought"] {
        app.type_text(field, "zzz").unwrap();
    }
    assert!(app.settle(), "the app never settled");
    assert!(all.iter().all(|t| !app.shows(t)), "{:?}", app.screen().texts());
    for when in ["gone", "back"] {
        app.press("turn").unwrap();
        assert!(app.settle());
        assert!(all.iter().all(|t| app.shows(t)), "{when}: {:?}", app.screen().texts());
    }
}

#[component]
fn TwoOfOneKey() -> impl IntoElement {
    keyboard_shortcut_help().groups(names(["view"])).members(vec![0, 0]).actions(names([" ", "Reload"])).keys(names(["Ctrl+F5", "Ctrl+F5"])).labels(names(["shortcuts", "filter"])).variant(KeyboardShortcutHelpVariant::Card)
}

#[test]
fn a_shortcut_lights_the_row_that_shows() {
    let (mut app, _) = start::<TwoOfOneKey>();
    app.set_environment("linux", |e| e.os = nsh_core::platform::Os::Linux).unwrap();
    app.press_key("tab").unwrap();
    let look = |app: &nsh_testing::Headless| format!("{:?}", app.screen().span_style("text:Reload").unwrap());
    let resting = look(&app);
    app.press_key("ctrl+f5").unwrap();
    assert_ne!(look(&app), resting, "the row is not lit");
}

#[component]
fn LongLevel() -> impl IntoElement {
    view().w(px(320.0)).child(log_viewer().label("log").lines(names(["ABCDEFGHIJKLMNOPQRSTUVWXABCDEFGHIJKLMNOPQRSTUVWX: up"])))
}

#[test]
fn a_long_level_keeps_to_a_phone() {
    let app = start_desktop::<LongLevel>();
    let level = app.screen().layout_nodes().iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text.starts_with("Abcd"))).unwrap().bounds;
    assert!(level.origin.x + level.size.width <= px(320.0), "{level:?}");
}
