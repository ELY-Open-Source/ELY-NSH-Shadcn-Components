//! 0351 SampleSlicer: the count follows the markers; a slice auditions and the mode keys report.

use ely_nsh_shadcn::sample_slicer;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let peaks: Vec<f32> = (0..64).map(|i| if i % 16 == 0 { 1.0 } else { 0.3 }).collect();
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            sample_slicer()
                .label("slicer")
                .peaks(peaks)
                .values(vec![0.25, 0.5, 0.75])
                .modes(vec!["Grid".into(), "Transient".into()])
                .labels(vec!["Audition slice {n}".into(), "Move slice {n} marker".into(), "Slices: {n}".into()])
                .on_play(move |i: &u32| said.set(format!("play {i}")))
                .on_mode(move |i: &u32| said.set(format!("mode {i}"))),
        )
}

#[test]
fn slices_audition_and_mode() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    assert!(app.shows("Slices: 4"), "{:?}", app.screen().texts());
    app.press("label:Audition slice 2").unwrap();
    assert!(app.shows("said:play 1"), "{:?}", app.screen().texts());
    app.press("text:Transient").unwrap();
    assert!(app.shows("said:mode 1"), "{:?}", app.screen().texts());
}
