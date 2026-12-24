//! Menus, bars and conversations whose names, words and filters come and go keep what shows, what is told and what filters in step.

use ely_nsh_shadcn::*;
use nsh_core::prelude::{text, *};

use std::time::{Duration, SystemTime};

use crate::{past_width, shared_touches, start, start_desktop, start_on};

/// `words` as shared strings.
fn names<const N: usize>(words: [&'static str; N]) -> Vec<SharedString> {
    words.map(SharedString::from).to_vec()
}

/// A button that turns `on` over.
fn turn(on: Signal<bool>) -> impl IntoElement {
    button().label("turn").on_press(move || on.update(|o| *o = !*o))
}

#[component]
fn Filtered() -> impl IntoElement {
    let gone = signal(false);
    let log = activity_log().label("log").actors(names(["ann", "bo"])).actions(names(["shipped", "left"])).kinds(names(["deploy", "team"]));
    view().child(turn(gone)).child(log.labels(move || names(["all", if gone.get() { " " } else { "deploy" }, "team"])))
}

#[test]
fn a_filter_that_lost_its_word_filters_nothing() {
    let (mut app, _) = start::<Filtered>();
    app.press("label:deploy").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("shipped") && !app.shows("left"), "{:?}", app.screen().texts());
    for _ in 0..2 {
        app.press("label:turn").unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.shows("shipped") && app.shows("left"), "{:?}", app.screen().texts());
    }
}

#[component]
fn Searched() -> impl IntoElement {
    let gone = signal(false);
    view().child(turn(gone)).child(conversation_list().label("inbox").names(names(["rack", "firmware"])).labels(move || names([if gone.get() { " " } else { "search" }])))
}

#[test]
fn a_search_field_that_is_gone_narrows_nothing() {
    let (mut app, _) = start::<Searched>();
    app.type_text("label:search", "rack").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("firmware"), "{:?}", app.screen().texts());
    for _ in 0..2 {
        app.press("label:turn").unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.shows("rack") && app.shows("firmware"), "{:?}", app.screen().texts());
    }
}

#[component]
fn Kinds() -> impl IntoElement {
    let gone = signal(false);
    let find = spotlight().label("search").results(vec![names(["web"]), names(["rollbacks"])]).variant(SpotlightVariant::List);
    view().child(turn(gone)).child(find.categories(move || names([if gone.get() { " " } else { "projects" }, "guides"])))
}

#[test]
fn a_kind_that_lost_its_button_narrows_nothing_when_it_is_back() {
    let (mut app, _) = start::<Kinds>();
    app.press("label:projects").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.shows("rollbacks"), "{:?}", app.screen().texts());
    for _ in 0..2 {
        app.press("label:turn").unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.shows("web") && app.shows("rollbacks"), "{:?}", app.screen().texts());
    }
}

#[component]
fn OneWord() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(call_controls().label("call").labels(names(["mute", " "])).on_mute(move |on: &bool| said.set(format!("mute {on}"))))
        .child(video_grid().label("grid").names(names(["ada"])).labels(names(["", "", "pin", " "])).on_pin(move |e: &VideoGridEvent| said.set(format!("{e:?}"))))
}

#[test]
fn what_was_turned_on_can_be_turned_off_without_a_word_for_it() {
    let (mut app, _) = start::<OneWord>();
    for (press, told) in [("label:mute", "said:mute true"), ("label:mute", "said:mute false"), ("label:pin ada", "said:Pin(0, true)"), ("label:pin ada", "said:Pin(0, false)")] {
        app.press(press).unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.shows(told), "{told}: {:?}", app.screen().texts());
    }
}

#[component]
fn FirstRoleNameless() -> impl IntoElement {
    let said = signal(String::new());
    view().child(text(move || format!("said:{}", said.get()))).child(
        invite_dialog()
            .title("invite")
            .labels(names(["email", "", " ", "editor", "admin", "role", "send {n}", "", "bad", "listed"]))
            .variant(InviteDialogVariant::Inline)
            .on_send(move |e: &InviteDialogEvent| said.set(format!("{e:?}"))),
    )
}

#[test]
fn the_role_sent_is_the_one_marked() {
    let (mut app, _) = start::<FirstRoleNameless>();
    app.type_text("label:email", "a@b.co\n").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:send 1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Send(\"a@b.co\", 1)"), "{:?}", app.screen().texts());
}

