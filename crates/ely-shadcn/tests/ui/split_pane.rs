//! 0286 SplitPane: both panes show their titles, text and an even share; a drag moves the line and both shares follow.

use ely_nsh_shadcn::split_pane;
use nsh_core::{Point, prelude::*};

use crate::{start, start_desktop};

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(None::<u32>);
    view()
        .child(split_pane().label("resize").panes(vec!["matrix".into(), "scope".into()]).bodies(vec!["inputs".into(), "waveform".into()]).on_resize(move |share: &u32| said.set(Some(*share))))
        .child(text(move || format!("said:{:?}", said.get())))
}

#[test]
fn panes_show_and_share_evenly() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle());
    for word in ["matrix", "scope", "inputs", "waveform"] {
        assert!(app.shows(word), "{word}: {:?}", app.screen().texts());
    }
    assert_eq!(app.screen().texts().iter().filter(|t| **t == "50%").count(), 2, "{:?}", app.screen().texts());
}

#[test]
fn a_drag_reports_the_share_it_shows_and_the_two_add_up() {
    let mut app = start_desktop::<Probe>();
    app.drag("label:resize", Point::new(Points(63.0), Points(0.0)), Default::default()).unwrap();
    assert!(app.settle(), "the app never settled");
    let shares: Vec<u32> = app.screen().texts().iter().filter_map(|t| t.strip_suffix('%')).map(|t| t.parse().unwrap()).collect();
    assert_eq!(shares.iter().sum::<u32>(), 100, "{:?}", app.screen().texts());
    assert!(shares[0] > 60, "{shares:?}");
    assert!(app.shows(&format!("said:Some({})", shares[0])), "{:?}", app.screen().texts());
}
