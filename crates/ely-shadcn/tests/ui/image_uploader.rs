//! 0253 ImageUploader: the empty frame asks for a picture and takes a dropped one; an upload shows its share; a filled frame replaces and removes.

use ely_nsh_shadcn::{ImageUploaderVariant, image_uploader};
use nsh_core::{EventKind, EventPayload, platform::Os, prelude::*};

use crate::{listens, start};

fn names(s: &str) -> Vec<SharedString> {
    s.split(',').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let labels = names("upload,swap,clear,png only,the panel,sending");
    view()
        .w(px(200.0))
        .child(text(move || format!("said:{}", said.get())))
        .child(image_uploader().label("empty").labels(labels.clone()).on_choose(move || said.set("choose".into())).on_drop(move |f: &Vec<SharedString>| said.set(format!("drop {}", f.join(" ")))))
        .child(image_uploader().label("full").src("b.png").labels(labels.clone()).on_choose(move || said.set("swap".into())).on_remove(move || said.set("remove".into())))
        .child(image_uploader().label("busy").src("a.png").progress(Some(0.4)).labels(labels).variant(ImageUploaderVariant::Wide))
}

#[test]
fn the_frame_asks_shows_and_clears() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("png only") && app.shows("40%") && app.shows("sending"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().count("text:swap"), Ok(1), "a busy frame has no buttons: {:?}", app.screen().texts());
    app.press("text:upload").unwrap();
    assert!(app.shows("said:choose"));
    app.press("text:swap").unwrap();
    assert!(app.shows("said:swap"));
    app.press("label:clear").unwrap();
    assert!(app.shows("said:remove"), "{:?}", app.screen().texts());
}

#[component]
fn Ending() -> impl IntoElement {
    let share = signal(Some(0.999));
    view()
        .w(px(300.0))
        .child(view().focusable(false).on_press(move || share.set(Some(1.0))).p(px(16.0)).child(text("finish")))
        .child(image_uploader().label("one").src("a.png").progress(share).labels(names("upload,swap,clear,png only,the panel,sending")))
}

#[test]
fn an_upload_reads_100_only_as_it_ends() {
    let (mut app, _) = start::<Ending>();
    assert!(app.shows("99%") && !app.shows("swap"), "{:?}", app.screen().texts());
    app.press("text:finish").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("swap") && !app.shows("sending"), "a sent picture can be replaced: {:?}", app.screen().texts());
}

#[test]
fn a_dropped_picture_reports() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.drop_files("text:png only", vec!["file:///c/me.png".into()]).unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:drop file:///c/me.png"), "{:?}", app.screen().texts());
}

#[component]
fn Starting() -> impl IntoElement {
    view().w(px(300.0)).child(image_uploader().label("one").src("a.png").progress(Some(f64::NAN)).labels(names("upload,swap,clear,png only,the panel,sending")))
}

#[test]
fn a_share_that_is_no_number_is_nothing_yet() {
    let (app, _) = start::<Starting>();
    assert!(app.shows("0%") && app.shows("sending") && !app.shows("swap"), "{:?}", app.screen().texts());
}

#[test]
fn files_held_over_the_frame_change_more_than_its_color() {
    let (mut app, seen) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    let frames: Vec<_> = app.screen().layout_nodes().iter().map(|n| n.id).filter(|&id| listens(&seen.lock().unwrap(), id, EventKind::FileDragEnter)).collect();
    assert_eq!(frames.len(), 3);
    for frame in frames {
        let shapes = |app: &nsh_testing::Headless| app.screen().layout_nodes().iter().map(|n| (n.kind, n.bounds.size)).collect::<Vec<_>>();
        let before = shapes(&app);
        app.engine().control().dispatch_event(frame, EventKind::FileDragEnter, EventPayload::FileDrop(vec!["file:///c/me.png".into()]));
        assert!(app.settle(), "the app never settled");
        assert_ne!(shapes(&app), before, "nothing but colors says that a drop is taken");
        app.engine().control().dispatch_event(frame, EventKind::FileDragLeave, EventPayload::None);
        assert!(app.settle());
        assert_eq!(shapes(&app), before);
    }
}

#[component]
fn Wordless() -> impl IntoElement {
    view().w(px(200.0)).child(image_uploader().label("empty")).child(image_uploader().label("full").src("b.png")).child(image_uploader().label("busy").progress(Some(0.4)))
}

#[test]
fn what_has_no_name_is_not_there() {
    let (app, _) = start::<Wordless>();
    assert_eq!(app.screen().count("role:button"), Ok(0));
    assert!(app.screen().matches("role:progressbar[busy]").unwrap(), "progress goes by the frame's name without one of its own");
}
