//! 0270 MessageBubble: screen readers hear author, time, text and the delivery word.

use ely_nsh_shadcn::{MessageBubbleVariant, message_bubble};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(message_bubble().text("hello").author("ada").time("09:41"))
        .child(message_bubble().text("on it").time("09:42").statuses(vec!["sent".into(), "delivered".into(), "read".into()]).status(3u32).variant(MessageBubbleVariant::Outgoing))
        .child(message_bubble().text("renamed").variant(MessageBubbleVariant::System))
}

#[test]
fn reads_author_time_text_and_delivery() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:ada, 09:41: hello").unwrap());
    assert!(app.screen().matches("label:09:42: on it: read").unwrap());
    assert!(app.shows("renamed"), "{:?}", app.screen().texts());
}

#[component]
fn Timeless() -> impl IntoElement {
    message_bubble().text("hello ".repeat(100))
}

#[test]
fn without_a_time_nothing_stands_beside_the_bubble() {
    let (app, _) = start::<Timeless>();
    let words = app.screen().layout_nodes().into_iter().find(|n| n.text.is_some()).unwrap().bounds;
    let widest = crate::SCREEN.width.0 * 0.88 - ely_nsh_shadcn::tokens::space::S3.0 * 2.0;
    assert!((words.size.width.0 - widest).abs() < 1.0, "{words:?} is not {widest} wide");
}
