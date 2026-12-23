//! 0286 SplitPane: both panes show their titles, text and an even share.

use ely_nsh_shadcn::split_pane;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    split_pane().label("resize").panes(vec!["matrix".into(), "scope".into()]).bodies(vec!["inputs".into(), "waveform".into()])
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
