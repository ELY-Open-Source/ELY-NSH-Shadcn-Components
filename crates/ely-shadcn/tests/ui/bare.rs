//! 0211 to 0230 and 0343 to 0360 with odd data: no control without a name, and no number that is none on screen or read out.

use std::sync::atomic::{AtomicU32, Ordering};

use ely_nsh_shadcn::*;
use nsh_core::{MountItem, prelude::*};

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Signals() -> impl IntoElement {
    view()
        .child(waveform().label("a"))
        .child(oscilloscope().label("b"))
        .child(spectrum_analyzer().label("c"))
        .child(envelope_editor().label("d"))
        .child(lfo_shape().label("e"))
        .child(filter_curve().label("f"))
        .child(eq_curve().label("g"))
        .child(goniometer().label("h"))
        .child(sample_slicer().label("i").values(vec![0.5]))
        .child(tape_reel().label("j"))
}

#[component]
fn Panels() -> impl IntoElement {
    view()
        .child(device_panel().label("a"))
        .child(module_rack().label("b").modules(names("x y")).values(vec![1, 1]))
        .child(patch_cable().label("c").jacks(names("x y")))
        .child(patch_bay().label("d").outputs(names("x y")).inputs(names("z")).values(vec![0, 0]))
        .child(grid_label_strip().label("e").names(names("x y z")))
        .child(silkscreen_label().text("f"))
        .child(page_indicator_leds().label("g"))
        .child(mode_selector().label("h").modes(names("x y")))
}

#[test]
fn nothing_is_there_without_a_name() {
    start::<Signals>();
    let (app, _) = start::<Panels>();
    assert!(app.screen().matches("role:button[z]").unwrap(), "a patched input keeps its own name: {:?}", app.screen().texts());
}

/// The bits of the number the components below are given; the engine renders on a thread of its own.
static GIVEN: AtomicU32 = AtomicU32::new(0);

/// Held by a test while it gives numbers.
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// [`given`] for the charts, which write a number out in full: a trillion stands for the greatest, a thousandth for the least.
fn wide() -> f64 {
    match given() {
        f32::MAX => 1e12,
        f32::MIN_POSITIVE => 1e-3,
        x => x.into(),
    }
}

/// `C` started, or what the harness has against it.
fn tried<C: nsh_core::element::Component>() -> Result<(nsh_testing::Headless, crate::Seen), String>
where
    C::Props: Default,
{
    std::panic::catch_unwind(start::<C>).map_err(|e| e.downcast_ref::<String>().cloned().unwrap_or_else(|| "panicked".into()))
}

fn given() -> f32 {
    f32::from_bits(GIVEN.load(Ordering::SeqCst))
}

#[component]
fn Echo() -> impl IntoElement {
    nsh_core::prelude::text(format!("{:?}", given()))
}

macro_rules! given {
    ($($name:ident: |$x:ident| $part:expr;)*) => {
        $(#[component]
        fn $name() -> impl IntoElement {
            let $x = given();
            view().child($part)
        })*

        #[test]
        fn odd_numbers_stop_nothing_and_are_never_shown() {
            let _turn = TURN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut wrong = Vec::new();
            for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, f32::MIN_POSITIVE, -1.0, 0.0] {
                GIVEN.store(x.to_bits(), Ordering::SeqCst);
                let (app, _) = start::<Echo>();
                assert_eq!(app.screen().texts().join(" "), format!("{x:?}"), "the number reaches the engine");
                $('one: {
                    let (mut app, seen) = match tried::<$name>() {
                        Ok(started) => started,
                        Err(why) => {
                            wrong.push(format!("{} given {x}: {why}", stringify!($name)));
                            break 'one;
                        }
                    };
                    if app.screen().matches("label:play").unwrap() {
                        app.press("label:play").unwrap();
                    }
                    let read = seen.lock().unwrap().iter().filter_map(|item| match item {
                        MountItem::ViewProps { props, .. } => Some(format!("{:?} {:?}", props.accessibility.label, props.accessibility.value)),
                        _ => None,
                    }).collect::<Vec<_>>().join(" ");
                    let shown = format!("{} {read}", app.screen().texts().join(" "));
                    if shown.contains("NaN") || shown.contains("inf") {
                        wrong.push(format!("{} given {x}: {shown}", stringify!($name)));
                    }
                })*
            }
            assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        }
    };
}

