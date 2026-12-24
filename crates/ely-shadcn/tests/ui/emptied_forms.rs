//! Forms and mobile lists of which nothing is left offer no control for it, and what they show, hold and report stays the same thing.

use ely_nsh_shadcn::*;
use nsh_core::{ViewKind, platform::Os, prelude::{text, *}};
use nsh_testing::{DragOptions, Headless};

use crate::{blanks, start};

fn words(all: &[&'static str]) -> Vec<SharedString> {
    all.iter().map(|w| SharedString::from(*w)).collect()
}

/// A line to press that runs `act`.
fn does(name: &'static str, act: impl Fn() + 'static) -> impl IntoElement {
    text(name).focusable(false).on_press(act).p(px(16.0))
}

/// Presses what `selector` finds and waits for the app.
fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    assert!(app.settle(), "the app never settled after {selector}");
}

#[component]
fn Lists() -> impl IntoElement {
    let none = || words(&[" ", " "]);
    let inner = || vec![text("inner").into_element()];
    view()
        .child(sort_menu().label("sort").keys(none()).ascending("up").descending("down").trigger("sort by {name}"))
        .child(form_wizard().next("next").back("back").finish("finish").step_label("step {n}").variant(FormWizardVariant::Numbered).children(inner()))
        .child(picker_wheel().label("picker").names(none()).columns(vec![none(), none()]))
        .child(survey_question().question("question").options(none()))
        .child(survey_question().question("question").options(none()).variant(SurveyQuestionVariant::Multi))
        .child(validation_summary().heading("heading").label("errors").items(none()).jump("go to {field}"))
        .child(swipe_actions().label("rows").titles(none()).labels(words(&["pin", "export", "delete"])))
        .child(infinite_scroll().label("feed").rows(none()).done(true))
        .child(pull_to_refresh().label("pulled").items(none()))
        .child(sticky_header().label("sections").sections(none()).counts(vec![1, 1]).rows(none()))
        .child(filter_panel().title("filters").groups(none()).options(words(&["a | b", "c"])))
        .child(search_bar().placeholder("search").scopes(none()).recent(none()))
}

#[test]
fn a_list_of_nothing_has_no_control() {
    let (app, _) = start::<Lists>();
    assert_eq!(blanks(&app), 0, "{:?}", app.screen().texts());
    for role in ["button", "adjustable", "radio", "checkbox", "link", "tab"] {
        assert_eq!(app.screen().count(&format!("role:{role}")).unwrap(), 0, "a {role} is left");
    }
}

#[component]
fn Steps() -> impl IntoElement {
    view().child(form_wizard().steps(words(&["one", " ", "three"])).value(1_u32).next("next").step_label("step {n}").variant(FormWizardVariant::Numbered).child(text("fields"))).child(
        form_wizard().steps(words(&["one", " ", "three"])).next("on").step_label("step {n}").child(text("fields")),
    )
}

#[test]
fn a_step_without_a_name_is_a_step() {
    let (app, _) = start::<Steps>();
    assert_eq!(blanks(&app), 0);
    assert_eq!(app.screen().count("label:step 2").unwrap(), 2);
}

/// A wheel over `first`, which starts at `value`, and buttons that change either; `said` lists what it reports.
#[component]
fn Wheel() -> impl IntoElement {
    let (said, first, value) = (signal(String::new()), signal(words(&["a", "b", "c"])), signal(vec![1_u32]));
    let to = move |all: &'static [&'static str]| move || first.set(words(all));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(picker_wheel().label("wheel").columns(Prop::bind(move || vec![first.get()])).values(value).on_change(move |PickerWheelEvent::Change(c, i): &PickerWheelEvent| {
            said.update(|s| s.push_str(&format!("[{c} {i}]")));
            value.set(vec![*i]);
        }))
        .child(does("second blank", to(&["a", " ", "c"])))
        .child(does("first blank", to(&[" ", "b", "c"])))
        .child(does("all", to(&["a", "b", "c"])))
        .child(does("ask second", move || value.set(vec![1])))
        .child(does("ask third", move || value.set(vec![2])))
}

/// What the wheel reads out.
fn at(app: &Headless) -> String {
    let node = app.screen().accessibility(Some("role:adjustable")).unwrap().unwrap();
    node.value.unwrap_or_default()
}

#[test]
fn a_wheel_reports_an_option_that_goes_once() {
    let (mut app, _) = start::<Wheel>();
    assert!(app.shows("said:") && at(&app) == "b");
    press(&mut app, "text:second blank");
    assert!(app.shows("said:[0 0]") && at(&app) == "a", "{:?}", app.screen().texts());
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:[0 0][0 2]") && at(&app) == "c", "{:?}", app.screen().texts());
}

