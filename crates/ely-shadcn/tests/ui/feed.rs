//! 0152 Feed: posts list by author; the button for newer posts and the one for older ones report.

use ely_nsh_shadcn::feed;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(
            feed()
                .label("posts")
                .authors(vec!["mira".into()])
                .posts(vec!["bench 4 calibrated".into()])
                .times(vec!["2m".into()])
                .more("more")
                .fresh("{n} new")
                .unread(3)
                .on_reveal(move || said.update(|s| s.push('r')))
                .on_more(move || said.update(|s| s.push('m'))),
        )
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn keys_report() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("bench 4 calibrated"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:mira, 2m: bench 4 calibrated").unwrap());
    app.press("3 new").unwrap();
    app.press("more").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:rm"), "{:?}", app.screen().texts());
}

#[component]
fn Arriving() -> impl IntoElement {
    let shown = signal(1_usize);
    let posts = move || ["same words", "same words", "older"][3 - shown.get() - 1..].iter().map(|p| SharedString::from(*p)).collect::<Vec<_>>();
    let unread = move || 2 - shown.get().min(2) as u32;
    view().child(feed().label("posts").posts(posts).fresh("{n} new").unread(unread).on_reveal(move || shown.set(2)))
}

#[test]
fn newer_posts_take_the_place_of_their_button_even_with_the_same_words() {
    let (mut app, _) = start::<Arriving>();
    assert!(app.shows("1 new"), "{:?}", app.screen().texts());
    assert!(app.screen().matches("label:older").unwrap(), "a post without an author or a time is heard with their commas");
    app.press("1 new").unwrap();
    assert!(app.settle(), "the app never settled");
    assert_eq!(app.screen().texts().iter().filter(|t| **t == "same words").count(), 2, "{:?}", app.screen().texts());
    assert!(!app.shows("0 new") && !app.shows("1 new"), "{:?}", app.screen().texts());
}

#[component]
fn Wordless() -> impl IntoElement {
    feed().label("posts").posts(vec!["one".into()]).unread(3)
}

#[test]
fn a_feed_without_words_for_newer_posts_has_no_button() {
    assert!(start::<Wordless>().0.shows("one"));
}