given! {
    Wave: |x| waveform().label("a").peaks(vec![x, 0.5]).value(x).duration(x).playing(true);
    Scope: |x| oscilloscope().label("a").samples(vec![x, 0.0]).rate(x);
    Bands: |x| spectrum_analyzer().label("a").values(vec![x, 0.5]).labels(names("{freq}/{db} hold"));
    Stages: |x| envelope_editor().label("a").values(vec![x; 4]).labels(names("A D S R {stage}:{value} {stage}"));
    Wobble: |x| lfo_shape().label("a").values(vec![x; 2]).labels(names("rate depth sync {value}"));
    Filter: |x| filter_curve().label("a").values(vec![x; 2]).labels(names("cut res {freq}/{q}"));
    Eq: |x| eq_curve().label("a").values(vec![x; 8]).bands(names("1 2 3 4")).labels(names("{band}/{freq}/{gain} off {band}"));
    Phase: |x| goniometer().label("a").value(x).level(x).labels(names("L R corr {value} warn"));
    Slices: |x| sample_slicer().label("a").peaks(vec![x, 0.5]).values(vec![x, 0.5]).duration(x).labels(names("slice{n} cut{n} {n}"));
    Reel: |x| tape_reel().label("a").value(x).duration(x).labels(names("play stop back on {time}"));
    Lines: |_x| line_chart().label("a").series(names("s t")).values(vec![vec![wide(), 1.0], vec![2.0, wide()]]).ticks(names("p q"));
    Bars: |_x| bar_chart().label("a").series(names("s t")).values(vec![vec![wide(), 1.0], vec![2.0, wide()]]).categories(names("p q"));
    Boxes: |_x| box_plot().label("a").groups(names("s t")).values(vec![vec![wide(), 1.0, 2.0], vec![wide()]]);
    Candles: |_x| candlestick_chart().label("a").values(vec![vec![1.0, 2.0, 0.5, 1.5], vec![1.0, wide(), wide(), wide()]]).ticks(names("p q")).legend(names("rise fall open high low close"));
    Tip: |_x| chart_tooltip().title("a").rows(names("s t")).values(vec![wide(), 1.0]);
    Funnel: |_x| funnel_chart().label("a").stages(names("s t")).values(vec![wide(), 1.0]);
    Dial: |_x| gauge_chart().label("a").value(wide()).max(wide());
    Heat: |_x| heatmap().label("a").rows(names("s t")).columns(names("p q")).values(vec![vec![wide(), 1.0], vec![2.0, wide()]]);
    Pie: |_x| pie_chart().label("a").slices(names("s t")).values(vec![wide(), 1.0]);
    Radar: |_x| radar_chart().label("a").axes(names("p q r")).series(names("s")).values(vec![vec![wide(), 1.0, 2.0]]);
    Sankey: |_x| sankey_chart().label("a").nodes(names("p q r")).links(vec![vec![0.0, 1.0, wide()], vec![wide(), 2.0, 1.0]]);
    Scatter: |_x| scatter_chart().label("a").series(names("s")).points(vec![vec![0.0, wide(), 1.0], vec![0.0, 1.0, 2.0, wide()]]);
    Spark: |_x| sparkline().label("a").values(vec![1.0, wide()]);
    Tree: |_x| treemap().label("a").items(names("s t")).values(vec![wide(), 1.0]);
}

