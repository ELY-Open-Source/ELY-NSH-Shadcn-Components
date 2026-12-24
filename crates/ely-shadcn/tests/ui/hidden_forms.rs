//! Forms and mobile lists report nothing that does not show, name all that does, and keep their touch areas and lines clear.

use ely_nsh_shadcn::*;
use nsh_core::{ApproxTextEngine, AttributedText, TextEngine, ViewKind, platform::Os, prelude::{text, *}};
use nsh_testing::{DragOptions, Headless};

use crate::{blanks, slop, start};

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
fn Titled() -> impl IntoElement {
    view().child(large_title_header().title("projects").placeholder(" "))
}

#[test]
fn a_blank_placeholder_is_no_search_field() {
    let (app, _) = start::<Titled>();
    assert_eq!(app.screen().layout_nodes().iter().filter(|n| n.kind == ViewKind::Input).count(), 0);
}

#[component]
fn Swiped() -> impl IntoElement {
    let labels = signal(words(&["pin", "export", "delete"]));
    view()
        .child(swipe_actions().label("takes").titles(words(&["take"])).labels(labels))
        .child(does("fewer", move || labels.set(words(&["pin", " ", "delete"]))))
}

#[component]
fn Untold() -> impl IntoElement {
    view().child(swipe_actions().label("takes").titles(words(&[" ", "take"])).labels(words(&["pin"])))
}

#[test]
fn a_row_that_says_nothing_is_left_out() {
    let (app, _) = start::<Untold>();
    assert!(app.screen().matches("label:take").unwrap());
    assert_eq!(app.screen().count("role:group").unwrap(), 1);
}

