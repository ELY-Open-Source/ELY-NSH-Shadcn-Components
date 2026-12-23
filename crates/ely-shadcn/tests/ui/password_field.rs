//! 0015 PasswordField: hidden until the eye is pressed; a new password has a strength bar (its scores: the unit test in the crate).

use ely_nsh_shadcn::{PasswordFieldVariant, password_field};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view().child(password_field().label("secret").reveal("show secret").variant(PasswordFieldVariant::New))
}

#[test]
fn the_eye_reveals_and_a_new_password_has_its_bar() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:secret >> nth=0", "Bench-04x").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().count("role:progressbar").unwrap(), 1);
    app.press("label:show secret").unwrap();
    assert!(app.settle());
    assert_eq!(app.screen().accessibility_state("label:show secret").unwrap().pressed, Some(nsh_core::Checked::True));
}
