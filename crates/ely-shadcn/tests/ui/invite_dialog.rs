//! 0278 InviteDialog: bad and repeated addresses are refused; good ones become chips and go out together.

use ely_nsh_shadcn::{InviteDialogVariant, invite_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            invite_dialog()
                .title("invite")
                .labels(vec!["email".into(), "name@x.example".into(), "viewer".into(), "editor".into(), "admin".into(), "role".into(), "send {n}".into(), "cancel".into(), "bad address".into(), "listed".into(), "remove {email}".into()])
                .variant(InviteDialogVariant::Inline)
                .on_send(move |e: &ely_nsh_shadcn::InviteDialogEvent| said.set(format!("{e:?}"))),
        )
}

#[test]
fn a_bad_address_is_refused() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:email", "nope\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("bad address"), "{:?}", app.screen().texts());
}

#[test]
fn a_repeated_address_is_refused() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:email", "a@b.co\n").unwrap();
    app.type_text("label:email", "a@b.co\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("listed"), "{:?}", app.screen().texts());
}

#[test]
fn chips_go_out_with_the_role() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:email", "a@b.co\n").unwrap();
    app.type_text("label:email", "c@d.io,").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:remove c@d.io").unwrap());
    app.press("text:editor").unwrap();
    app.press("text:send 2").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Send(\"a@b.co,c@d.io\", 1)"), "{:?}", app.screen().texts());
}

#[component]
fn Roleless() -> impl IntoElement {
    invite_dialog().title("invite").labels(vec!["email".into(), "".into(), "".into(), "".into(), "".into(), "role".into()]).variant(InviteDialogVariant::Inline)
}

#[test]
fn a_heading_without_roles_is_not_there() {
    let (app, _) = start::<Roleless>();
    assert!(!app.shows("role"), "{:?}", app.screen().texts());
}

#[test]
fn a_comma_never_gets_into_an_address_and_a_name_like_a_placeholder_stays() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:email", "a,b@c.co\n").unwrap();
    assert!(app.settle());
    assert!(app.shows("bad address") && !app.shows("send 1"), "{:?}", app.screen().texts());
}

#[test]
fn an_address_that_reads_like_a_placeholder_is_removed_by_its_name() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:email", "{label}@b.co\n").unwrap();
    assert!(app.settle());
    assert!(app.screen().matches("label:remove {label}@b.co").unwrap(), "{:?}", app.screen().texts());
}
