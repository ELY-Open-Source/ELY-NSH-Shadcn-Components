//! 0031 RadioGroup: a press checks an option and reports its index; the card variant chooses the same way.

use ely_nsh_shadcn::{RadioGroupVariant, radio_group};
use nsh_core::prelude::*;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let (list, card) = (signal(0_u32), signal(0_u32));
    view()
        .child(radio_group().label("slope").items(vec!["12 db".into(), "24 db".into()]).on_change(move |i: &u32| list.set(*i)))
        .child(
            radio_group()
                .label("mode")
                .items(vec!["fast".into(), "fine".into()])
                .hints(vec!["low latency".into(), "oversampled".into()])
                .variant(RadioGroupVariant::Card)
                .on_change(move |i: &u32| card.set(*i)),
        )
        .child(text(move || format!("list:{} card:{}", list.get(), card.get())))
}

#[test]
fn a_press_checks_an_option() {
    let (mut app, _) = start::<Probe>();
    app.press("label:24 db").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:fine").unwrap();
    assert!(app.settle());
    assert!(app.shows("list:1 card:1"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_state("label:24 db").unwrap().checked, Some(nsh_core::Checked::True));
}

#[component]
fn Turned() -> impl IntoElement {
    let card = signal(false);
    view()
        .child(text("turn").h(px(44.0)).on_press(move |_: &PressEvent| card.set(true)).focusable(false))
        .child(radio_group().label("mode").items(vec!["fast".into(), "fine".into()]).variant(move || if card.get() { RadioGroupVariant::Card } else { RadioGroupVariant::List }))
}

#[test]
fn a_card_shows_the_keyboard_focus_after_the_look_changed() {
    let mut app = start_desktop::<Turned>();
    app.press("text:turn").unwrap();
    assert!(app.settle());
    let border = |app: &nsh_testing::Headless| app.screen().view_style(&format!("view:{}", app.screen().press_target("label:fast").unwrap().unwrap())).unwrap().unwrap().border_colors.clone();
    let resting = border(&app);
    app.press_key("tab").unwrap();
    assert!(app.settle());
    assert_ne!(border(&app), resting, "the focused card looks at rest");
}
