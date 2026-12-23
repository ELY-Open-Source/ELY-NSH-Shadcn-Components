//! 0133 FilterPanel: chips report the chosen options of every group; apply reports them, reset clears them.

use ely_nsh_shadcn::filter_panel;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            filter_panel()
                .title("filter")
                .groups(vec!["rate".into(), "bus".into()])
                .options(vec!["48 / 96".into(), "analog / midi".into()])
                .apply("show {n}")
                .reset("reset")
                .results(7)
                .on_change(move |v: &Vec<String>| said.set(format!("change {}", v.join(","))))
                .on_apply(move |v: &Vec<String>| said.set(format!("apply {}", v.join(","))))
                .on_reset(move || said.set("reset".into())),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn chooses_applies_and_resets() {
    let (mut app, _) = start::<Probe>();
    app.press("label:96").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:midi").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:change 96,midi"), "{:?}", app.screen().texts());
    app.press("SHOW 7").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:apply 96,midi"), "{:?}", app.screen().texts());
    app.press("RESET").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:reset"));
}
