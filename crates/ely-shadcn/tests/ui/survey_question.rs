//! 0139 SurveyQuestion: a single answer replaces, several answers add up, a scale step reports and steps by arrow; screen readers hear the checks; the chosen step keeps its fill under the pointer.

use ely_nsh_shadcn::{SurveyQuestionVariant, survey_question};
use nsh_core::{Checked, platform::Os, prelude::*};

use crate::{blank_lines, start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let (one, many, step) = (signal(String::new()), signal(String::new()), signal(String::new()));
    let join = |v: &Vec<u32>| v.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
    view()
        .child(survey_question().question("clock").options(vec!["tcxo".into(), "adat".into()]).progress("1 of 3").required("required").on_change(move |v: &Vec<u32>| one.set(join(v))))
        .child(survey_question().question("buses").options(vec!["main".into(), "cue".into()]).variant(SurveyQuestionVariant::Multi).on_change(move |v: &Vec<u32>| many.set(join(v))))
        .child(survey_question().question("feel").options(vec!["light".into(), "firm".into()]).variant(SurveyQuestionVariant::Scale).error("answer it").invalid(true).on_change(move |v: &Vec<u32>| step.set(join(v))))
        .child(text(move || format!("one:{} many:{} step:{}", one.get(), many.get(), step.get())))
}

#[test]
fn answers_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("answer it") && app.shows("required"), "{:?}", app.screen().texts());
    app.press("label:tcxo").unwrap();
    app.press("label:adat").unwrap();
    app.press("label:cue").unwrap();
    app.press("label:main").unwrap();
    app.press("label:3").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("one:1 many:0,1 step:2"), "{:?}", app.screen().texts());
    app.press("label:cue").unwrap();
    assert!(app.settle());
    assert!(app.shows("one:1 many:0 step:2"), "{:?}", app.screen().texts());
}

#[test]
fn screen_readers_hear_what_is_chosen() {
    let (mut app, _) = start::<Probe>();
    let checked = |app: &nsh_testing::Headless, selector: &str| app.screen().accessibility_state(selector).unwrap().checked;
    assert_eq!(checked(&app, "role:radio[tcxo]"), Some(Checked::False), "nothing is chosen at first");
    app.press("label:adat").unwrap();
    app.press("label:cue").unwrap();
    assert!(app.settle());
    assert_eq!(["role:radio[tcxo]", "role:radio[adat]", "role:checkbox[main]", "role:checkbox[cue]"].map(|s| checked(&app, s)), [Checked::False, Checked::True, Checked::False, Checked::True].map(Some));
}

#[component]
fn Scale() -> impl IntoElement {
    let step = signal(String::new());
    view()
        .child(survey_question().question("feel").variant(SurveyQuestionVariant::Scale).on_change(move |v: &Vec<u32>| step.set(format!("{v:?}"))))
        .child(text(move || format!("step:{}", step.get())))
}

#[test]
fn arrows_step() {
    let (mut app, _) = start::<Scale>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("right").unwrap();
    app.press_key("right").unwrap();
    app.press_key("left").unwrap();
    app.press_key("left").unwrap();
    app.press_key("left").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("step:[4]"), "{:?}", app.screen().texts());
}

#[test]
fn a_chosen_step_keeps_its_fill_under_the_pointer() {
    let mut app = start_desktop::<Scale>();
    app.press("label:3").unwrap();
    assert!(app.settle());
    app.hover("label:1").unwrap();
    assert!(app.settle());
    let step = format!("view:{}", app.screen().press_target("label:3").unwrap().unwrap());
    let resting = app.screen().view_style(&step).unwrap().unwrap().background_color;
    app.hover("label:3").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().view_style(&step).unwrap().unwrap().background_color, resting, "a gray fill covers the chosen step's under the pointer, under its light text");
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(survey_question().question("feel").required("required").variant(SurveyQuestionVariant::Scale).invalid(true))
}

#[test]
fn a_scale_without_words_leaves_no_lines() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blank_lines(&app)), (0, 0), "{:?}", app.screen().texts());
}