#[component]
fn Counted() -> impl IntoElement {
    view()
        .child(steps_nav().label("steps").steps(names([" ", "clock", "verify"])).current(1_u32).step("step {n} of {total}: {step}"))
        .child(table_of_contents().title("contents").headings(names([" ", "start", "end"])).variant(TableOfContentsVariant::Numbered))
        .child(presence_avatars().label("here").names(names(["ann", " ", "bo", "cy"])).max(1_u32).labels(names(["", "", "", "", " ", "show {n} more"])))
}

#[test]
fn what_has_no_name_is_not_counted() {
    let (app, _) = start::<Counted>();
    for said in ["label:step 1 of 2: clock", "label:step 2 of 2: verify", "label:show 2 more"] {
        assert!(app.screen().matches(said).unwrap(), "{said}: {:?}", app.screen().texts());
    }
    assert!(!app.shows("3"), "{:?}", app.screen().texts());
}

#[component]
fn Thread() -> impl IntoElement {
    view()
        .child(comment_thread().label("review").authors(names(["x", "ann", "bo", "cy", "di"])).comments(names([" ", "opened", "one", "two", "three"])).labels(names(["", "", "", "", "", "{n} older"])))
        .child(chat_thread().label("chat").authors(names(["eve", "eve", "eve"])).messages(names(["hey", " ", "there"])).me("me"))
}

#[test]
fn a_thread_starts_and_folds_at_the_comments_that_say_something() {
    let (app, _) = start::<Thread>();
    assert!(app.shows("opened") && app.shows("1 older") && !app.shows("one") && app.shows("two") && app.shows("three"), "{:?}", app.screen().texts());
    let named = app.screen().texts().into_iter().filter(|t| *t == "eve").count();
    assert_eq!(named, 1, "one author's run is broken by an empty message: {:?}", app.screen().texts());
}

#[component]
fn Unreachable() -> impl IntoElement {
    view()
        .child(mega_menu().label("site").triggers(names(["none", "docs"])).columns(vec![names(["a"]), names(["b"])]).links(vec![names([" "]), names(["start"])]))
        .child(menu().label("empty menu").trigger("actions").items(vec![names([" "])]))
        .child(menu_bar().label("bar").menus(names(["file", "edit"])).items(vec![names([" "]), names(["undo"])]))
        .child(dropdown_menu().label("empty choice").trigger("region").items(names([" "])))
        .child(hamburger_menu().open("empty places").items(names([" "])))
        .child(app_switcher().label("empty apps").apps(names([" "])))
}

#[test]
fn a_button_that_would_open_nothing_is_not_there() {
    let (app, _) = start::<Unreachable>();
    assert!(app.shows("docs") && app.shows("edit"), "{:?}", app.screen().texts());
    for gone in ["none", "actions", "file", "region"] {
        assert!(!app.shows(gone), "{gone}: {:?}", app.screen().texts());
    }
    let shown = |label: &str| app.screen().layout(&format!("label:{label}")).unwrap().is_some_and(|b| b.bounds.size.height > px(0.0));
    assert!(!shown("empty places") && !shown("empty apps"));
}

#[component]
fn Beside() -> impl IntoElement {
    menu_bar().label("bar").menus(names(["file", " ", "edit"])).items(vec![names(["new"]), names(["never"]), names(["undo"])])
}

#[test]
fn the_arrow_keys_pass_over_a_nameless_menu() {
    let mut app = start_desktop::<Beside>();
    app.set_environment("linux", |e| e.os = nsh_core::platform::Os::Linux).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("right").unwrap();
    app.wait(std::time::Duration::from_millis(400)).unwrap();
    assert!(app.shows("undo") && !app.shows("never"), "{:?}", app.screen().texts());
}

#[component]
fn Reopened() -> impl IntoElement {
    ely_nsh_shadcn::tabs().label("t").tabs(names([" ", "a", "b"])).panels(names(["none", "text of a", "text of b"])).close("close {tab}").add("reopen")
}

#[test]
fn a_nameless_tab_is_not_the_one_opened_again() {
    let (mut app, _) = start::<Reopened>();
    app.press("label:close b").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:reopen").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("text of b"), "{:?}", app.screen().texts());
}

#[component]
fn NamelessCaller() -> impl IntoElement {
    video_grid().label("grid").names(names([" ", "bo"])).sources(names(["a.mp4", " "])).labels(names(["", "", "pin"]))
}

