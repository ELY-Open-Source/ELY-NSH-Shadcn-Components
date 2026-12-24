//! 0252 PdfViewer: the buttons page and the counter follows; zoom steps a quarter; no pages says that it loads; a page that fails says so in its place.

use ely_nsh_shadcn::{PdfViewerVariant, pdf_viewer};
use nsh_core::{Command, MountItem, platform::Os, prelude::*};

use crate::{Seen, blanks, start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

fn labels() -> Vec<SharedString> {
    names("page {n} of {total},back,on,bigger,smaller,fit,loading,broken,cannot read,pages")
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(pdf_viewer().label("none").labels(labels()))
        .child(pdf_viewer().label("doc").pages(names("p1.png,p2.png,p3.png")).labels(labels()).variant(PdfViewerVariant::Single).on_page(move |p: &u32| said.set(format!("page {p}"))))
}

#[test]
fn buttons_page_and_zoom() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("page 1 of 3") && app.shows("loading") && app.shows("100%"), "{:?}", app.screen().texts());
    app.press("label:on >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:page 1") && app.shows("page 2 of 3"), "{:?}", app.screen().texts());
    app.press("label:bigger >> nth=1").unwrap();
    assert!(app.shows("125%"), "{:?}", app.screen().texts());
    app.press("label:fit >> nth=1").unwrap();
    assert!(app.settle());
    assert!(!app.shows("125%"), "{:?}", app.screen().texts());
}

#[test]
fn without_pages_nothing_turns_or_zooms() {
    let (app, _) = start::<Probe>();
    for button in ["back", "on", "bigger", "smaller", "fit"] {
        assert!(!app.screen().enabled(&format!("label:{button} >> nth=0")).unwrap(), "{button}");
    }
    assert!(!app.screen().texts().iter().any(|t| t.contains("of 0")), "{:?}", app.screen().texts());
}

#[component]
fn Scrolling() -> impl IntoElement {
    let said = signal(Vec::<u32>::new());
    let (value, pages, look) = (signal(0_u32), signal(names("p1.png,p2.png,p3.png,p4.png")), signal(PdfViewerVariant::Scroll));
    let press = |label: &'static str, act: Box<dyn Fn()>| view().focusable(false).on_press(move || act()).p(px(16.0)).child(text(label));
    view()
        .child(text(move || format!("said:{:?}", said.get())))
        .child(press("third", Box::new(move || value.set(2))))
        .child(press("shorten", Box::new(move || pages.set(names("p1.png")))))
        .child(press("single", Box::new(move || look.set(PdfViewerVariant::Single))))
        .child(press("scroll", Box::new(move || look.set(PdfViewerVariant::Scroll))))
        .child(pdf_viewer().label("doc").pages(pages).value(value).variant(look).labels(labels()).on_page(move |p: &u32| said.update(|s| s.push(*p))))
}

/// How far the pages' window has scrolled: the offset of the first sheet above it.
fn offset(app: &nsh_testing::Headless) -> f32 {
    let nodes = app.screen().layout_nodes();
    let window = nodes.iter().find(|n| n.scroll.as_ref().is_some_and(|s| !s.horizontal)).unwrap();
    let first = nodes.iter().find(|n| n.id == app.screen().id("role:image[page 1 of 4]").unwrap()).unwrap();
    window.bounds.origin.y.0 - first.bounds.origin.y.0
}

#[test]
fn a_page_is_reported_once_on_the_way_to_it() {
    let (mut app, _) = start::<Scrolling>();
    app.press("label:on").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[1]") && app.shows("page 2 of 4"), "{:?}", app.screen().texts());
    app.scroll("role:group[doc]", px(400.0)).unwrap();
    assert!(app.settle());
    assert!(app.shows("said:[1, 2]") && app.shows("page 3 of 4"), "a scroll reports the page it brings: {:?}", app.screen().texts());
}

#[test]
fn the_app_sets_the_page_without_a_report() {
    let (mut app, _) = start::<Scrolling>();
    app.press("text:third").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[]") && app.shows("page 3 of 4"), "{:?}", app.screen().texts());
    app.press("text:shorten").unwrap();
    assert!(app.settle());
    assert!(app.shows("page 1 of 1"), "a shorter document keeps to its last page: {:?}", app.screen().texts());
}

#[test]
fn switching_the_look_keeps_the_page() {
    let (mut app, _) = start::<Scrolling>();
    app.press("text:single").unwrap();
    app.press("label:on").unwrap();
    app.press("label:on").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[1, 2]") && app.shows("page 3 of 4"), "{:?}", app.screen().texts());
    app.press("text:scroll").unwrap();
    assert!(app.settle());
    assert!(app.shows("page 3 of 4") && offset(&app) > 800.0, "the third page is in view: {}", offset(&app));
}

#[component]
fn Echoing() -> impl IntoElement {
    let value = signal(1_u32);
    view().child(pdf_viewer().label("doc").pages(names("p1.png,p2.png,p3.png,p4.png")).value(value).labels(labels()).on_page(move |p: &u32| value.set(*p)))
}

/// How often the viewer scrolled itself, as the items after the first `mark` say.
fn steered(seen: &Seen, mark: usize) -> usize {
    seen.lock().unwrap()[mark..].iter().filter(|item| matches!(item, MountItem::Command { command: Command::ScrollTo { .. }, .. })).count()
}

