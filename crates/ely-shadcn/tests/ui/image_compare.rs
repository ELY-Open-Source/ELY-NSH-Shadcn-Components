//! 0238 ImageCompare: the tags name both sides and the arrow keys move the divider.

use ely_nsh_shadcn::{ImageCompareVariant, image_compare};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = vec![SharedString::from("rev 3"), "rev 4".into(), "divider".into()];
    view()
        .w(px(360.0))
        .child(image_compare().before("a.png").after("b.png").labels(labels.clone()).on_change(move |v: &f64| said.set(format!("at {v:.2}"))))
        .child(image_compare().before("a.png").after("b.png").labels(labels).variant(ImageCompareVariant::Fade))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn keys_move_the_divider() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("REV 3") && app.shows("REV 4"), "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:at 0.51"), "{:?}", app.screen().texts());
}
