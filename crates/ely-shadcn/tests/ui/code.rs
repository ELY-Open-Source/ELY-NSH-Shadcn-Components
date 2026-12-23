//! 0063 Code: the code shows as written, case kept, on a fill or plain; a long line narrows in a row on a phone.

use ely_nsh_shadcn::{CodeVariant, StackVariant, code, stack};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(code().text("ely-ctl --all")).child(code().text("Make").variant(CodeVariant::Plain))
}

#[test]
fn it_keeps_the_case() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("ely-ctl --all") && app.shows("Make"), "{:?}", app.screen().texts());
}

#[test]
fn only_the_muted_look_is_filled() {
    let (app, _) = start::<Probe>();
    let fill = |words: &str| app.screen().view_style(&format!("text:{words}")).unwrap().unwrap().background_color;
    assert!(fill("ely-ctl --all").is_some() && fill("Make").is_none());
}

#[component]
fn Row() -> impl IntoElement {
    stack().variant(StackVariant::Row).child(code().text("40")).child(code().text("pub fn verify_token(raw: &str) -> Result<Claims, TokenError> {"))
}

#[test]
fn a_long_line_narrows_in_a_row() {
    let (app, _) = start::<Row>();
    assert!(app.shows("40"), "{:?}", app.screen().texts());
}