#[test]
fn a_video_without_a_name_is_still_there() {
    let (app, _) = start::<NamelessCaller>();
    assert!(app.screen().matches("label:pin").unwrap() && app.screen().matches("label:pin bo").unwrap());
}

#[component]
fn Unclosable() -> impl IntoElement {
    share_sheet().title("share").open(true).link("https://x.example/a")
}

#[test]
fn a_sheet_without_a_word_for_closing_has_no_nameless_button() {
    start::<Unclosable>();
}

#[component]
fn Crowded() -> impl IntoElement {
    let long = ["a menu with a long name", "another with a long name", "a third one"];
    view()
        .w(PHONE)
        .p(px(16.0))
        .gap(px(48.0))
        .child(composer().label("c").labels(names(["send", "attach", "emoji", "", "send it"])))
        .child(composer().label("d").labels(names(["send", "attach", "emoji", "", "send it"])).variant(ComposerVariant::Card))
        .child(nav_bar().label("n").items(names(["overview", "deployments", "domains", "settings"])).back("back").menu("menu").search("search"))
        .children((1..9).map(|n| reaction_bar().label("r").emojis(vec!["x".into(); n]).labels(names(["react"]))).collect::<Vec<_>>())
        .child(mega_menu().label("m").triggers(names(long)).columns(vec![names(["a"]), names(["b"]), names(["c"])]).links(vec![names(["l"]), names(["l"]), names(["l"])]))
        .child(comment_thread().label("t").authors(names(["ann"])).comments(names(["hello"])).labels(names(["reply to this comment", "resolve this thread"])))
}

#[test]
fn a_touch_lands_on_one_button_alone() {
    let (_, seen) = start::<Crowded>();
    let shared = shared_touches(&seen.lock().unwrap());
    assert!(shared.is_empty(), "{shared:?}");
}

/// The narrowest phone.
const PHONE: Points = Points(320.0);

/// Room for six short names, but not for six touch targets.
const TIGHT: Points = Points(300.0);

#[component]
fn ShortSections() -> impl IntoElement {
    view().w(TIGHT).child(nav_bar().label("n").items(names(["i", "j", "l", "f", "t", "r"])).menu("menu"))
}

#[test]
fn sections_with_short_names_fold_before_they_leave_the_screen() {
    let (app, seen) = start::<ShortSections>();
    let past = past_width(&app, &seen.lock().unwrap(), TIGHT);
    assert!(past.is_empty() && app.screen().matches("label:menu").unwrap(), "{past:?}");
}

#[component]
fn Retracted() -> impl IntoElement {
    let extra = signal(0_usize);
    let lines = move || (0..60 + extra.get()).map(|i| SharedString::from(format!("line {i}"))).collect::<Vec<_>>();
    view()
        .child(button().label("two come").on_press(move || extra.set(2)))
        .child(button().label("two go").on_press(move || extra.set(0)))
        .child(chat_thread().label("chat").authors(vec!["bo".into(); 62]).messages(lines).labels(names(["", "", "", "", "{n} new", "jump"])))
}

#[test]
fn messages_taken_back_are_no_longer_new() {
    let (mut app, _) = start::<Retracted>();
    app.wheel("text:line 59", nsh_core::Point::new(px(0.0), px(-900.0))).unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:two come").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("2 new"), "{:?}", app.screen().texts());
    app.press("label:two go").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:jump").unwrap(), "{:?}", app.screen().texts());
}

#[component]
fn Refilled() -> impl IntoElement {
    let more = signal(false);
    let lines = move || (if more.get() { 7..61 } else { 10..60 }).map(|i| SharedString::from(format!("line {i}"))).collect::<Vec<_>>();
    view()
        .child(turn(more))
        .child(chat_thread().label("chat").authors(vec!["bo".into(); 54]).messages(lines).labels(names(["", "", "", "", "{n} new", "jump"])))
}

#[test]
fn older_messages_that_load_as_one_comes_are_not_new() {
    let (mut app, _) = start::<Refilled>();
    app.wheel("text:line 59", nsh_core::Point::new(px(0.0), px(-900.0))).unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:turn").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("1 new"), "{:?}", app.screen().texts());
}

#[component]
fn LostWords() -> impl IntoElement {
    let (gone, said) = (signal(false), signal(String::new()));
    let kept = move |word: &'static str| if gone.get() { " " } else { word };
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(turn(gone))
        .child(call_controls().label("call").labels(move || names([kept("mute"), "unmute"])).on_mute(move |on: &bool| said.set(format!("mute {on}"))))
        .child(video_grid().label("grid").names(names(["ada"])).labels(move || names(["", "", kept("pin"), "unpin"])).on_pin(move |e: &VideoGridEvent| said.set(format!("{e:?}"))))
}

