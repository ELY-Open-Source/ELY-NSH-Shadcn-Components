//! 0208 AgendaView: bookings group by day in date order; a press reports one; no bookings shows the empty line.

use ely_nsh_shadcn::{AgendaViewVariant, agenda_view};
use nsh_core::prelude::*;

use crate::start;

fn events() -> Vec<Vec<SharedString>> {
    [["2026-12-11", "13:00", "14:00", "vocals", "booth b"], ["2026-12-10", "09:00", "11:30", "drums", "room a"], ["2026-12-10", "15:00", "16:00", "mix", "control a"]]
        .iter()
        .map(|e| e.iter().map(|f| SharedString::from(f.to_string())).collect())
        .collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    let names = |s: &str| s.split(' ').map(|w| SharedString::from(w.to_string())).collect::<Vec<_>>();
    view()
        .child(agenda_view().label("agenda").events(events()).weekdays(names("su mo tu we th fr sa")).months(names("ja fe ma ap my jn jl au se oc no de")).on_select(move |i: &u32| said.set(format!("select {i}"))))
        .child(agenda_view().label("none").empty("nothing booked").variant(AgendaViewVariant::Compact))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn days_group_and_a_press_reports() {
    let (mut app, _) = start::<Probe>();
    let texts = app.screen().texts().join("|");
    assert!(texts.find("DRUMS") < texts.find("MIX") && texts.find("MIX") < texts.find("VOCALS"), "{texts}");
    assert!(app.shows("10") && app.shows("TH DE") && app.shows("nothing booked"), "{texts}");
    app.press("label:vocals 13:00–14:00").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:select 0"), "{:?}", app.screen().texts());
}