/// Lists of `n` where the other lists have two, and indices past every end.
macro_rules! shapes {
    ($($name:ident: |$n:ident| $part:expr;)*) => {
        $(#[component]
        fn $name() -> impl IntoElement {
            let $n = given() as usize;
            view().child($part)
        })*

        #[test]
        fn lists_that_are_empty_short_or_uneven_stop_nothing() {
            let _turn = TURN.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut wrong = Vec::new();
            for n in [0, 1, 3] {
                GIVEN.store((n as f32).to_bits(), Ordering::SeqCst);
                $(if let Err(why) = tried::<$name>() {
                    wrong.push(format!("{} of {n}: {why}", stringify!($name)));
                })*
            }
            assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        }
    };
}

fn few(n: usize) -> Vec<SharedString> {
    names("x y z").into_iter().take(n).collect()
}

shapes! {
    FewPeaks: |n| waveform().label("a").peaks(vec![0.5; n]);
    FewSamples: |n| oscilloscope().label("a").samples(vec![0.5; n]);
    FewBands: |n| spectrum_analyzer().label("a").values(vec![0.5; n]);
    FewStages: |n| envelope_editor().label("a").values(vec![0.5; n]);
    FewWobbles: |n| lfo_shape().label("a").value(9u32).values(vec![0.5; n]);
    FewFilters: |n| filter_curve().label("a").value(9u32).values(vec![0.5; n]);
    FewEqs: |n| eq_curve().label("a").bands(few(n)).values(vec![0.5; 3]);
    FewCuts: |n| sample_slicer().label("a").values(vec![0.5; n]).peaks(vec![0.5; n]);
    FewModules: |n| module_rack().label("a").modules(few(n)).values(vec![1, 9]);
    FewJacks: |n| patch_cable().label("a").jacks(few(n)).values(vec![9, 9]);
    FewPatches: |n| patch_bay().label("a").outputs(few(n)).inputs(names("p q")).values(vec![0, 9, 9, 9]);
    FewStrips: |n| grid_label_strip().label("a").names(few(n));
    FewModes: |n| mode_selector().label("a").modes(few(n)).value(9u32).labels(names("next now"));
    FewLines: |n| line_chart().label("a").series(few(n)).values(vec![vec![1.0; n], vec![1.0; 2]]).ticks(few(n));
    FewBars: |n| bar_chart().label("a").series(few(n)).values(vec![vec![1.0; n], vec![1.0; 2]]).categories(few(n));
    FewBoxes: |n| box_plot().label("a").groups(few(n)).values(vec![vec![1.0; n], vec![1.0; 2]]);
    FewCandles: |n| candlestick_chart().label("a").values(vec![vec![1.0; n]; n]).ticks(few(2)).legend(few(n));
    FewKeys: |n| chart_legend().label("a").items(few(n));
    FewTips: |n| chart_tooltip().title("a").rows(few(n)).values(vec![1.0; 2]);
    FewFunnels: |n| funnel_chart().label("a").stages(few(n)).values(vec![1.0; 2]);
    FewHeats: |n| heatmap().label("a").rows(few(n)).columns(names("p q")).values(vec![vec![1.0; n]; 2]);
    FewPies: |n| pie_chart().label("a").slices(few(n)).values(vec![1.0; 2]);
    FewRadars: |n| radar_chart().label("a").axes(few(n)).series(few(n)).values(vec![vec![1.0; 2]; 2]);
    FewSankeys: |n| sankey_chart().label("a").nodes(few(n)).links(vec![vec![0.0, 1.0, 1.0], vec![0.0, 9.0, 1.0], vec![0.0; n]]);
    FewScatters: |n| scatter_chart().label("a").series(few(n)).points(vec![vec![0.0, 1.0, 1.0], vec![9.0, 1.0, 1.0], vec![0.0; n]]);
    FewSparks: |n| sparkline().label("a").values(vec![1.0; n]);
    FewTrees: |n| treemap().label("a").items(few(n)).values(vec![1.0; 2]);
}
