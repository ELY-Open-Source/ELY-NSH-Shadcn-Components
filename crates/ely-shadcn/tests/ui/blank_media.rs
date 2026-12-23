//! Pictures, cards and files whose optional words are a single space have no control for them, and long words keep to a narrow column.

use std::sync::atomic::{AtomicUsize, Ordering};

use ely_nsh_shadcn::*;
use nsh_core::{EventKind, prelude::*};

use crate::{LONG_LABEL, blanks, listens, past, slop, start, start_desktop};

/// The narrowest phone.
const PHONE: Points = Points(320.0);

/// `n` times `word`.
fn words(word: &'static str, n: usize) -> Vec<SharedString> {
    vec![word.into(); n]
}

/// `n` times `word`, then the units of a size, `word` itself where it says something.
fn measured(word: &'static str, n: usize) -> Vec<SharedString> {
    [words(word, n), vec![if word.trim().is_empty() { "B | KB | MB | GB" } else { word }.into()]].concat()
}

/// How many [`all`] gives.
const COUNT: usize = 34;

/// Every picture, card and file component with `word` for each optional text.
fn all(word: &'static str) -> Vec<AnyElement> {
    let file = || vec![SharedString::from("report.csv")];
    let row = || vec![vec!["report.csv".into(), "9".into(), word.into(), word.into()]];
    let mut all = vec![
        ely_nsh_shadcn::image().alt(word).caption(word).fallback(word).into_element(),
        avatar_group().names(vec!["Ada".into(), "Bo".into(), "Cy".into()]).max(1_u32).overflow(word).more(word).into_element(),
        logo().label("l").mark(word).tagline(word).into_element(),
        thumbnail().label("t").duration(word).selected(true).announce(word).into_element(),
        qr_code().value("https://example.com").label(word).caption(word).into_element(),
        video_frame().title(word).timecode(word).live(word).paused(word).play(word).pause(word).into_element(),
        divider().label(word).into_element(),
        panel().title("p").meta(word).into_element(),
        card().title("c").body(word).meta(word).action(word).into_element(),
        frame().tag(word).into_element(),
        file_browser().label("b").path(vec!["home".into(), "docs".into()]).folders(file()).rows(row()).labels(measured(word, 5)).into_element(),
        file_browser().label("g").path(vec!["home".into()]).folders(file()).labels(words(word, 6)).variant(FileBrowserVariant::Grid).into_element(),
        upload_progress().label("u").files(words("a.csv", 1)).states(vec![3]).progress(vec![0.4]).labels(measured(word, 9)).into_element(),
        upload_progress().label("s").files(words("b.csv", 1)).states(vec![1]).progress(vec![0.4]).labels(measured(word, 9)).variant(UploadProgressVariant::Summary).into_element(),
    ];
    for variant in [FileUploadVariant::Default, FileUploadVariant::Compact] {
        all.push(file_upload().label("f").files(file()).sizes(vec![9.0]).limit(1.0).labels(measured(word, 6)).variant(variant).into_element());
    }
    for variant in [DropzoneVariant::Default, DropzoneVariant::Row] {
        all.push(dropzone().label("d").labels(words(word, 6)).accept(vec!["csv".into()]).variant(variant).into_element());
    }
    for variant in [FileListVariant::Default, FileListVariant::Compact] {
        all.push(file_list().label("i").files(file()).sizes(vec![9.0]).modified(words(word, 1)).labels(measured(word, 5)).variant(variant).into_element());
    }
    for variant in [FileCardVariant::Default, FileCardVariant::Row] {
        all.push(file_card().name("report.csv").kind(word).modified(word).bytes(9.0).labels(measured(word, 3)).variant(variant).into_element());
    }
    for variant in [FilePreviewVariant::Default, FilePreviewVariant::Plain] {
        for name in ["fonts.zip", "a.png"] {
            all.push(file_preview().label("w").name(name).labels(words(word, 4)).variant(variant).into_element());
        }
    }
    for variant in [PdfViewerVariant::Scroll, PdfViewerVariant::Single] {
        all.push(pdf_viewer().label("v").pages(words("", 2)).labels(words(word, 10)).variant(variant).into_element());
    }
    for variant in [ImageUploaderVariant::Square, ImageUploaderVariant::Wide] {
        all.push(image_uploader().label("n").progress(Some(0.4)).labels(words(word, 6)).variant(variant).into_element());
        all.push(image_uploader().label("n").src("a.png").labels(words(word, 6)).variant(variant).into_element());
    }
    for variant in [AttachmentBarVariant::Chips, AttachmentBarVariant::Rail] {
        all.push(attachment_bar().label("m").files(words("a.csv", 3)).sizes(vec![9.0; 3]).max(1_u32).labels(measured(word, 4)).variant(variant).into_element());
    }
    assert_eq!(all.len(), COUNT);
    all
}

#[component]
fn Blank() -> impl IntoElement {
    view().gap(px(8.0)).children(all(" "))
}

/// Which of [`all`] is shown; the engine renders on a thread of its own.
static AT: AtomicUsize = AtomicUsize::new(0);

#[component]
fn Narrow() -> impl IntoElement {
    view().w(PHONE).children(all(LONG_LABEL).into_iter().skip(AT.load(Ordering::SeqCst)).take(1).collect::<Vec<_>>())
}

#[test]
fn a_space_names_no_control_and_takes_no_line() {
    let (app, _) = start::<Blank>();
    let texts: Vec<_> = app.screen().layout_nodes().into_iter().filter_map(|n| n.text.map(|t| t.text.text.clone())).collect();
    assert_eq!(blanks(&app), 0);
    assert!(!texts.iter().any(|t| t.trim().is_empty() || t.contains('·')), "a line or a dot beside nothing: {texts:?}");
}

