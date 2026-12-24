//! 0144 TreeTable: rows nest by depth, a parent folds its children, a press reports the row, the arrow keys move and fold.

use ely_nsh_shadcn::{TreeTableVariant, tree_table};
use nsh_core::{platform::Os, prelude::*};

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let picked = signal(None::<u32>);
    view()
        .child(
            tree_table()
                .label("rack")
                .columns(vec!["unit".into(), "watts".into()])
                .rows(vec![vec!["rack a".into(), "900".into()], vec!["amp 1".into(), "400".into()], vec!["amp 2".into(), "500".into()], vec!["rack b".into(), "20".into()]])
                .depths(vec![0, 1, 1, 0])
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

/// How far the text under the table stands from the top.
fn foot(app: &nsh_testing::Headless) -> f32 {
    app.screen().layout_nodes().into_iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text.starts_with("picked:"))).unwrap().bounds.origin.y.0
}

#[test]
fn a_parent_folds_its_rows_away_and_the_table_with_them() {
    let (mut app, _) = start::<Probe>();
    let open = foot(&app);
    app.press("rack a").unwrap();
    assert!(app.settle());
    assert!(!app.shows("amp 1") && !app.shows("500") && app.shows("rack b"), "{:?}", app.screen().texts());
    assert!(foot(&app) < open, "the folded rows leave their room empty");
    app.press("rack a").unwrap();
    assert!(app.settle());
    assert!(app.shows("amp 1") && foot(&app) == open, "{:?}", app.screen().texts());
}

#[test]
fn the_arrow_keys_move_between_the_rows_and_fold_them() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_keys(&["down", "down"]).unwrap();
    assert!(app.settle());
    assert!(app.shows("picked:Some(1)"), "{:?}", app.screen().texts());
    app.press_keys(&["up", "left"]).unwrap();
    assert!(app.settle());
    assert!(app.shows("picked:Some(0)") && !app.shows("amp 1"), "{:?}", app.screen().texts());
}

#[component]
fn Outline() -> impl IntoElement {
    let late = signal(false);
    let rows = move || if late.get() { vec!["app", "api", "web"] } else { vec!["app", "api"] }.into_iter().map(|n| vec![SharedString::from(n)]).collect::<Vec<_>>();
    let depths = move || if late.get() { vec![0, 1, 1] } else { vec![0, 1] };
    view().child(ely_nsh_shadcn::button().label("add").on_press(move || late.set(true))).child(tree_table().label("files").rows(rows).depths(depths).variant(TreeTableVariant::Outline))
}

#[test]
fn a_folded_row_stays_folded_as_rows_come() {
    let (mut app, _) = start::<Outline>();
    assert!(app.shows("api"));
    app.press("app").unwrap();
    app.press("add").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("api") && !app.shows("web"), "{:?}", app.screen().texts());
    app.press("app").unwrap();
    assert!(app.settle());
    assert!(app.shows("api") && app.shows("web"), "{:?}", app.screen().texts());
}

#[component]
fn Empty() -> impl IntoElement {
    view().child(tree_table().label("none").columns(vec!["unit".into()]))
}

#[test]
fn no_rows_leave_the_titles_without_a_line_under_them() {
    let (app, _) = start::<Empty>();
    assert_eq!(crate::data_table::line_under(&app, "unit"), 0.0, "it doubles the frame's own line");
}

#[component]
fn Skipping() -> impl IntoElement {
    let row = |name: &str| vec![SharedString::from(name.to_string())];
    tree_table().label("odd").rows(vec![row("top"), row("deep"), row("less"), row("last")]).depths(vec![1, 4, 2])
}

#[test]
fn depths_that_skip_or_run_out_leave_every_row_in_view() {
    let (mut app, _) = start::<Skipping>();
    for name in ["top", "deep", "less", "last"] {
        assert!(app.shows(name), "{name}: {:?}", app.screen().texts());
    }
    app.press("top").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("deep") && !app.shows("less") && app.shows("last"), "{:?}", app.screen().texts());
}

#[component]
fn Headless() -> impl IntoElement {
    tree_table().label("rack").columns(vec!["unit".into(), "watts".into()]).rows(vec![vec!["".into(), "900".into()], vec!["amp".into(), "400".into()]])
}

#[test]
fn a_row_named_by_a_later_cell_shows_it_once() {
    let (app, _) = start::<Headless>();
    assert_eq!(app.screen().texts().iter().filter(|t| t.contains("900")).count(), 1, "{:?}", app.screen().texts());
}