#[test]
fn what_was_turned_on_can_be_turned_off_once_the_word_for_on_is_gone() {
    let (mut app, _) = start::<LostWords>();
    for press in ["label:mute", "label:pin ada", "label:turn"] {
        app.press(press).unwrap();
        assert!(app.settle(), "the app never settled");
    }
    for (press, told) in [("label:unmute", "said:mute false"), ("label:unpin ada", "said:Pin(0, false)")] {
        app.press(press).unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(app.shows(told), "{told}: {:?}", app.screen().texts());
        assert!(!app.screen().matches(press).unwrap(), "{press} is off and has no word");
    }
}

#[component]
fn Beheaded() -> impl IntoElement {
    let gone = signal(false);
    view().child(turn(gone)).child(ely_nsh_shadcn::tabs().label("t").tabs(move || names(["a", "b", if gone.get() { " " } else { "c" }])).close("close {tab}").add("reopen"))
}

#[test]
fn a_closed_tab_stays_closed_when_another_loses_its_name() {
    let (mut app, _) = start::<Beheaded>();
    app.press("label:close b").unwrap();
    assert!(app.settle(), "the app never settled");
    for _ in 0..2 {
        app.press("label:turn").unwrap();
        assert!(app.settle(), "the app never settled");
        assert!(!app.screen().matches("label:close b").unwrap() && app.screen().enabled("label:reopen").unwrap(), "{:?}", app.screen().texts());
    }
}

/// `entry` for a second, then nothing for a second, then `entry` again.
pub(crate) fn blinking(entry: &'static str) -> Signal<Vec<SharedString>> {
    let items = signal(names([entry]));
    set_timeout(Duration::from_secs(1), move || items.set(names([" "])));
    set_timeout(Duration::from_secs(2), move || items.set(names([entry])));
    items
}

#[component]
fn BlinkingApps() -> impl IntoElement {
    app_switcher().label("popup").apps(blinking("entry")).current(9_u32)
}

#[component]
fn BlinkingChoices() -> impl IntoElement {
    dropdown_menu().label("popup").items(blinking("entry")).value(9_u32)
}

#[component]
fn BlinkingSorts() -> impl IntoElement {
    sort_menu().label("popup").trigger("popup").keys(blinking("entry")).ascending("up").descending("down")
}

#[component]
fn BlinkingActions() -> impl IntoElement {
    let items = blinking("entry");
    menu().label("popup").trigger("open").items(move || vec![items.get()])
}

/// Fails where the popup of `C` shows again by itself once its entries are back.
pub(crate) fn stays_shut<C: Component>(entry: &str)
where
    C::Props: Default,
{
    let (mut app, _) = start_on::<C>(nsh_core::time::Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    app.press("label:popup").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows(entry), "it opens: {:?}", app.screen().texts());
    app.run_for(Duration::from_secs(3)).unwrap();
    assert!(!app.shows(entry), "{}: {:?}", std::any::type_name::<C>(), app.screen().texts());
}

#[test]
fn the_apps_do_not_open_by_themselves() {
    stays_shut::<BlinkingApps>("entry");
}

#[test]
fn the_choices_do_not_open_by_themselves() {
    stays_shut::<BlinkingChoices>("entry");
}

#[test]
fn the_sort_orders_do_not_open_by_themselves() {
    stays_shut::<BlinkingSorts>("down");
}

#[test]
fn the_actions_do_not_open_by_themselves() {
    stays_shut::<BlinkingActions>("entry");
}

#[component]
fn HeadlessRoles() -> impl IntoElement {
    let said = signal(String::new());
    view().child(text(move || format!("said:{}", said.get()))).child(
        invite_dialog().title("invite").labels(names(["email", "", "", "", "admin", " ", "send {n}"])).variant(InviteDialogVariant::Inline).on_send(move |e: &InviteDialogEvent| said.set(format!("{e:?}"))),
    )
}

#[test]
fn a_role_nobody_could_see_is_not_sent() {
    let (mut app, _) = start::<HeadlessRoles>();
    app.type_text("label:email", "a@b.co\n").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:send 1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Send(\"a@b.co\", 0)"), "{:?}", app.screen().texts());
}
