//! 0134 SortMenu: the key drops the list; a key and a direction report and rename the key for screen readers.

use ely_nsh_shadcn::{SortMenuEvent, sort_menu};
use nsh_core::prelude::*;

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
fn chooses_key_and_direction() {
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
