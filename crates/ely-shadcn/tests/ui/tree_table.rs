//! 0144 TreeTable: rows nest by depth, a parent folds its children, a press reports the row.

use ely_nsh_shadcn::tree_table;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(
            tree_table()
                .label("rack")
                .columns(vec!["unit".into(), "watts".into()])
                .rows(vec![vec!["rack a".into(), "900".into()], vec!["amp 1".into(), "400".into()], vec!["amp 2".into(), "500".into()]])
                .depths(vec![0, 1, 1])
                .on_select(move |i: &u32| picked.set(Some(*i))),
        )
        .child(text(move || format!("picked:{:?}", picked.get())))
}

#[test]
fn children_show_and_a_press_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("amp 1") && app.shows("500"), "{:?}", app.screen().texts());
    app.press("amp 2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("picked:Some(2)"), "{:?}", app.screen().texts());
}
