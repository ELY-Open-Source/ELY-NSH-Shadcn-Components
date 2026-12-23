//! 0269 ChatThread: own messages carry delivery, others their author; the log look reads as console lines.

use ely_nsh_shadcn::{ChatThreadVariant, chat_thread};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let thread = move |variant: ChatThreadVariant| {
        chat_thread()
            .label("thread")
            .authors(vec!["bo".into(), "ada".into(), "ada".into()])
            .messages(vec!["one".into(), "two".into(), "three".into()])
            .times(vec!["09:00".into(), "09:01".into(), "09:02".into()])
            .me("ada")
            .labels(vec!["today".into(), "sent".into(), "delivered".into(), "read".into(), "{n} new".into(), "jump".into()])
            .variant(variant)
    };
    view().child(thread(ChatThreadVariant::Default)).child(thread(ChatThreadVariant::Compact))
}

#[test]
fn own_messages_show_delivery_and_others_their_author() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:bo, 09:00: one").unwrap());
    assert!(app.screen().matches("label:09:01: two: read").unwrap());
    assert!(app.screen().matches("label:09:02: three: delivered").unwrap());
    assert!(app.shows("today"), "{:?}", app.screen().texts());
}

#[test]
fn the_log_reads_time_author_and_text() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.screen().matches("label:09:00 bo: one").unwrap());
}
