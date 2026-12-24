//! Clear buttons over a box: a narrow box keeps a finger's room to open it, and the keyboard clears what the button does.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{SelectItem, date_picker, multi_select, select, timezone_picker, tokens::size};
use nsh_core::{prelude::*, time::Clock};

use crate::{start_desktop, start_on};

fn choices() -> Vec<SelectItem> {
    vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")]
}

#[component]
fn Narrow() -> impl IntoElement {
    let words = |at: usize, n: usize| (0..n).map(|i| SharedString::from(if i == at { "clear" } else { " " })).collect::<Vec<_>>();
    let column = || view().w(size::TOUCH_MIN);
    // The values come later: a narrow box cuts them short.
    let late = signal(false);
    set_interval(Duration::from_secs(60), move || late.set(true));
    let one = move |value: &'static str| Prop::bind(move || late.get().then(|| SharedString::from(value)));
    let all = Prop::bind(move || if late.get() { vec![SharedString::from("a")] } else { vec![] });
    let date = Prop::bind(move || SharedString::from(if late.get() { "2026-12-09" } else { "" }));
    view()
        .child(column().child(select().label("s").items(choices()).value(one("a")).clear("clear")))
        .child(column().child(multi_select().label("m").items(choices()).value(all).words(words(1, 4))))
        .child(column().child(timezone_picker().label("z").zones(vec![vec!["utc".into()]]).value(one("utc")).words(words(0, 3))))
        .child(column().child(date_picker().label("d").value(date).words(words(2, 5))))
}

#[test]
fn a_clear_button_leaves_a_finger_of_the_box_beside_it() {
    let (mut app, _) = start_on::<Narrow>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.run_for(Duration::from_secs(61)).unwrap();
    assert!(app.settle());
    let nodes = app.screen().layout_nodes();
    let frame = |selector: &str| nodes.iter().find(|n| n.id == app.screen().press_target(selector).unwrap().unwrap()).unwrap().bounds;
    let rooms: Vec<_> = ["s", "m", "z", "d"].into_iter().enumerate().map(|(at, name)| {
        let (field, clear) = (frame(&format!("role:combobox[{name}]")), frame(&format!("role:button[clear] >> nth={at}")));
        (name, clear.origin.x - field.origin.x, clear.size.width)
    }).collect();
    assert!(rooms.iter().all(|(_, room, width)| *room >= size::TOUCH_MIN && *width >= size::TOUCH_MIN), "{rooms:?}");
}

#[component]
fn Keyed() -> impl IntoElement {
    let said = signal(String::from("none"));
    let clear = signal(SharedString::from("clear"));
    view()
        .child(select().label("select").items(choices()).value(Some(SharedString::from("a"))).clear(Prop::bind(move || clear.get())).on_change(move |v: &String| said.set(format!("[{v}]"))))
        .child(text("mute").focusable(false).on_press(move |_: &PressEvent| clear.set(SharedString::default())).focusable(false))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn delete_and_backspace_clear_a_select_as_its_button_does() {
    for key in ["delete", "backspace"] {
        let mut app = start_desktop::<Keyed>();
        app.press_key("tab").unwrap();
        app.press_key(key).unwrap();
        assert!(app.settle());
        assert!(app.shows("said:[]"), "{key}: {:?}", app.screen().texts());
    }
}

#[test]
fn without_a_clear_button_no_key_clears() {
    let mut app = start_desktop::<Keyed>();
    app.press("text:mute").unwrap();
    assert!(app.settle());
    app.press_key("tab").unwrap();
    app.press_key("delete").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:none"), "{:?}", app.screen().texts());
}
