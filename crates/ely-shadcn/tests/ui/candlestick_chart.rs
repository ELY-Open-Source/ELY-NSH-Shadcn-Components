//! 0224 CandlestickChart: the latest period's numbers stand beside the title with the way it went; the pointer reads another.

use ely_nsh_shadcn::{CandlestickChartVariant, candlestick_chart};
use nsh_core::prelude::*;

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(candlestick_chart().label("rail").values(vec![vec![5.0, 6.0, 4.0, 5.5], vec![5.5, 5.8, 4.2, 4.5]]).ticks(names("t1 t2")).unit("v").legend(names("rise fall open high low close")))
        .child(candlestick_chart().label("ohlc").values(vec![vec![1.0, 2.0, 0.5, 1.5]]).legend(names("rise fall")).variant(CandlestickChartVariant::Ohlc))
}

#[test]
fn the_latest_period_shows() {
    let (app, _) = start::<Probe>();
    let texts = app.screen().texts();
    let at = texts.iter().position(|t| *t == "fall").expect("the latest period fell");
    assert_eq!(texts[at..at + 9], ["fall", "open", "5.5 v", "high", "5.8 v", "low", "4.2 v", "close", "4.5 v"]);
    assert!(texts.contains(&"rise"), "{texts:?}");
}

#[component]
fn Odd() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(candlestick_chart().label("odd").values(vec![vec![2.0, 2.0, 2.0, 2.0], vec![1.0, 3.0]]).ticks(names("flat short")).legend(names("rise fall open high low close")).on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(candlestick_chart().label("none"))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_period_that_stood_still_counts_as_a_rise_and_a_short_one_shows_dashes() {
    let mut app = start_desktop::<Odd>();
    assert!(app.shows("–") && !app.shows("fall") && !app.shows("rise"), "{:?}", app.screen().texts());
    app.press_key("tab").unwrap();
    app.press_key("home").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Some(0)") && app.shows("rise"), "{:?}", app.screen().texts());
    assert!(!app.screen().texts().iter().any(|t| t.contains("NaN")), "{:?}", app.screen().texts());
}
