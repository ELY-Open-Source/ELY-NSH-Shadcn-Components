//! 0088 Avatar: the initials come from the first two words of the name; a photo that fails leaves them, a name without letters shows a figure.

use ely_nsh_shadcn::{Size, avatar};
use nsh_core::{ViewKind, prelude::*};
use nsh_testing::Headless;

use crate::start;

fn count(app: &Headless, kind: ViewKind) -> usize {
    app.screen().layout_nodes().iter().filter(|n| n.kind == kind).count()
}

#[component]
fn Probe() -> impl IntoElement {
    view().child(avatar().name("mira van tanaka").src("asset:/mira.png"))
}

#[test]
fn shows_the_initials() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("MV"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("role:image[mira van tanaka]").unwrap());
    assert_eq!(count(&app, ViewKind::Image), 1);
    app.fail_images("asset:/mira.png").unwrap();
    assert!(app.shows("MV"), "{:?}", app.screen().texts());
    assert_eq!(count(&app, ViewKind::Image), 0);
}

#[component]
fn Small() -> impl IntoElement {
    view().child(avatar().name("mira van tanaka").size(Size::Small))
}

#[test]
fn a_small_one_has_room_for_one_initial() {
    let (app, _) = start::<Small>();
    assert!(app.shows("M") && app.screen().matches("role:image[mira van tanaka]").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Nameless() -> impl IntoElement {
    view().child(avatar().name(" "))
}

#[test]
fn a_blank_name_shows_a_figure() {
    let (app, _) = start::<Nameless>();
    assert_eq!(count(&app, ViewKind::Canvas), 1);
}
