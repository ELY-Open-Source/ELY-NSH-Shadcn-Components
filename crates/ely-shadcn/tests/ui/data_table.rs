//! 0141 DataTable: 100 000 rows, created only near the screen; titles sort, rows choose; numbers read right and by value.

use ely_nsh_shadcn::{DataTableVariant, data_table};
use nsh_core::prelude::*;
use nsh_testing::Headless;

use crate::{Seen, broken_words, start, start_desktop};

const ROWS: usize = 100_000;

#[component]
fn Probe() -> impl IntoElement {
    let selected = signal(None::<u32>);
    let rows: Vec<Vec<SharedString>> =
        (0..ROWS).map(|i| vec![format!("R{i:06}").into(), format!("{}", (i * 7919) % ROWS).into()]).collect();
    view()
        .child(text(move || format!("selected:{:?}", selected.get())))
        .child(
            data_table()
                .columns(vec!["id".into(), "qty".into()])
                .rows(rows)
                .label("orders")
                .on_select(move |i: &u32| selected.set(Some(*i))),
        )
}

/// Text views the platforms got.
fn texts(seen: &Seen) -> usize {
    seen.lock().unwrap().iter().filter(|i| matches!(i, nsh_core::MountItem::Create { kind: nsh_core::ViewKind::Text, .. })).count()
}

/// Whether the title or row showing `label` says it is chosen.
fn chosen(app: &Headless, label: &str) -> bool {
    app.screen().selected(&format!("view:{}", app.screen().press_target(label).unwrap().unwrap())).unwrap()
}

/// Presses the title `name` and lets the table settle.
fn sort_by(app: &mut Headless, name: &str) {
    app.press(name).unwrap();
    assert!(app.settle(), "the app never settled");
}

#[test]
fn only_rows_near_the_screen_exist() {
    let (app, seen) = start::<Probe>();
    assert!(app.shows("R000000"));
    assert!(texts(&seen) < 200, "{} texts made for {ROWS} rows", texts(&seen));
}

#[test]
fn a_header_press_sorts_and_a_second_reverses() {
    let (mut app, _) = start::<Probe>();
    assert!(!chosen(&app, "qty"), "a title says it sorts before it does");
    sort_by(&mut app, "qty");
    assert!(app.shows("R000000") && app.shows("1"), "{:?}", app.screen().texts());
    assert!(chosen(&app, "qty"), "the title that sorts does not say so");
    sort_by(&mut app, "qty");
    assert!(app.shows("99999") && !app.shows("R000000"), "{:?}", app.screen().texts());
    sort_by(&mut app, "id");
    assert!(app.shows("R000000") && !chosen(&app, "qty"), "{:?}", app.screen().texts());
}

#[test]
fn a_row_press_selects_its_index() {
    let (mut app, _) = start::<Probe>();
    app.press("R000003").unwrap();
    assert!(app.settle());
    assert!(app.shows("selected:Some(3)"));
    assert!(chosen(&app, "R000003") && !chosen(&app, "R000002"));
}

#[component]
fn Ledger() -> impl IntoElement {
    view()
        .child(data_table().columns(vec!["id".into()]).label("none").empty("no rows"))
        .child(data_table().columns(vec!["id".into()]).rows(vec![vec!["R1".into()], vec!["R2".into()]]).label("feed").variant(DataTableVariant::Ledger))
}

#[test]
fn the_ledger_numbers_rows_and_no_rows_says_so() {
    let (app, _) = start::<Ledger>();
    assert!(app.shows("no rows"), "{:?}", app.screen().texts());
    assert!(app.shows("1") && app.shows("R1") && app.shows("2") && app.shows("R2"), "{:?}", app.screen().texts());
}

/// The background of the row showing `label`.
fn fill(app: &Headless, label: &str) -> String {
    let row = format!("view:{}", app.screen().press_target(label).unwrap().unwrap());
    format!("{:?}", app.screen().view_style(&row).unwrap().unwrap().background_color)
}

#[test]
fn a_chosen_row_keeps_its_shade_under_the_pointer() {
    let mut app = start_desktop::<Probe>();
    app.press("R000003").unwrap();
    assert!(app.settle());
    app.hover("R000001").unwrap();
    assert!(app.settle());
    let resting = fill(&app, "R000003");
    app.hover("R000003").unwrap();
    assert!(app.settle());
    assert_eq!(fill(&app, "R000003"), resting, "the chosen row changes under the pointer");
}

#[component]
fn LateWide() -> impl IntoElement {
    let rows: Vec<Vec<SharedString>> = (0..300)
        .map(|i| {
            if i == 256 {
                vec!["Z-ORDER-IDENTIFIER-PAST-256-000001".into(), "999999999999999".into()]
            } else {
                vec![format!("R{i:03}").into(), format!("{i}").into()]
            }
        })
        .collect();
    data_table().columns(vec!["id".into(), "qty".into()]).rows(rows).label("late")
}

#[test]
fn columns_size_to_rows_past_the_first_256() {
    let (mut app, _) = start::<LateWide>();
    sort_by(&mut app, "qty");
    sort_by(&mut app, "qty");
    assert!(app.shows("Z-ORDER-IDENTIFIER-PAST-256-000001") && app.shows("999999999999999"), "{:?}", app.screen().texts());
    let broken = broken_words(&app);
    assert!(broken.is_empty(), "row 256 clipped or wrapped: {broken:?}");
}