#[test]
fn an_app_that_sets_the_reported_page_leaves_the_scroll_alone() {
    let (mut app, seen) = start::<Echoing>();
    assert!(app.shows("page 2 of 4") && offset(&app) > 400.0, "the page set at the start is in view: {}", offset(&app));
    let mark = seen.lock().unwrap().len();
    app.scroll("role:group[doc]", px(300.0)).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("page 3 of 4"), "{:?}", app.screen().texts());
    assert_eq!(steered(&seen, mark), 0, "a scroll by hand goes on");
    let mark = seen.lock().unwrap().len();
    app.press("label:on").unwrap();
    assert!(app.settle());
    assert!(app.shows("page 4 of 4"), "{:?}", app.screen().texts());
    assert_eq!(steered(&seen, mark), 1, "a button scrolls once");
}

#[component]
fn Small() -> impl IntoElement {
    view().w(px(320.0)).child(pdf_viewer().label("doc").pages(names("p1.png,p2.png,p3.png,p4.png")).ratio(0.85).labels(labels()))
}

/// The page that shows the most of itself in the pages' window, the first of equals.
fn most_visible(app: &nsh_testing::Headless) -> String {
    let nodes = app.screen().layout_nodes();
    let window = nodes.iter().find(|n| n.scroll.as_ref().is_some_and(|s| !s.horizontal)).unwrap().bounds;
    let shown = |name: String| {
        let id = app.screen().id(&format!("role:image[{name}]")).unwrap();
        let page = nodes.iter().find(|n| n.id == id).unwrap().bounds;
        let bottom = (page.origin.y + page.size.height).0.min((window.origin.y + window.size.height).0);
        (name, bottom - page.origin.y.0.max(window.origin.y.0))
    };
    (1..=4).map(|n| shown(format!("page {n} of 4"))).reduce(|a, b| if b.1 > a.1 + 1.0 { b } else { a }).unwrap().0
}

#[test]
fn the_counted_page_is_in_view_at_every_zoom() {
    let (mut app, _) = start::<Small>();
    let zoom = |app: &mut nsh_testing::Headless, button: &str, times: usize, to: &str| {
        for _ in 0..times {
            app.press(&format!("label:{button}")).unwrap();
        }
        assert!(app.settle() && app.shows(to), "{:?}", app.screen().texts());
        assert!(app.shows(&most_visible(app)), "at {to} {} shows the most: {:?}", most_visible(app), app.screen().texts());
    };
    zoom(&mut app, "smaller", 2, "50%");
    app.scroll("role:group[doc]", px(11.0)).unwrap();
    zoom(&mut app, "bigger", 6, "200%");
    app.scroll("role:group[doc]", px(900.0)).unwrap();
    zoom(&mut app, "smaller", 6, "50%");
    zoom(&mut app, "bigger", 2, "100%");
}

#[component]
fn Late() -> impl IntoElement {
    let pages = signal(Vec::<SharedString>::new());
    view()
        .child(view().focusable(false).on_press(move || pages.set(names("p1.png,p2.png,p3.png,p4.png"))).p(px(16.0)).child(text("arrive")))
        .child(pdf_viewer().label("doc").pages(pages).value(2).labels(labels()))
}

#[test]
fn a_page_set_before_the_pages_come_is_shown() {
    let (mut app, _) = start::<Late>();
    app.press("text:arrive").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("page 3 of 4") && offset(&app) > 800.0, "the third page is in view: {}", offset(&app));
}

#[test]
fn page_keys_turn_and_stop_at_the_last() {
    let mut app = start_desktop::<Scrolling>();
    // The headless driver hands a view its raw keys on Linux alone.
    app.set_environment("linux", |e| e.os = Os::Linux).unwrap();
    app.press("role:button[page 4 of 4]").unwrap();
    // Past the four buttons over the viewer, into its toolbar.
    for _ in 0..5 {
        app.press_key("tab").unwrap();
    }
    app.press_key("pagedown").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[3]"), "nothing after the last page: {:?}", app.screen().texts());
    app.press_key("pageup").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:[3, 2]"), "{:?}", app.screen().texts());
}

#[test]
fn a_page_that_fails_says_so_in_its_place() {
    let (mut app, _) = start::<Scrolling>();
    app.fail_images("p2.png").unwrap();
    assert_eq!(app.screen().count("text:broken"), Ok(1), "{:?}", app.screen().texts());
    assert!(app.screen().enabled("label:on").unwrap(), "the other pages stay in reach");
}

#[test]
fn the_rail_goes_to_a_page() {
    let mut app = start_desktop::<Scrolling>();
    assert!(app.screen().selected("role:button[page 1 of 4]").unwrap());
    app.press("role:button[page 3 of 4]").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[2]"), "{:?}", app.screen().texts());
    assert!(app.screen().selected("role:button[page 3 of 4]").unwrap());
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(pdf_viewer().label("doc").pages(names("p1.png,p2.png")))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, _) = start::<Wordless>();
    assert_eq!(app.screen().count("role:toolbar"), Ok(0), "a toolbar without a button or a counter");
    assert_eq!(blanks(&app), 0, "a text that is not given leaves no blank line");
    let app = start_desktop::<Wordless>();
    assert_eq!(app.screen().count("role:button"), Ok(2), "the thumbnails keep the numbers they show: {:?}", app.screen().texts());
}

#[component]
fn Toolless() -> impl IntoElement {
    let said = signal(Vec::<u32>::new());
    view()
        .child(text(move || format!("said:{:?}", said.get())))
        .child(pdf_viewer().label("doc").pages(names("p1.png,p2.png,p3.png")).variant(PdfViewerVariant::Single).on_page(move |p: &u32| said.update(|s| s.push(*p))))
}

#[test]
fn page_keys_turn_without_a_toolbar() {
    let mut app = start_desktop::<Toolless>();
    app.set_environment("linux", |e| e.os = Os::Linux).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("pagedown").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:[1]"), "{:?}", app.screen().texts());
}
