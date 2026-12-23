//! 0153 Kanban: a move button steps a card to the next column and reports; a drag puts one where the gap opens; the add button reports its column; an empty column says so.

use ely_nsh_shadcn::kanban;
use nsh_core::{Point, prelude::*};
use nsh_testing::Headless;

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            kanban()
                .label("board")
                .columns(vec!["todo".into(), "done".into()])
                .cards(vec!["trim".into()])
                .lanes(vec![0])
                .add("add")
                .shift("move {card} to {column}")
                .empty("no tasks")
                .on_move(move |e: &ely_nsh_shadcn::KanbanEvent| said.set(format!("{e:?}")))
                .on_add(move |c: &u32| said.set(format!("add {c}"))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_card_moves_and_add_reports() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("no tasks"), "{:?}", app.screen().texts());
    app.press("label:move trim to done").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Move(0, 1)") && app.shows("1"), "{:?}", app.screen().texts());
    app.press("label:move trim to todo").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Move(0, 0)"), "{:?}", app.screen().texts());
    app.press("add >> nth=1").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:add 1"), "{:?}", app.screen().texts());
}

#[component]
fn Board() -> impl IntoElement {
    let said = signal(Vec::<String>::new());
    let cards = signal(vec![SharedString::from("one"), "two".into(), "three".into(), "four".into()]);
    let lanes = signal(vec![0, 0, 0, 1]);
    view()
        .child(
            kanban()
                .label("board")
                .columns(vec!["todo".into(), "done".into()])
                .cards(cards)
                .lanes(lanes)
                .shift("move {card} to {column}")
                .on_move(move |e: &ely_nsh_shadcn::KanbanEvent| said.update(|s| s.push(format!("{e:?}"))))
                .on_place(move |e: &ely_nsh_shadcn::KanbanEvent| said.update(|s| s.push(format!("{e:?}")))),
        )
        .child(ely_nsh_shadcn::button().label("grow").on_press(move || {
            cards.update(|c| c.push("five".into()));
            lanes.set(vec![0, 0, 0, 1, 0]);
        }))
        .child(text(move || format!("said:{}", said.get().join(" "))))
}

/// The card titles from top to bottom, those of the left column first.
fn order(app: &Headless) -> Vec<String> {
    let mut cards: Vec<(i32, i32, String)> = app
        .screen()
        .layout_nodes()
        .into_iter()
        .filter(|n| !n.hidden)
        .filter_map(|n| n.text.map(|t| (n.bounds.origin.x.0 as i32, n.bounds.origin.y.0 as i32, t.text.text.clone())))
        .filter(|(.., t)| ["one", "two", "three", "four", "five"].contains(&t.as_str()))
        .collect();
    cards.sort();
    cards.dedup_by(|a, b| a.2 == b.2);
    cards.into_iter().map(|(.., t)| t).collect()
}

/// Drags the card `name` by `x` and `y`.
fn drag(app: &mut Headless, name: &str, x: f32, y: f32) {
    app.drag(&format!("text:{name}"), Point::new(Points(x), Points(y)), Default::default()).unwrap();
    assert!(app.settle(), "the app never settled");
}

/// How far apart the tops of the cards `a` and `b` stand.
fn between(app: &Headless, a: &str, b: &str) -> f32 {
    let top = |name: &str| app.screen().layout(&format!("text:{name}")).unwrap().unwrap().bounds.origin.y.0;
    top(b) - top(a)
}

#[test]
fn a_drag_puts_a_card_where_it_is_let_go() {
    let mut app = start_desktop::<Board>();
    let slot = between(&app, "one", "two");
    drag(&mut app, "one", 0.0, slot * 1.2);
    assert!(app.shows("said:Place(0, 1)"), "{:?}", app.screen().texts());
    assert_eq!(order(&app), ["two", "one", "three", "four"]);
    drag(&mut app, "three", 240.0, -slot * 2.0);
    assert!(app.shows("said:Place(0, 1) Move(2, 1) Place(2, 0)"), "{:?}", app.screen().texts());
    assert_eq!(order(&app), ["two", "one", "three", "four"]);
}

#[test]
fn a_drag_let_go_where_it_began_or_off_the_board_changes_nothing() {
    let mut app = start_desktop::<Board>();
    drag(&mut app, "two", 6.0, 6.0);
    drag(&mut app, "two", 0.0, 600.0);
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
    assert_eq!(order(&app), ["one", "two", "three", "four"]);
}

#[test]
fn escape_puts_the_card_back() {
    let mut app = start_desktop::<Board>();
    app.drag_and_hold("text:one", Point::new(Points(240.0), Points(0.0)), Default::default()).unwrap();
    app.press_key("escape").unwrap();
    app.drop_held().unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
    assert_eq!(order(&app), ["one", "two", "three", "four"]);
}

#[test]
fn an_order_made_by_hand_stays_as_cards_come() {
    let mut app = start_desktop::<Board>();
    let slot = between(&app, "one", "two");
    drag(&mut app, "three", 0.0, -slot * 2.0);
    assert_eq!(order(&app), ["three", "one", "two", "four"]);
    app.press("grow").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(order(&app), ["three", "one", "two", "five", "four"]);
}

/// The opacity the button `label` shows with.
fn opacity(app: &Headless, label: &str) -> f32 {
    app.screen().view_style(&format!("label:{label}")).unwrap().unwrap().effective_opacity
}

#[test]
fn a_cards_buttons_show_under_the_pointer_also_after_a_drag_off_the_board() {
    let mut app = start_desktop::<Board>();
    assert_eq!(opacity(&app, "move one to done"), 0.0);
    drag(&mut app, "two", 0.0, 600.0);
    app.hover("text:one").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(opacity(&app, "move one to done"), 1.0);
}

#[component]
fn Braces() -> impl IntoElement {
    let board = || kanban().columns(vec!["todo".into(), "done".into()]).cards(vec!["fix {column}".into()]).lanes(vec![0]);
    view().child(board().label("named").shift("move {card} to {column}")).child(board().label("unnamed"))
}

#[test]
fn a_card_named_like_a_placeholder_keeps_its_name_and_no_words_leave_no_buttons() {
    let (app, seen) = start::<Braces>();
    assert!(app.screen().matches("label:move fix {column} to done").unwrap(), "{:?}", app.screen().texts());
    let presses = seen.lock().unwrap().iter().filter(|i| matches!(i, nsh_core::MountItem::Events { events, .. } if events.contains(nsh_core::EventKind::Press))).count();
    assert_eq!(presses, 1, "a move button without a name is there");
}