#[test]
fn a_wheel_keeps_the_option_as_its_place_moves() {
    let (mut app, _) = start::<Wheel>();
    press(&mut app, "text:ask third");
    press(&mut app, "text:first blank");
    assert!(app.shows("said:") && at(&app) == "c", "{:?}", app.screen().texts());
}

#[test]
fn a_wheel_says_nothing_of_what_the_app_asks() {
    let (mut app, _) = start::<Wheel>();
    press(&mut app, "text:ask third");
    press(&mut app, "text:second blank");
    press(&mut app, "text:ask second");
    assert!(app.shows("said:") && at(&app) == "a", "{:?}", app.screen().texts());
    press(&mut app, "text:all");
    assert!(app.shows("said:") && at(&app) == "b", "{:?}", app.screen().texts());
}

#[component]
fn Wheels() -> impl IntoElement {
    let column = || words(&["1", "2"]);
    view().child(view().w(px(320.0)).child(picker_wheel().label("eight").names(words(&["n1", "n2", "n3", "n4", "n5", "n6", "n7", "n8"])).columns(vec![column(); 8])))
}

#[test]
fn a_wheel_of_many_columns_scrolls() {
    let (mut app, _) = start::<Wheels>();
    let frame = |app: &Headless, label: &str| app.screen().layout(&format!("label:{label}")).unwrap().unwrap().bounds;
    let whole = frame(&app, "eight");
    assert!(whole.size.width <= px(320.0), "{whole:?}");
    assert!(app.screen().layout_nodes().iter().any(|n| n.kind == ViewKind::Scroll && n.bounds.size.width <= px(320.0) && n.bounds.size.width > px(200.0)), "no strip to scroll");
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for _ in 0..8 {
        app.press_key("tab").unwrap();
    }
    assert!(app.settle());
    let last = frame(&app, "n8");
    assert!(last.origin.x + last.size.width <= px(321.0), "the focused column is off the screen: {last:?}");
}

#[component]
fn Rows() -> impl IntoElement {
    let (titles, details) = (words(&[" ", "take"]), signal(words(&["note", " "])));
    view()
        .child(swipe_actions().label("takes").titles(titles).details(details).labels(words(&["pin", "export", "delete", "{title}"])))
        .child(does("clear", move || details.set(words(&[" ", " "]))))
        .child(does("restore", move || details.set(words(&["note", " "]))))
}

#[test]
fn a_row_goes_by_what_it_shows() {
    let (mut app, _) = start::<Rows>();
    assert_eq!(blanks(&app), 0);
    app.drag("label:note", point(px(-90.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    press(&mut app, "role:button[delete note]");
    assert_eq!(app.screen().texts().iter().filter(|t| t.trim() == "note").count(), 1, "{:?}", app.screen().texts());
    press(&mut app, "text:clear");
    assert_eq!(blanks(&app), 0);
}

#[test]
fn a_row_that_comes_back_covers_its_actions() {
    let (mut app, _) = start::<Rows>();
    app.drag("label:note", point(px(-90.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.screen().accessibility(Some("role:button[delete note]")).ok().flatten().is_some(), "the drag opened no actions");
    press(&mut app, "text:clear");
    press(&mut app, "text:restore");
    assert!(app.screen().matches("label:note").unwrap());
    assert!(app.screen().accessibility(Some("role:button[delete note]")).ok().flatten().is_none(), "a covered action is still read");
}

/// Two forms alike but for sending, in a column a press on "wider" widens by 2 pt, from 240 pt.
fn sent(submit: &'static str, reset: &'static str) -> View {
    let wide = signal(240.0_f32);
    let one = move |loading: bool| form().title("project").submit(submit).reset(reset).message("note").loading(loading);
    view().child(view().w(move || px(wide.get())).child(one(false)).child(one(true))).child(does("wider", move || wide.update(|w| *w += 2.0)))
}

#[component]
fn Short() -> impl IntoElement {
    sent("i", "WWWWWWWWWWWWW")
}

#[component]
fn Usual() -> impl IntoElement {
    sent("Submit settings", "Reset project")
}

/// The widths at which sending moves a button to another line.
fn parts<C: Component>(submit: &str, reset: &str) -> Vec<usize>
where
    C::Props: Default,
{
    let (mut app, _) = start::<C>();
    let mut wrong = vec![];
    for step in 0..80 {
        let top = |name: &str, at: usize| app.screen().layout(&format!("label:{name} >> nth={at}")).unwrap().unwrap().bounds.origin.y;
        let apart = [0, 1].map(|at| top(submit, at) - top(reset, at));
        if apart[0] != apart[1] {
            wrong.push(240 + step * 2);
        }
        press(&mut app, "text:wider");
    }
    wrong
}

#[test]
fn sending_never_moves_a_button_whatever_its_words() {
    assert_eq!((parts::<Short>("i", "WWWWWWWWWWWWW"), parts::<Usual>("Submit settings", "Reset project")), (vec![], vec![]));
}
