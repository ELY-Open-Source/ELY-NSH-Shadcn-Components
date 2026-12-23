//! 0211 LineChart: the latest values stand beside the title, a finger or the keys read a row, and odd data draws without a word out of place.

use ely_nsh_shadcn::{LineChartVariant, line_chart};
use nsh_core::{platform::Os, prelude::*};
use nsh_testing::{DragOptions, Headless};

use crate::{start, start_desktop};

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(line_chart().label("level").series(names("pre line")).values(vec![vec![-12.0, -6.5, -9.0], vec![-20.0, -18.0, -15.5]]).ticks(names("a b c")).unit("dbfs").on_hover(move |i: &Option<u32>| said.set(format!("row {i:?}"))))
        .child(line_chart().label("room").values(vec![vec![3.0, 4.0]]).unit("%").variant(LineChartVariant::Area))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn the_latest_values_show_and_a_finger_reads_a_row() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("−9.0 dbfs") && app.shows("−15.5 dbfs") && app.shows("4%"), "{:?}", app.screen().texts());
    app.drag_and_hold("id:scrub >> nth=0", point(px(-400.0), px(0.0)), DragOptions::default()).unwrap();
    assert!(app.shows("said:row Some(0)") && app.shows("−12.0 dbfs") && app.shows("−20.0 dbfs"), "{:?}", app.screen().texts());
    app.drop_held().unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:row None") && app.shows("−9.0 dbfs"), "{:?}", app.screen().texts());
}

#[test]
fn a_finger_drawn_up_or_down_is_left_to_the_page() {
    let (mut app, _) = start::<Probe>();
    app.drag_and_hold("id:scrub >> nth=0", point(px(0.0), px(-60.0)), DragOptions::default()).unwrap();
    assert!(app.shows("said:"), "{:?}", app.screen().texts());
}

#[test]
fn the_keys_read_a_row_and_escape_lets_go() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    app.press_key("tab").unwrap();
    app.press_key("home").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:row Some(0)") && app.shows("−12.0 dbfs"), "{:?}", app.screen().texts());
    app.press_key("right").unwrap();
    assert!(app.shows("said:row Some(1)") && app.shows("−6.5 dbfs"), "{:?}", app.screen().texts());
    let plot = app.screen().accessibility(Some("role:image[level]")).unwrap().expect("the plot is an image");
    assert_eq!(plot.value.as_deref(), Some("b, pre −6.5 dbfs, line −18.0 dbfs"));
    app.press_key("escape").unwrap();
    assert!(app.shows("said:row None"), "{:?}", app.screen().texts());
}

#[component]
fn Odd() -> impl IntoElement {
    let values = signal(vec![vec![1200.0, 48000.0, 15250.0], vec![], vec![f64::NAN, 900.0, f64::INFINITY]]);
    view()
        .child(view().label("fewer").on_press(move || values.set(vec![vec![0.1 + 0.2]])).child(text("fewer")))
        .child(line_chart().label("odd").series(names("one two three")).values(move || values.get()).ticks(names("a b c")))
        .child(line_chart().label("none").series(names("one two")))
        .child(line_chart().label("flat").values(vec![vec![5.0, 5.0]]).ticks(names("a b c d e")))
}

fn texts(app: &Headless) -> Vec<String> {
    app.screen().texts().into_iter().map(str::to_string).collect()
}

#[test]
fn a_series_without_values_is_hidden_and_what_is_no_number_shows_a_dash() {
    let app = start_desktop::<Odd>();
    let texts = texts(&app);
    assert!(texts.contains(&"15,250".into()) && texts.contains(&"–".into()), "{texts:?}");
    assert!(texts.contains(&"one".into()) && texts.contains(&"three".into()) && !texts.contains(&"two".into()), "{texts:?}");
    assert!(["10K", "50K", "0"].iter().all(|t| texts.contains(&(*t).into())), "the axis is not in thousands: {texts:?}");
    assert!(!texts.iter().any(|t| t.contains("NaN") || t.contains("inf")), "{texts:?}");
}

#[test]
fn rows_that_go_while_one_is_read_leave_no_stale_value() {
    let mut app = start_desktop::<Odd>();
    app.press_key("tab").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("end").unwrap();
    assert!(app.settle());
    app.press("label:fewer").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("0.3"), "the sum shows its noise: {:?}", app.screen().texts());
}

/// Charts in a row without a width, whose parent takes the size of what is in it.
#[component]
fn Hugged() -> impl IntoElement {
    view().flex_row().child(line_chart().label("hugged").series(names("one two")).values(vec![vec![1.0, 2.0], vec![2.0, 1.0]]).ticks(names("a b")))
}

#[test]
fn it_keeps_a_width_in_a_parent_that_hugs_it() {
    let app = start_desktop::<Hugged>();
    let layout = app.screen().layout("role:image[hugged]").unwrap().expect("the plot is laid out");
    let width = layout.bounds.size.width.0;
    assert!((150.0..=390.0).contains(&width), "the plot is {width} wide");
}
