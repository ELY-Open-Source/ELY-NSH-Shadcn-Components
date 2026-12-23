//! 0004 ButtonGroup: each segment reports its index; the row is one group; a segment takes 44 pt touches.

use ely_nsh_shadcn::{Size, button_group};
use nsh_core::prelude::*;

use crate::{start, touch_target};

#[component]
fn Probe() -> impl IntoElement {
    let last = signal(None::<u32>);
    view()
        .child(
            button_group()
                .label("view")
                .items(vec!["day".into(), "week".into(), "month".into()])
                .on_press(move |i: &u32| last.set(Some(*i))),
        )
        .child(button_group().label("tiny").items(vec!["i".into(), "v".into()]).size(Size::Small))
        .child(text(move || format!("last:{:?}", last.get())))
}

#[test]
fn a_segment_reports_its_index() {
    let (mut app, _) = start::<Probe>();
    assert_eq!(app.screen().count("role:group[view]"), Ok(1));
    app.press("WEEK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("last:Some(1)"), "{:?}", app.screen().texts());
    app.press("MONTH").unwrap();
    assert!(app.settle());
    assert!(app.shows("last:Some(2)"));
}

#[test]
fn touch_idiom_grows_a_narrow_small_segment_to_44pt() {
    let (app, seen) = start::<Probe>();
    let target = touch_target(&app, &seen, "I");
    assert!(target.width.0 >= 44.0 && target.height.0 >= 44.0, "{target:?}");
}
