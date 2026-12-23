//! 0030 MultiSelect: rows toggle into chips; a chip's key takes it out.

use ely_nsh_shadcn::multi_select;
use ely_nsh_shadcn::SelectItem;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(
            multi_select()
                .label("channels")
                .items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")])
                .remove("remove {item}")
                .clear("clear channels")
                .on_change(move |v: &Vec<String>| value.set(v.join(","))),
        )
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn rows_toggle_chips_and_a_chip_key_removes() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:channels", "a").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:alpha").unwrap();
    assert!(app.settle());
    app.press("label:beta").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:a,b"), "{:?}", app.screen().texts());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    app.press("label:remove alpha").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b"), "{:?}", app.screen().texts());
    app.press("label:clear channels").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:"), "{:?}", app.screen().texts());
}