#[component]
fn Mixed() -> impl IntoElement {
    let row = |cells: [&str; 4]| cells.map(|c| SharedString::from(c.to_string())).to_vec();
    data_table()
        .columns(vec!["name".into(), "size".into(), "cost".into(), "seen".into()])
        .rows(vec![row(["a", "9 ms", "$1,204", "2 days ago"]), row(["b", "120 ms", "$20", "14 days ago"]), row(["c", "", "$305.5", "never"])])
        .label("mixed")
}

/// Where the text `words` starts and ends across the screen.
fn span(app: &Headless, words: &str) -> (f32, f32) {
    let bounds = app.screen().layout_nodes().into_iter().find_map(|n| n.text.filter(|t| t.text.text == words).map(|_| n.bounds)).unwrap();
    (bounds.origin.x.0, bounds.origin.x.0 + bounds.size.width.0)
}

/// The names from top to bottom.
fn names(app: &Headless) -> Vec<String> {
    app.screen().texts().iter().filter(|t| ["a", "b", "c"].contains(t)).map(|t| t.to_string()).collect()
}

#[test]
fn numbers_of_one_unit_sort_by_value_and_end_under_their_title() {
    let (mut app, _) = start::<Mixed>();
    for name in ["size", "cost"] {
        let title = span(&app, name).1;
        let cell = span(&app, if name == "size" { "120 ms" } else { "$305.5" }).1;
        assert!((title - (cell - ely_nsh_shadcn::tokens::space::S3.0)).abs() < 1.0, "{name} ends at {title}, its numbers at {cell}");
    }
    sort_by(&mut app, "size");
    assert_eq!(names(&app), ["a", "b", "c"], "9 ms comes before 120 ms, a cell without a number last");
    sort_by(&mut app, "cost");
    assert_eq!(names(&app), ["b", "c", "a"]);
}

#[component]
fn Shrinking() -> impl IntoElement {
    let short = signal(false);
    let rows = move || (0..if short.get() { 2 } else { 40 }).map(|i| vec![SharedString::from(format!("R{i:03}"))]).collect::<Vec<_>>();
    view().child(ely_nsh_shadcn::button().label("shorten").on_press(move || short.set(true))).child(data_table().columns(vec!["id".into()]).rows(rows).label("feed"))
}

#[test]
fn rows_that_go_while_one_of_them_is_chosen_leave_the_rest() {
    let (mut app, _) = start::<Shrinking>();
    app.press("R007").unwrap();
    app.press("shorten").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("R000") && app.shows("R001") && !app.shows("R007"), "{:?}", app.screen().texts());
    assert!(!chosen(&app, "R000") && !chosen(&app, "R001"));
}

/// The width of the line under the row that holds the text `words`.
pub(crate) fn line_under(app: &Headless, words: &str) -> f32 {
    let row = app.screen().layout_nodes().into_iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == words)).unwrap().parent;
    app.screen().view_style(&format!("view:{row}")).unwrap().unwrap().border_widths[2].0
}

#[test]
fn a_row_under_the_pointer_is_lighter_than_a_chosen_one() {
    let mut app = start_desktop::<Probe>();
    let resting = fill(&app, "R000003");
    app.hover("R000003").unwrap();
    assert!(app.settle());
    let hovered = fill(&app, "R000003");
    app.press("R000003").unwrap();
    assert!(app.settle());
    assert!(hovered != resting && fill(&app, "R000003") != hovered, "{resting} {hovered}");
}

/// The titles before and after the app changes them, the one sorted by, and the one it should be sorted by then.
const RETITLED: [(&[&str], &[&str], &str, Option<&str>); 8] = [
    (&["id", "size"], &["size", "time"], "id", None),
    (&["id", "size"], &["nr", "bytes"], "id", Some("nr")),
    (&["id", "size"], &["id"], "size", None),
    (&["id", "size"], &["size"], "size", Some("size")),
    (&["id", "size"], &["size"], "id", None),
    (&["id", "size"], &["new", "id", "size"], "id", Some("id")),
    (&["id", "size"], &["size", "id"], "size", Some("size")),
    (&["id", "size"], &["id", "bytes"], "size", Some("bytes")),
];

/// Which of [`RETITLED`] is shown; the engine renders on a thread of its own.
static CASE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[component]
fn Retitled() -> impl IntoElement {
    let (before, after, ..) = RETITLED[CASE.load(std::sync::atomic::Ordering::SeqCst)];
    let turned = signal(false);
    let titles = move || (if turned.get() { after } else { before }).iter().map(|t| SharedString::from(*t)).collect::<Vec<_>>();
    let rows = (0..3).map(|r| (0..3).map(|c| SharedString::from(format!("{r}{c}"))).collect::<Vec<_>>()).collect::<Vec<_>>();
    view().child(ely_nsh_shadcn::button().label("turn").on_press(move || turned.set(true))).child(data_table().label("feed").sort("{column}").columns(titles).rows(rows))
}

#[test]
fn a_sort_stays_with_its_column_as_others_come_and_go() {
    for (at, (before, after, sorted, then)) in RETITLED.into_iter().enumerate() {
        CASE.store(at, std::sync::atomic::Ordering::SeqCst);
        let (mut app, _) = start::<Retitled>();
        for press in [format!("label:{sorted}"), "turn".into()] {
            app.press(&press).unwrap();
            assert!(app.settle(), "the app never settled");
        }
        let by: Vec<&str> = after.iter().copied().filter(|t| app.screen().selected(&format!("label:{t}")).unwrap()).collect();
        assert_eq!(by, Vec::from_iter(then), "{before:?} by {sorted} became {after:?}");
    }
}
