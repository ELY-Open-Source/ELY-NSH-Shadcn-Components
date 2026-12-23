//! 0266 NodeEditor: modules come chained; add and delete report the board; two sockets connect; Escape lets go of the module and the cable.

use ely_nsh_shadcn::node_editor;
use nsh_core::{platform::Os, prelude::*};
use nsh_testing::DragOptions;

use crate::{button_wrappers, start};

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            node_editor()
                .label("patch")
                .nodes(vec!["OSC".into(), "VCA".into(), "OUT".into()])
                .ports(vec!["IN".into(), "OUT".into(), "CV".into(), "GATE".into()])
                .labels(vec!["add".into(), "delete".into(), "drag a cable".into(), "zoom".into()])
                .on_change(move |e: &ely_nsh_shadcn::NodeEditorEvent| said.set(format!("{e:?}")))
                .on_connect(move |e: &ely_nsh_shadcn::NodeEditorEvent| said.set(format!("{e:?}"))),
        )
}

#[test]
fn two_sockets_connect() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle(), "the app never settled");
    app.press("label:OSC GATE").unwrap();
    app.press("label:OUT CV").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Change(3, 3)"), "{:?}", app.screen().texts());
}

#[test]
fn add_and_delete_report_the_board() {
    let (mut app, _) = start::<Probe>();
    app.press("label:add").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Change(4, 2)"), "{:?}", app.screen().texts());
    app.press("label:delete").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Change(3, 2)"), "{:?}", app.screen().texts());
}


#[test]
fn the_board_is_no_button_around_its_modules() {
    let (_, seen) = start::<Probe>();
    assert_eq!(button_wrappers(&seen.lock().unwrap()), []);
}

#[test]
fn tab_goes_from_the_tools_to_a_module_and_escape_lets_it_go() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in ["zoom", "add", "OSC"] {
        assert!(!app.screen().enabled("label:delete").unwrap());
        app.press_key("tab").unwrap();
    }
    assert!(app.screen().enabled("label:delete").unwrap());
    app.press_key("escape").unwrap();
    assert!(!app.screen().enabled("label:delete").unwrap());
}

#[test]
fn escape_cancels_a_dragged_cable() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    let place = |app: &nsh_testing::Headless, label: &str| app.screen().layout(label).unwrap().unwrap().bounds;
    let (from, to) = (place(&app, "label:OSC GATE"), place(&app, "label:OUT CV"));
    let by = point(to.origin.x - from.origin.x - from.size.width / 2.0, to.center().y - from.center().y);
    app.drag_and_hold("label:OSC GATE", by, DragOptions::default()).unwrap();
    app.press_key("escape").unwrap();
    app.drop_held().unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().texts().contains(&"said:"), "{:?}", app.screen().texts());
}

#[test]
fn escape_lets_go_of_an_armed_cable() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press("label:OSC GATE").unwrap();
    app.press_key("escape").unwrap();
    app.press("label:OUT CV").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().texts().contains(&"said:"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    ely_nsh_shadcn::node_editor().label("graph").nodes(vec!["Osc".into(), "Out".into()])
}

#[test]
fn without_words_no_control_is_unnamed() {
    crate::start::<Wordless>();
}