#[test]
fn a_row_made_again_covers_its_actions() {
    let (mut app, _) = start::<Swiped>();
    app.drag("label:take", point(px(-90.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("role:button[delete take]").unwrap(), "the drag opened no actions");
    press(&mut app, "text:fewer");
    assert!(app.screen().accessibility(Some("role:button[delete take]")).ok().flatten().is_none(), "a covered action is still read");
}

#[component]
fn Wheel() -> impl IntoElement {
    let (said, first) = (signal(String::new()), signal(words(&["a", " ", "b"])));
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(picker_wheel().label("picker").names(words(&["unit", " "])).columns(Prop::bind(move || vec![first.get(), words(&["x"])])).on_change(move |PickerWheelEvent::Change(c, i): &PickerWheelEvent| said.set(format!("{c} {i}"))))
        .child(does("blank last", move || first.set(words(&["a", "c", " "]))))
}

#[test]
fn a_wheel_steps_over_blank_options() {
    let (mut app, _) = start::<Wheel>();
    assert_eq!(blanks(&app), 0);
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:0 2"), "{:?}", app.screen().texts());
    press(&mut app, "text:blank last");
    assert!(app.shows("said:0 1"), "the option chosen went blank: {:?}", app.screen().texts());
}

#[component]
fn Untitled() -> impl IntoElement {
    view().child(onboarding_pager().titles(words(&[" ", "two"])).labels(words(&["skip", "next", "start"])))
}

#[test]
fn a_page_without_a_title_goes_by_its_number() {
    let (app, _) = start::<Untitled>();
    assert_eq!(blanks(&app), 0);
    assert!(app.screen().matches("label:1/2").unwrap());
}

#[component]
fn Pageless() -> impl IntoElement {
    view().child(onboarding_pager().labels(words(&["skip", "next", "start"])))
}

#[test]
fn a_pager_without_pages_starts_nothing() {
    let (app, _) = start::<Pageless>();
    assert_eq!(app.screen().count("role:button").unwrap(), 0, "{:?}", app.screen().texts());
}

#[component]
fn Wrong() -> impl IntoElement {
    view()
        .child(address_form().title("address").labels(words(&["street", "city", "region", "postal"])).value(words(&["", "", "", "#"])).error(" "))
        .child(signup_form().title("sign up").labels(words(&["name", "email"])).errors(words(&[" ", " "])))
}

#[component]
fn Refused() -> impl IntoElement {
    view().child(payment_card_form().title("card").labels(words(&["number", "expiry", "cvc", "holder"])).errors(words(&[" ", " ", " ", " "])).network(" ").submit("pay"))
}

#[test]
fn a_blank_error_takes_no_line() {
    let (mut app, _) = start::<Wrong>();
    app.type_text("label:email", "nobody").unwrap();
    assert!(app.settle());
    assert_eq!(blanks(&app), 0);
    let (mut app, _) = start::<Refused>();
    press(&mut app, "text:pay");
    assert_eq!(blanks(&app), 0);
}

#[test]
fn a_network_keeps_its_name() {
    let (mut app, _) = start::<Refused>();
    app.type_text("label:number", "4").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:Visa").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Sorted() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(sort_menu().label("sort").keys(words(&[" ", "name"])).ascending("up").descending("down").trigger("by {name}, {field}").on_change(move |SortMenuEvent::Change(k, d): &SortMenuEvent| said.set(format!("{k}/{d}"))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_blank_field_is_not_sorted_by() {
    let (mut app, _) = start::<Sorted>();
    press(&mut app, "label:by name, up");
    press(&mut app, "label:down");
    assert!(app.shows("said:1/true"), "{:?}", app.screen().texts());
}

#[component]
fn Asked() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(survey_question().question("ask").options(words(&["a", " ", "b"])).value(vec![1]).variant(SurveyQuestionVariant::Multi).on_change(move |v: &Vec<u32>| said.set(format!("{v:?}"))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_blank_answer_is_not_reported() {
    let (mut app, _) = start::<Asked>();
    press(&mut app, "label:a");
    assert!(app.shows("said:[0]"), "{:?}", app.screen().texts());
}

#[component]
fn Filtered() -> impl IntoElement {
    let (said, groups) = (signal(String::new()), signal(words(&["rate", "bus"])));
    view()
        .child(filter_panel().title("filter").groups(groups).options(words(&["48", "midi"])).apply("show").on_apply(move |v: &Vec<String>| said.set(v.join(","))))
        .child(does("hide", move || groups.set(words(&[" ", "bus"]))))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_group_that_goes_chooses_nothing() {
    let (mut app, _) = start::<Filtered>();
    press(&mut app, "label:48");
    press(&mut app, "label:midi");
    press(&mut app, "text:hide");
    press(&mut app, "text:show");
    assert!(app.shows("said:midi") && app.shows("1"), "{:?}", app.screen().texts());
}

#[component]
fn Sections() -> impl IntoElement {
    view().child(sticky_header().label("list").sections(words(&["a", " ", "b"])).counts(vec![1, 1, 1]).rows(words(&["one", "two", "three"])))
}

#[test]
fn a_head_counts_its_own_rows() {
    let (app, _) = start::<Sections>();
    assert!(app.shows("two") && !app.shows("2"), "{:?}", app.screen().texts());
}

#[component]
fn Agreed() -> impl IntoElement {
    let (said, optional) = (signal(String::new()), signal(SharedString::from("logs")));
    view()
        .child(consent_form().title("license").terms(words(&["term"])).optional(optional).accept("accept").on_accept(move |on: &bool| said.set(on.to_string())))
        .child(does("hide", move || optional.set(" ".into())))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_box_that_goes_is_not_agreed_to() {
    let (mut app, _) = start::<Agreed>();
    press(&mut app, "label:logs");
    press(&mut app, "text:hide");
    press(&mut app, "text:accept");
    assert!(app.shows("said:false"), "{:?}", app.screen().texts());
}

/// A form whose first labels hide and come back by a press; it says what it sent.
fn hides(form: impl Fn(Signal<Vec<SharedString>>, Signal<String>) -> AnyElement, labels: &[&'static str], gone: &[&'static str]) -> View {
    let (said, shown) = (signal(String::new()), signal(words(labels)));
    let (all, fewer) = (words(labels), words(gone));
    view()
        .child(form(shown, said))
        .child(does("hide", move || shown.set(fewer.clone())))
        .child(does("back", move || shown.set(all.clone())))
        .child(text(move || format!("said:{}", said.get())))
}

#[component]
fn Login() -> impl IntoElement {
    let form = |labels: Signal<Vec<SharedString>>, said: Signal<String>| {
        let sent = move |e: &LoginFormEvent| if let LoginFormEvent::Submit(u, p, r) = e { said.set(format!("{u}/{p}/{r}")) };
        login_form().title("log in").labels(labels).submit("enter").on_submit(sent).into_element()
    };
    hides(form, &["user", "secret", "keep"], &[" ", " ", " "])
}

#[component]
fn Signup() -> impl IntoElement {
    let form = |labels: Signal<Vec<SharedString>>, said: Signal<String>| {
        let sent = move |SignupFormEvent::Submit(n, e, p): &SignupFormEvent| said.set(format!("{n}/{e}/{p}"));
        signup_form().title("sign up").labels(labels).submit("enter").on_submit(sent).into_element()
    };
    hides(form, &["user", "mail", "secret"], &[" ", " ", " "])
}

#[component]
fn Payment() -> impl IntoElement {
    let form = |labels: Signal<Vec<SharedString>>, said: Signal<String>| {
        let sent = move |PaymentCardFormEvent::Submit(n, d, c, h): &PaymentCardFormEvent| said.set(format!("{n}/{d}/{c}/{h}"));
        payment_card_form().title("card").labels(labels).submit("enter").on_submit(sent).into_element()
    };
    hides(form, &["user", "date", "code", "holder"], &[" ", " ", " ", " "])
}

/// Types into `fields`, hides them, sends, brings them back and sends again.
fn sends_nothing_hidden<C: Component>(fields: &[&str], keep: Option<&str>, nothing: &str)
where
    C::Props: Default,
{
    let (mut app, _) = start::<C>();
    for field in fields {
        app.type_text(&format!("label:{field}"), "12").unwrap();
    }
    if let Some(keep) = keep {
        press(&mut app, keep);
    }
    press(&mut app, "text:hide");
    press(&mut app, "text:enter");
    assert!(app.shows(&format!("said:{nothing}")), "{:?}", app.screen().texts());
}

#[test]
fn fields_that_go_are_not_sent() {
    sends_nothing_hidden::<Login>(&["user", "secret"], Some("label:keep"), "//false");
    sends_nothing_hidden::<Signup>(&["user", "mail", "secret"], None, "//");
    sends_nothing_hidden::<Payment>(&["user", "date", "code", "holder"], None, "///");
}

#[test]
fn fields_that_come_back_are_sent_as_they_show() {
    let (mut app, _) = start::<Login>();
    app.type_text("label:user", "op").unwrap();
    press(&mut app, "text:hide");
    press(&mut app, "text:back");
    press(&mut app, "text:enter");
    assert!(app.shows("said://false"), "{:?}", app.screen().texts());
}

#[component]
fn Listed() -> impl IntoElement {
    let fields = || dynamic_field_list().title("list").item_label("item {n}").items(words(&["a"]));
    view().child(fields().actions(words(&["remove"]))).child(fields().actions(words(&["drop"])).variant(DynamicFieldListVariant::Table))
}

#[test]
fn a_last_button_is_touched_on_the_screen() {
    let (app, seen) = start::<Listed>();
    for label in ["label:remove", "label:drop"] {
        let at = app.screen().layout(label).unwrap().unwrap().bounds;
        let end = at.origin.x + at.size.width + slop(&app, &seen, label).right;
        assert!(end <= app.screen().layout_nodes()[0].bounds.size.width, "{label} is touched up to {end:?}");
    }
}

/// `content` in a column a press on "wider" widens by 5 pt, from 240 pt.
fn widening(content: impl IntoElement) -> View {
    let wide = signal(240.0_f32);
    view().child(view().w(move || px(wide.get())).child(content)).child(does("wider", move || wide.update(|w| *w += 5.0)))
}

/// Label and link of the narrow sign-in form.
const SECRET: &str = "Password for production";

#[component]
fn ShortLink() -> impl IntoElement {
    widening(login_form().title("log in").labels(words(&["user", SECRET, "keep", "?"])).submit("enter"))
}

#[test]
fn a_short_link_keeps_clear_of_the_label() {
    let (mut app, _) = start::<ShortLink>();
    for _ in 0..30 {
        let nodes = app.screen().layout_nodes();
        let label = nodes.iter().find(|n| n.text.as_ref().is_some_and(|t| t.text.text == SECRET)).unwrap();
        let (at, link) = (label.bounds.origin, app.screen().layout("label:?").unwrap().unwrap().bounds);
        let one = AttributedText { text: SECRET.into(), spans: label.text.as_ref().unwrap().text.spans.clone(), ..AttributedText::default() };
        let long = ApproxTextEngine.measure(&ApproxTextEngine.prepare(&one), None).width;
        assert!(at.y + label.bounds.size.height <= link.origin.y || at.x + long <= link.origin.x, "{at:?} {long:?} {link:?}");
        press(&mut app, "text:wider");
    }
}

#[component]
fn Sent() -> impl IntoElement {
    let one = |loading: bool| form().title("project").submit("Submit settings").reset("Reset project").message("note").loading(loading);
    widening(view().child(one(false)).child(one(true)))
}

#[test]
fn sending_moves_no_button_to_another_line() {
    let (mut app, _) = start::<Sent>();
    for _ in 0..30 {
        let top = |name: &str, at: usize| app.screen().layout(&format!("label:{name} >> nth={at}")).unwrap().unwrap().bounds.origin.y;
        let apart = [0, 1].map(|at| top("Submit settings", at) - top("Reset project", at));
        assert_eq!(apart[0], apart[1], "the buttons part as the form is sent");
        press(&mut app, "text:wider");
    }
}
