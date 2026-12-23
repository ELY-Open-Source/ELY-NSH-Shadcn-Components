//! 0134 SortMenu: the button drops the menu; a field and a direction report and rename the button for screen readers; the chosen rows are checked.

use ely_nsh_shadcn::{SortMenuEvent, sort_menu};
use nsh_core::{Checked, platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            sort_menu()
                .label("sort")
                .keys(vec!["slot".into(), "name".into()])
                .ascending("up")
                .descending("down")
                .trigger("sort by {name}, {field}")
                .on_change(move |e: &SortMenuEvent| {
                    let SortMenuEvent::Change(k, d) = e;
                    said.set(format!("{k}/{d}"));
                }),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn chooses_field_and_direction() {
    let (mut app, _) = start::<Probe>();
    app.press("label:sort by slot, up").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:name").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:1/false"), "{:?}", app.screen().texts());
    app.press("label:sort by name, up").unwrap();
    assert!(app.settle());
    app.press("label:down").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:1/true"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:sort by name, down").unwrap());
}

#[test]
fn the_chosen_rows_are_checked() {
    let (mut app, _) = start::<Probe>();
    app.press("label:sort by slot, up").unwrap();
    assert!(app.settle());
    let checked = |label: &str| app.screen().accessibility_state(&format!("role:menuitemradio[{label}]")).unwrap().checked;
    assert_eq!(["slot", "name", "up", "down"].map(checked), [Checked::True, Checked::False, Checked::True, Checked::False].map(Some));
}

#[test]
fn the_arrow_keys_walk_the_menu() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:1/false"), "{:?}", app.screen().texts());
}
