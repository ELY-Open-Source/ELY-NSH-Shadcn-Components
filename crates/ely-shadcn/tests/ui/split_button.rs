//! 0005 SplitButton: the main part presses; the chevron opens a menu whose items report their index; both parts take 44 pt touches.

use ely_nsh_shadcn::{Size, split_button};
use nsh_core::prelude::*;

use crate::{start, touch_target};

#[component]
fn Probe() -> impl IntoElement {
    let last = signal(String::from("none"));
    view()
        .child(
            split_button()
                .label("save")
                .more("save options")
                .items(vec!["save as".into(), "export".into()])
                .on_press(move || last.set("press".into()))
                .on_select(move |i: &u32| last.set(format!("select {i}"))),
        )
        .child(split_button().label("i").more("i options").items(vec!["x".into()]).size(Size::Small))
        .child(text(move || format!("last:{}", last.get())))
}

#[test]
fn the_main_part_presses_and_the_menu_selects() {
    let (mut app, _) = start::<Probe>();
    app.press("save").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("last:press"));
    app.press("label:save options").unwrap();
    assert!(app.settle());
    app.press("label:export").unwrap();
    assert!(app.settle());
    assert!(app.shows("last:select 1"), "{:?}", app.screen().texts());
}

#[test]
fn touch_idiom_grows_both_small_parts_to_44pt() {
    let (app, seen) = start::<Probe>();
    for label in ["i", "label:i options"] {
        let target = touch_target(&app, &seen, label);
        assert!(target.width.0 >= 44.0 && target.height.0 >= 44.0, "{label}: {target:?}");
    }
}
