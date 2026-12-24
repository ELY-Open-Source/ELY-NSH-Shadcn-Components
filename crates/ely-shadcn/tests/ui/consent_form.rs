//! 0140 ConsentForm: accept waits for the required box; terms that fit count as read, longer ones must be scrolled to their end; new terms start over; accept reports the optional box.

use ely_nsh_shadcn::consent_form;
use nsh_core::prelude::*;

use crate::{blanks, start};

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            consent_form()
                .title("license")
                .terms(vec!["one term".into()])
                .required("i accept")
                .optional("send logs")
                .accept("accept")
                .decline("decline")
                .hint("scroll to the end")
                .on_accept(move |o: &bool| said.set(format!("accept {o}")))
                .on_decline(move || said.set("decline".into())),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn accepts_after_the_box() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().enabled("text:accept").unwrap());
    app.press("label:i accept").unwrap();
    app.press("label:send logs").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("accept").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:accept true"), "{:?}", app.screen().texts());
    app.press("decline").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:decline"));
}

#[component]
fn Long() -> impl IntoElement {
    let terms = signal((0..24).map(|n| SharedString::from(format!("term {n}"))).collect::<Vec<_>>());
    view()
        .child(consent_form().title("license").terms(terms).required("i accept").accept("accept").decline("decline").hint("scroll to the end"))
        .child(text("newer").focusable(false).on_press(move || terms.update(|t| t.push("one more".into()))).p(px(16.0)))
}

#[test]
fn long_terms_are_read_by_scrolling_to_their_end() {
    let (mut app, _) = start::<Long>();
    let open = |app: &nsh_testing::Headless| app.screen().enabled("label:i accept").unwrap();
    app.scroll("role:region[license]", px(100.0)).unwrap();
    assert!(app.settle());
    assert!(!open(&app), "the box opens before the end");
    app.scroll("role:region[license]", px(2000.0)).unwrap();
    assert!(app.settle());
    assert!(open(&app));
    app.press("label:i accept").unwrap();
    assert!(app.settle());
    assert!(app.screen().enabled("text:accept").unwrap());
    app.press("text:newer").unwrap();
    assert!(app.settle());
    assert!(!open(&app) && !app.screen().enabled("text:accept").unwrap(), "new terms count as read");
}

#[component]
fn Bare() -> impl IntoElement {
    view().child(consent_form().title("license").terms(vec!["one term".into()]))
}

#[test]
fn without_labels_there_are_no_controls() {
    let (app, _) = start::<Bare>();
    assert_eq!((app.screen().count("role:button").unwrap(), blanks(&app)), (0, 0), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("role:checkbox").unwrap(), 0);
}