/// What the component shown loses on the narrowest phone: texts and controls past its edge, and file names without room.
fn squeezed() -> Vec<String> {
    let (app, seen) = start::<Narrow>();
    let nodes = app.screen().layout_nodes();
    let items = seen.lock().unwrap();
    let mut lost = past(&app, PHONE);
    for n in nodes.iter().filter(|n| !n.hidden) {
        if listens(&items, n.id, EventKind::Press) && n.bounds.origin.x + n.bounds.size.width > PHONE + px(0.5) {
            lost.push(format!("a control at {:?}", n.bounds));
        }
        if n.text.as_ref().is_some_and(|t| [".csv", ".png", ".zip"].iter().any(|e| t.text.text.ends_with(e))) && n.bounds.size.width < px(24.0) {
            lost.push(format!("a name in {:?}", n.bounds));
        }
    }
    lost
}

#[test]
fn long_words_keep_to_a_narrow_column() {
    let mut wrong = Vec::new();
    // The last, a rail, scrolls sideways.
    for at in 0..COUNT - 1 {
        AT.store(at, Ordering::SeqCst);
        match std::panic::catch_unwind(squeezed) {
            Ok(past) if past.is_empty() => {}
            Ok(past) => wrong.push(format!("{at}: {past:?}")),
            Err(e) => wrong.push(format!("{at}: {}", e.downcast_ref::<String>().cloned().unwrap_or_default())),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Files whose name is a space, under texts that are the name alone.
#[component]
fn Nameless() -> impl IntoElement {
    let (file, names) = (|| words(" ", 1), |n: usize| words("{name}", n));
    view()
        .child(file_upload().label("f").files(file()).labels(names(4)))
        .child(file_list().label("i").files(file()).labels(names(2)))
        .child(file_card().name(" ").labels(names(3)))
        .child(file_card().name(" ").labels(names(3)).variant(FileCardVariant::Row))
        .child(attachment_bar().label("m").files(file()).labels(names(2)))
        .child(upload_progress().label("u").files(file()).states(vec![1]).labels(names(6)))
}

#[test]
fn a_file_without_a_name_has_no_nameless_control() {
    start::<Nameless>();
}

#[component]
fn AtTheEdge() -> impl IntoElement {
    view()
        .child(attachment_bar().label("m").labels(vec!["clip".into()]))
        .child(file_browser().label("b").path(vec!["home".into(), "docs".into()]).labels(vec!["".into(), "up".into()]))
}

#[test]
fn a_button_at_the_edge_of_a_phone_keeps_its_whole_target() {
    let (app, seen) = start::<AtTheEdge>();
    for label in ["label:clip", "label:up"] {
        let id = app.screen().press_target(label).unwrap().unwrap();
        let at = app.screen().layout_nodes().iter().find(|n| n.id == id).unwrap().bounds.origin.x;
        assert!(at >= slop(&app, &seen, label).left, "{label} starts at {at:?}");
    }
}

/// Joined texts with a part that is a space, templates that come out empty and lists longer than the files.
#[component]
fn Partly() -> impl IntoElement {
    let labels = |units: &'static str| vec!["".into(), "".into(), "".into(), "".into(), "".into(), units.into()];
    let file = || vec![SharedString::from("a.csv")];
    let upload = |variant| file_upload().label("f").files(file()).sizes(vec![9.0]).limit(1.0).labels(vec!["".into(), "".into(), "".into(), "".into(), "{limit}".into()]).variant(variant);
    view()
        .w(px(640.0))
        .child(file_preview().label("w").name("a.png").labels(vec!["  | Text".into()]))
        .child(file_browser().label("b").rows(vec![file()]).labels(vec!["  |   |   |  ".into()]))
        .child(file_browser().label("g").rows(vec![vec!["a.csv".into(), "+5".into()]]).labels(labels("B")))
        .child(upload(FileUploadVariant::Default))
        .child(upload(FileUploadVariant::Compact))
        .child(file_list().label("i").files(file()).sizes(vec![f64::NAN, 9.0]).modified(vec![" ".into(), "2026-01-01".into()]).labels(labels("B")))
        .child(file_list().label("j").files(file()).sizes(vec![1024.0]).labels(labels("B |   | MB")))
        .child(file_list().label("k").files(file()).sizes(vec![7.0]).labels(labels("  | KB")))
        .child(dropzone().label("d").accept(vec![" ".into(), ".".into()]))
        .child(dropzone().label("e").accept(vec![" .csv ".into(), " ".into()]))
        .child(file_card().name("a.png").src(" "))
        .child(ely_nsh_shadcn::image().src(" ").fallback("no picture"))
}

#[test]
fn an_empty_part_leaves_no_badge_column_or_alert() {
    let app = start_desktop::<Partly>();
    let texts: Vec<_> = app.screen().layout_nodes().into_iter().filter(|n| !n.hidden).filter_map(|n| n.text.map(|t| t.text.text.clone())).collect();
    assert!(!texts.iter().any(|t| t.trim().is_empty()), "a text that says nothing: {texts:?}");
    assert_eq!(app.screen().count("role:alert"), Ok(0), "an alert without words");
    assert_eq!(texts.iter().filter(|t| *t == "1024 B").count(), 2, "sizes stay in the last named unit: {texts:?}");
    assert!(!texts.iter().any(|t| t.contains("KB") || t.starts_with('7')), "a size without its first unit: {texts:?}");
    assert_eq!(texts.iter().filter(|t| *t == "CSV").count(), 1, "one format says something: {texts:?}");
    assert!(texts.iter().any(|t| t == "no picture"), "{texts:?}");
    assert!(!texts.iter().any(|t| t == "5 B"), "a sign is no part of a size: {texts:?}");
}
