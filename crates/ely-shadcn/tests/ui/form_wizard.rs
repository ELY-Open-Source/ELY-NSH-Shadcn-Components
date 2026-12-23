//! 0125 FormWizard: next walks the steps, back returns, the last step's key finishes.

use ely_nsh_shadcn::form_wizard;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let (at, done) = (signal(0_u32), signal(false));
    view()
        .child(
            form_wizard()
                .steps(vec!["id".into(), "net".into(), "cal".into()])
                .next("next")
                .back("back")
                .finish("register")
                .step_label("step {n} of {total}: {name}")
                .child(text("fields"))
                .on_change(move |i: &u32| at.set(*i))
                .on_finish(move || done.set(true)),
        )
        .child(text(move || format!("at:{} done:{}", at.get(), done.get())))
}

#[test]
fn walks_and_finishes() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:step 1 of 3: id").unwrap());
    for _ in 0..2 {
        app.press("next").unwrap();
        assert!(app.settle(), "the app never settled");
    }
    assert!(app.shows("at:2 done:false"), "{:?}", app.screen().texts());
    app.press("back").unwrap();
    assert!(app.settle());
    app.press("next").unwrap();
    assert!(app.settle());
    app.press("register").unwrap();
    assert!(app.settle());
    assert!(app.shows("at:2 done:true"), "{:?}", app.screen().texts());
}
