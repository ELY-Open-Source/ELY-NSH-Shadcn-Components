//! 0253 ImageUploader: the empty frame asks for a picture; an upload shows its share; a filled frame replaces and removes.

use ely_nsh_shadcn::{ImageUploaderVariant, image_uploader};
use nsh_core::prelude::*;

use crate::start;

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
        .child(image_uploader().label("empty").labels(labels.clone()).on_choose(move || said.set("choose".into())))
        .child(image_uploader().label("full").src("b.png").labels(labels.clone()).on_remove(move || said.set("remove".into())))
        .child(image_uploader().label("busy").src("a.png").progress(Some(0.4)).labels(labels).variant(ImageUploaderVariant::Wide))
}

#[test]
fn the_frame_asks_shows_and_clears() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("png only") && app.shows("040%") && app.shows("sending"), "{:?}", app.screen().texts());
    app.press("text:upload").unwrap();
    assert!(app.shows("said:choose"));
    app.press("label:clear").unwrap();
    assert!(app.shows("said:remove"), "{:?}", app.screen().texts());
}
