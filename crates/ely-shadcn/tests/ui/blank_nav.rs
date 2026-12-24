//! Menus, bars and conversations whose optional words are a single space have no control for them, those of which nothing is left have none at all, and long words keep to a narrow phone.

use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

use ely_nsh_shadcn::*;
use nsh_core::prelude::*;

use crate::{LONG_LABEL, blanks, past_width, shared_touches, start};

/// The narrowest phone.
const PHONE: Points = Points(320.0);

/// `n` times `word`.
fn words(word: &'static str, n: usize) -> Vec<SharedString> {
    vec![word.into(); n]
}

/// Every navigation and conversation component with `word` for each optional text, `item` for each entry of its lists and `must` for its name.
fn all(word: &'static str, item: &'static str, must: &'static str) -> Vec<(&'static str, AnyElement)> {
    let two = || -> Vec<SharedString> { vec![item.into(), " ".into()] };
    let grid = || vec![two(), words(" ", 1)];
    // Keys have somewhere to go from the first.
    let found = || vec![vec![item.into(), " ".into(), item.into()], words(" ", 1)];
    let mut all = vec![];
    for variant in [ActivityLogVariant::Default, ActivityLogVariant::Compact] {
        all.push(("activity_log", activity_log().label(must).actors(two()).actions(two()).kinds(words(word, 2)).times(words(word, 2)).labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [ActivityLogVariant::Default, ActivityLogVariant::Compact] {
        all.push(("activity_log empty", activity_log().label(must).labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [AppSwitcherVariant::Grid, AppSwitcherVariant::List] {
        all.push(("app_switcher", app_switcher().label(must).apps(two()).descriptions(words(word, 2)).open(word).variant(variant).into_element()));
    }
    for variant in [CallControlsVariant::Default, CallControlsVariant::Floating] {
        all.push(("call_controls", call_controls().label(must).labels(words(word, 9)).variant(variant).into_element()));
    }
    for variant in [ChatThreadVariant::Default, ChatThreadVariant::Compact] {
        all.push(("chat_thread", chat_thread().label(must).authors(words(word, 2)).messages(two()).times(words(word, 2)).me("me").labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [CommandPaletteVariant::Modal, CommandPaletteVariant::Inline] {
        all.push(("command_palette", command_palette().label(must).trigger(word).placeholder(word).groups(words(word, 2)).commands(found()).shortcuts(vec![words(word, 2)]).empty(word).variant(variant).into_element()));
    }
    for variant in [CommentThreadVariant::Default, CommentThreadVariant::Margin] {
        all.push(("comment_thread", comment_thread().label(must).authors(words(word, 4)).comments(vec![item.into(), item.into(), " ".into(), item.into()]).times(words(word, 4)).labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [ComposerVariant::Default, ComposerVariant::Card] {
        all.push(("composer", composer().label(must).placeholder(word).max(20_u32).labels(words(word, 5)).variant(variant).into_element()));
    }
    for variant in [ConversationListVariant::Default, ConversationListVariant::Compact] {
        all.push(("conversation_list", conversation_list().label(must).names(two()).previews(words(word, 2)).times(words(word, 2)).unread(vec![2, 2]).marks(vec![3, 0]).labels(words(word, 5)).variant(variant).into_element()));
    }
    for variant in [ConversationListVariant::Default, ConversationListVariant::Compact] {
        all.push(("conversation_list empty", conversation_list().label(must).labels(words(word, 5)).variant(variant).into_element()));
    }
    for variant in [DropdownMenuVariant::Outline, DropdownMenuVariant::Ghost] {
        all.push(("dropdown_menu", dropdown_menu().label(must).trigger(word).items(two()).variant(variant).into_element()));
    }
    for variant in [HamburgerMenuVariant::Drawer, HamburgerMenuVariant::Panel] {
        all.push(("hamburger_menu", hamburger_menu().open(must).close(word).items(two()).footer(word).variant(variant).into_element()));
    }
    for variant in [InviteDialogVariant::Inline] {
        all.push(("invite_dialog", invite_dialog().title(must).body(word).labels(words(word, 11)).variant(variant).into_element()));
    }
    for variant in [MegaMenuVariant::Default, MegaMenuVariant::Columns] {
        all.push(("mega_menu", mega_menu().label(must).triggers(two()).columns(vec![two()]).links(grid()).notes(vec![words(word, 2)]).feature(words(word, 3)).variant(variant).into_element()));
    }
    for variant in [MenuVariant::Button, MenuVariant::Context] {
        all.push(("menu", menu().label(must).trigger(word).groups(words(word, 2)).items(grid()).shortcuts(vec![words(word, 2)]).variant(variant).into_element()));
    }
    for variant in [MenuBarVariant::Default, MenuBarVariant::Ghost] {
        all.push(("menu_bar", menu_bar().label(must).menus(two()).items(grid()).shortcuts(vec![words(word, 2)]).variant(variant).into_element()));
    }
    for variant in [MessageBubbleVariant::Incoming, MessageBubbleVariant::Outgoing, MessageBubbleVariant::System] {
        all.push(("message_bubble", message_bubble().text(must).author(word).time(word).statuses(words(word, 3)).status(2_u32).variant(variant).into_element()));
    }
    for variant in [NavBarVariant::Default, NavBarVariant::Line] {
        all.push(("nav_bar", nav_bar().label(must).title(word).items(two()).menu(word).search(word).back(word).variant(variant).into_element()));
    }
    for variant in [PresenceAvatarsVariant::Default, PresenceAvatarsVariant::List] {
        all.push(("presence_avatars", presence_avatars().label(must).names(vec![item.into(), " ".into(), item.into()]).labels(words(word, 6)).max(1_u32).variant(variant).into_element()));
    }
    for variant in [ReactionBarVariant::Default, ReactionBarVariant::Quiet] {
        all.push(("reaction_bar", reaction_bar().label(must).emojis(vec![if item.trim().is_empty() { " " } else { "A" }.into(), " ".into()]).counts(vec![2, 2]).mine(vec![0]).labels(words(word, 3)).variant(variant).into_element()));
    }
    for variant in [SegmentedNavVariant::Default, SegmentedNavVariant::Ghost] {
        all.push(("segmented_nav", segmented_nav().label(must).items(two()).counts(words(word, 2)).variant(variant).into_element()));
    }
    for variant in [ShareSheetVariant::Inline] {
        all.push(("share_sheet", share_sheet().title(must).targets(words(word, 6)).link(must).labels(words(word, 6)).variant(variant).into_element()));
    }
    for variant in [SpotlightVariant::Preview, SpotlightVariant::List] {
        all.push(("spotlight", spotlight().label(must).placeholder(word).categories(two()).results(found()).details(vec![words(word, 2)]).hint(word).empty(word).variant(variant).into_element()));
    }
    for variant in [StepsNavVariant::Column, StepsNavVariant::Row] {
        all.push(("steps_nav", steps_nav().label(must).steps(two()).descriptions(words(word, 2)).step(word).done(word).variant(variant).into_element()));
    }
    for variant in [TableOfContentsVariant::Rail, TableOfContentsVariant::Numbered] {
        all.push(("table_of_contents", table_of_contents().title(must).headings(two()).label(word).variant(variant).into_element()));
    }
    for variant in [TabBarVariant::Default, TabBarVariant::Floating] {
        all.push(("tab_bar", tab_bar().label(must).items(two()).badges(vec![2, 2]).badge(word).variant(variant).into_element()));
    }
    for variant in [TabsVariant::Default, TabsVariant::Line] {
        all.push(("tabs", ely_nsh_shadcn::tabs().label(must).tabs(two()).panels(words(word, 2)).close(word).add(word).variant(variant).into_element()));
    }
    for variant in [ToolbarVariant::Default, ToolbarVariant::Outline] {
        all.push(("toolbar", toolbar().label(must).tools(two()).groups(words(word, 1)).members(vec![0]).more(word).variant(variant).into_element()));
    }
    for variant in [TypingIndicatorVariant::Default, TypingIndicatorVariant::Inline] {
        all.push(("typing_indicator", typing_indicator().names(two()).labels(words(word, 3)).variant(variant).into_element()));
    }
    for variant in [UserCardVariant::Default, UserCardVariant::Compact] {
        all.push(("user_card", user_card().name(must).bio(word).src(word).stats(two()).values(words(word, 2)).labels(words(word, 5)).variant(variant).into_element()));
    }
    for variant in [VideoGridVariant::Default, VideoGridVariant::Spotlight] {
        all.push(("video_grid", video_grid().label(must).names(vec![item.into(), " ".into(), item.into()]).sources(words(" ", 3)).muted(vec![0]).labels(words(word, 5)).max(1_u32).variant(variant).into_element()));
    }
    for variant in [NavigationRailVariant::Default, NavigationRailVariant::Expanded] {
        all.push(("navigation_rail", view().h(px(400.0)).child(navigation_rail().label(must).items(two()).action(word).menu(word).variant(variant)).into_element()));
    }
    for variant in [SideBarVariant::Default, SideBarVariant::Floating] {
        all.push(("side_bar", view().h(px(400.0)).child(side_bar().label(must).sections(words(word, 1)).items(two()).members(vec![0]).footer(word).variant(variant)).into_element()));
    }
    all
}

/// Which of [`all`] is shown; the engine renders on a thread of its own.
static AT: AtomicUsize = AtomicUsize::new(0);

/// The name of the one shown; none past the last.
static NAME: Mutex<Option<&str>> = Mutex::new(None);

/// The one of [`all`] at [`AT`].
fn shown(word: &'static str, item: &'static str, must: &'static str) -> View {
    let (name, element) = all(word, item, must).into_iter().nth(AT.load(Ordering::SeqCst)).unzip();
    *NAME.lock().unwrap() = name;
    view().w(PHONE).children(element.into_iter().collect::<Vec<_>>())
}

#[component]
fn Blank() -> impl IntoElement {
    shown(" ", "word", "word")
}

#[component]
fn Emptied() -> impl IntoElement {
    shown(" ", " ", "word")
}

#[component]
fn Long() -> impl IntoElement {
    shown(LONG_LABEL, LONG_LABEL, LONG_LABEL)
}

/// What each of [`all`] does wrong under `check`, by its name.
fn wrongs(check: fn() -> Vec<String>) -> Vec<String> {
    let mut wrong = Vec::new();
    for at in 0.. {
        AT.store(at, Ordering::SeqCst);
        let found = std::panic::catch_unwind(check);
        let Some(name) = *NAME.lock().unwrap() else { break };
        match found {
            Ok(found) if found.is_empty() => {}
            Ok(found) => wrong.push(format!("{at} {name}: {found:?}")),
            Err(e) => wrong.push(format!("{at} {name}: {}", e.downcast_ref::<String>().cloned().unwrap_or_default())),
        }
    }
    wrong
}

/// The lines that say nothing.
fn silent() -> Vec<String> {
    let (app, _) = start::<Blank>();
    (0..blanks(&app)).map(|_| "a blank line".to_string()).collect()
}

/// The lines and controls left where every entry says nothing.
fn left() -> Vec<String> {
    let (app, _) = start::<Emptied>();
    (0..blanks(&app)).map(|_| "a blank line".to_string()).collect()
}

/// What reaches past a narrow phone's edge.
fn squeezed() -> Vec<String> {
    let (app, seen) = start::<Long>();
    past_width(&app, &seen.lock().unwrap(), PHONE)
}

/// The buttons a touch presses two of, where words are long; faces that lie over each other, and a tab under its close button, each leave a finger the rest.
fn crossed() -> Vec<String> {
    let (_, seen) = start::<Long>();
    let shared = shared_touches(&seen.lock().unwrap());
    if matches!(*NAME.lock().unwrap(), Some("presence_avatars" | "tabs")) { vec![] } else { shared }
}

/// One after the other, as all use [`AT`].
#[test]
fn a_space_is_no_word_and_long_words_keep_to_a_phone() {
    let (blank, emptied, long, shared) = (wrongs(silent), wrongs(left), wrongs(squeezed), wrongs(crossed));
    assert!(blank.is_empty() && emptied.is_empty() && long.is_empty() && shared.is_empty(), "BLANK\n{}\nEMPTIED\n{}\nLONG\n{}\nSHARED\n{}", blank.join("\n"), emptied.join("\n"), long.join("\n"), shared.join("\n"));
    an_entry_keeps_its_place_past_a_nameless_one();
}

/// A nameless entry before `b`.
fn after_blank() -> Vec<SharedString> {
    vec![" ".into(), "b".into()]
}

#[component]
fn Skipping() -> impl IntoElement {
    let said = signal(Vec::<String>::new());
    let note = move |of: &'static str| move |i: &u32| said.update(|s| s.push(format!("{of}{i}")));
    let element = match AT.load(Ordering::SeqCst) {
        0 => conversation_list().label("l").names(after_blank()).on_select(note("chat")).into_element(),
        1 => nav_bar().label("l").items(after_blank()).on_navigate(note("section")).into_element(),
        2 => segmented_nav().label("l").items(after_blank()).on_change(note("view")).into_element(),
        3 => tab_bar().label("l").items(after_blank()).on_change(note("tab")).into_element(),
        4 => table_of_contents().title("l").headings(after_blank()).on_jump(note("heading")).into_element(),
        5 => view().h(px(300.0)).child(side_bar().label("l").items(after_blank()).on_navigate(note("place"))).into_element(),
        6 => view().h(px(300.0)).child(navigation_rail().label("l").items(after_blank()).on_change(note("goal"))).into_element(),
        7 => toolbar().label("l").tools(after_blank()).on_use(note("tool")).into_element(),
        8 => presence_avatars().label("l").names(after_blank()).max(1_u32).on_select(note("person")).into_element(),
        9 => steps_nav().label("l").steps(after_blank()).current(2_u32).on_change(note("step")).into_element(),
        _ => ely_nsh_shadcn::tabs().label("l").tabs(after_blank()).panels(vec!["none".into(), "text of b".into()]).on_change(note("page")).into_element(),
    };
    view().w(PHONE).child(element).child(nsh_core::prelude::text(move || format!("said:{}", said.get().join(" "))))
}

/// In one test with the rest of what uses [`AT`].
fn an_entry_keeps_its_place_past_a_nameless_one() {
    for (at, told) in ["chat1", "section1", "view1", "tab1", "heading1", "place1", "goal1", "tool1", "person1", "step1", "page1"].into_iter().enumerate() {
        AT.store(at, Ordering::SeqCst);
        let (mut app, _) = start::<Skipping>();
        assert!(at != 10 || app.shows("text of b"), "the first tab with a name is not the one shown: {:?}", app.screen().texts());
        app.press("label:b").unwrap();
        assert!(app.settle(), "{told}: the app never settled");
        assert!(app.shows(&format!("said:{told}")), "{told}: {:?}", app.screen().texts());
    }
}
