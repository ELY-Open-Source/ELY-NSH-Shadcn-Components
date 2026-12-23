//! 0224 CandlestickChart: the readout gives the latest period's open, high, low and close and whether it rose.

use ely_nsh_shadcn::{CandlestickChartVariant, candlestick_chart};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(candlestick_chart().label("rail").values(vec![vec![5.0, 6.0, 4.0, 5.5], vec![5.5, 5.8, 4.2, 4.5]]).ticks(names("t1 t2")).unit("v").legend(names("rise fall")))
        .child(candlestick_chart().label("ohlc").values(vec![vec![1.0, 2.0, 0.5, 1.5]]).legend(names("rise fall")).variant(CandlestickChartVariant::Ohlc))
}

#[test]
fn readout_names_the_latest_period() {
    let (app, _) = start::<Probe>();
    assert!(app.shows("T2") && app.shows("5.50 5.80 4.20 4.50 V") && app.shows("FALL") && app.shows("RISE"), "{:?}", app.screen().texts());
}
