//! 0251 FilePreview: text shows beside its line numbers; a file of no known kind, or without a source, says that it has no preview; the button downloads.

use ely_nsh_shadcn::{FilePreviewVariant, file_preview};
use nsh_core::{ViewKind, prelude::*};

use crate::{file_list::nameless, start};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

fn labels() -> Vec<SharedString> {
    names("Image | Text | Audio | Video | PDF,no preview,get it instead,save")
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(file_preview().label("pane").name("cal.toml").text("rate = 48000\nlock = true").labels(labels()).on_download(move || said.set("download".into())))
        .child(file_preview().label("binary").name("fw.bin").labels(labels()).variant(FilePreviewVariant::Plain))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn text_shows_and_others_say_so() {
    let (mut app, _) = start::<Probe>();
    for t in ["rate = 48000\nlock = true", "1\n2", "Text", "no preview", "get it instead", "BIN"] {
        assert!(app.shows(t), "{t}: {:?}", app.screen().texts());
    }
    app.press("text:save >> nth=0").unwrap();
    assert!(app.shows("said:download"));
}

#[component]
fn Kinds() -> impl IntoElement {
    view()
        .child(file_preview().label("a").name("shot.png").src("asset:/shot.png").labels(labels()))
        .child(file_preview().label("b").name("clip.mp4").labels(labels()))
        .child(file_preview().label("c").name("empty.txt").labels(labels()))
        .child(view().w(px(200.0)).child(file_preview().label("d").name("x.pdf").labels(labels())))
}

#[test]
fn each_kind_shows_as_it_can() {
    let (app, _) = start::<Kinds>();
    let nodes = app.screen().layout_nodes();
    assert_eq!(nodes.iter().filter(|n| n.kind == ViewKind::Image).count(), 1);
    assert_eq!(app.screen().count("text:no preview"), Ok(2), "a clip without a source and a PDF: {:?}", app.screen().texts());
    assert!(app.shows("1"), "an empty text has one line: {:?}", app.screen().texts());
    assert_eq!(app.screen().count("text:save"), Ok(3), "a narrow title bar has the button's icon alone");
    assert_eq!(app.screen().count("label:save"), Ok(4));
}

#[component]
fn Wordless() -> impl IntoElement {
    view().child(file_preview().label("a").name("a.txt").text("one")).child(view().w(px(200.0)).child(file_preview().label("b").name("b.bin")))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, seen) = start::<Wordless>();
    assert!(nameless(&app, &seen).is_empty(), "a control has no name: {:?}", app.screen().texts());
    assert_eq!(app.screen().count("role:button"), Ok(0));
}