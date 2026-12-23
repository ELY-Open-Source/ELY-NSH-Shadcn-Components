//! 0023 InputAffix: the prefix and suffix stand beside the text the field reports.

use ely_nsh_shadcn::input_affix;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let typed = signal(String::new());
    view()
        .child(input_affix().label("price").prefix("$").suffix("USD").on_change(move |t: &String| typed.set(t.clone())))
        .child(text(move || format!("typed:{}", typed.get())))
}

#[test]
fn the_affixes_show_around_the_text() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("$") && app.shows("USD"));
    app.type_text("label:price", "42.50").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("typed:42.50"));
}
