//! Controls, displays and meters whose optional words are a single space have no control for them and no blank line, and long words keep to a narrow phone.

use std::sync::{Mutex, atomic::{AtomicUsize, Ordering}};

use ely_nsh_shadcn::*;
use nsh_core::prelude::*;
use nsh_testing::Headless;

use crate::{LONG_LABEL, past_width, shared_touches, start_wide};

/// The narrowest phone.
const PHONE: Points = Points(320.0);

/// `n` times `word`.
fn words(word: &'static str, n: usize) -> Vec<SharedString> {
    vec![word.into(); n]
}

/// Every control, display and meter with `word` for each optional text, `item` for each entry of its lists and `must` for its name.
fn all(word: &'static str, item: &'static str, must: &'static str) -> Vec<(&'static str, AnyElement)> {
    let two = || -> Vec<SharedString> { vec![item.into(), if item == LONG_LABEL { item } else { " " }.into()] };
    // An end of a small scale has room for one short word on a line.
    let end = if word == LONG_LABEL { "one two six ten one two six ten" } else { word };
    let ends = [ely_nsh_shadcn::Size::Small, ely_nsh_shadcn::Size::Large];
    let mut all = vec![];
    for (variant, size) in [AnalogGaugeVariant::Default, AnalogGaugeVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("analog_gauge", analog_gauge().label(must).value(3.0).min(0.0).max(10.0).labels(vec![word.into(), end.into(), end.into()]).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [BatteryGaugeVariant::Cells, BatteryGaugeVariant::Bar].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("battery_gauge", battery_gauge().label(must).value(0.1).labels(words(word, 3)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [BatteryGaugeVariant::Cells, BatteryGaugeVariant::Bar].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("battery_gauge", battery_gauge().label(must).value(0.5).charging(true).labels(words(word, 3)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [BpmDisplayVariant::Default, BpmDisplayVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("bpm_display", bpm_display().label(must).value(120.0).connected(true).labels(words(word, 3)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [ClockDisplayVariant::Default, ClockDisplayVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("clock_display", clock_display().label(must).value(50_000_u32).modes(two()).mode(1_u32).connected(true).labels(words(word, 3)).variant(variant).size(size).into_element()));
    }
    for variant in [CrossfaderVariant::Default, CrossfaderVariant::Filled] {
        all.push(("crossfader", crossfader().label(must).labels(words(word, 3)).curves(two()).variant(variant).into_element()));
    }
    for (variant, size) in [DotMatrixDisplayVariant::Default, DotMatrixDisplayVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("dot_matrix_display", dot_matrix_display().label(must).messages(two()).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [DrumPadVariant::Default, DrumPadVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("drum_pad", drum_pad().pads(two()).labels(words(word, 2)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [DualKnobVariant::Default, DualKnobVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("dual_knob", dual_knob().labels(vec![must.into(), must.into(), word.into()]).outer(0.3).inner(0.6).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [EndlessEncoderVariant::Ring, EndlessEncoderVariant::Bare].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("endless_encoder", endless_encoder().label(must).items(two()).readout(word).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [FaderVariant::Default, FaderVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("fader", fader().label(must).value(0.4).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [FaderBankVariant::Default, FaderBankVariant::Strips].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("fader_bank", fader_bank().label(must).channels(two()).labels(words(word, 2)).values(vec![-6.0, 0.0]).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [JogWheelVariant::Default, JogWheelVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("jog_wheel", jog_wheel().label(must).modes(two()).readout(word).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [KnobVariant::Default, KnobVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("knob", knob().label(must).value(0.4).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [LcdReadoutVariant::Default, LcdReadoutVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("lcd_readout", lcd_readout().label(must).lines(vec![item.into(), item.into(), item.into()]).labels(words(word, 1)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [LedBarVariant::Block, LedBarVariant::Dot].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("led_bar", led_bar().label(must).value(0.4).segments(32_u32).readout(word).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [LedRingVariant::Default, LedRingVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("led_ring", led_ring().label(must).value(0.4).modes(two()).readout(word).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [PadGridVariant::Default, PadGridVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("pad_grid", pad_grid().label(must).pads(two()).banks(two()).labels(words(word, 2)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [ParameterReadoutVariant::Default, ParameterReadoutVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("parameter_readout", parameter_readout().label(must).names(two()).values(vec![0.4]).labels(words(word, 2)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [PeakMeterVariant::Zones, PeakMeterVariant::Mono].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("peak_meter", peak_meter().label(must).channels(two()).values(vec![-3.0, -12.0]).labels(words(word, 4)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [PushEncoderVariant::Window, PushEncoderVariant::Plain].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("push_encoder", push_encoder().label(must).options(two()).labels(words(word, 2)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [SegmentDisplayVariant::Default, SegmentDisplayVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("segment_display", segment_display().label(must).value("12.5").unit(word).places(4_u32).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [ShiftKeyVariant::Default, ShiftKeyVariant::Secondary].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("shift_key", shift_key().labels(vec![must.into(), word.into(), word.into()]).secondary(two()).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [SignalBarsVariant::Default, SignalBarsVariant::Status].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("signal_bars", signal_bars().label(must).total(4_u32).labels(words(word, 2)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [SteppedKnobVariant::Default, SteppedKnobVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("stepped_knob", stepped_knob().label(must).positions(vec![item.into(), " ".into(), item.into()]).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [TapeCounterVariant::Default, TapeCounterVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("tape_counter", tape_counter().label(must).value(42).labels(words(word, 2)).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [ToggleLeverVariant::Bat, ToggleLeverVariant::Rocker].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("toggle_lever", toggle_lever().labels(vec![must.into(), " ".into()]).positions(vec![two(), two()]).variant(variant).size(size).into_element()));
    }
    for variant in [TouchStripVariant::Cells, TouchStripVariant::Ribbon] {
        all.push(("touch_strip", touch_strip().label(must).modes(two()).labels(words(word, 2)).variant(variant).into_element()));
    }
    for (variant, size) in [TransportKeyVariant::Default, TransportKeyVariant::Strip].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("transport_key", transport_key().labels(vec![item.into(), item.into(), word.into(), item.into(), word.into(), item.into(), item.into(), word.into()]).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [VuMeterVariant::Default, VuMeterVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("vu_meter", vu_meter().label(must).channels(two()).values(vec![-3.0, 1.0]).readout(word).variant(variant).size(size).into_element()));
    }
    for (variant, size) in [XYPadVariant::Default, XYPadVariant::Filled].into_iter().flat_map(|v| ends.map(|s| (v, s))) {
        all.push(("xy_pad", xy_pad().label(must).labels(words(word, 4)).variant(variant).size(size).into_element()));
    }
    all
}

/// Which of [`all`] is shown; the engine renders on a thread of its own.
static AT: AtomicUsize = AtomicUsize::new(0);

/// The name of the one shown; none past the last.
static NAME: Mutex<Option<&str>> = Mutex::new(None);

/// The one of [`all`] at [`AT`].
fn shown(word: &'static str, item: &'static str, must: &'static str) -> View {
    let (name, element) = all(word, item, must).into_iter().nth(AT.load(Ordering::SeqCst)).unzip();
    *NAME.lock().unwrap() = name;
    view().w(PHONE).children(element.into_iter().collect::<Vec<_>>())
}

#[component]
fn Blank() -> impl IntoElement {
    shown(" ", "word", "word")
}

#[component]
fn Emptied() -> impl IntoElement {
    shown(" ", " ", "word")
}

#[component]
fn Long() -> impl IntoElement {
    shown(LONG_LABEL, LONG_LABEL, LONG_LABEL)
}

/// What each of [`all`] does wrong under `check`, by its name.
fn wrongs(check: fn() -> Vec<String>) -> Vec<String> {
    let mut wrong = Vec::new();
    for at in 0.. {
        AT.store(at, Ordering::SeqCst);
        let found = std::panic::catch_unwind(check);
        let Some(name) = *NAME.lock().unwrap() else { break };
        match found {
            Ok(found) if found.is_empty() => {}
            Ok(found) => wrong.push(format!("{at} {name}: {found:?}")),
            Err(e) => wrong.push(format!("{at} {name}: {}", e.downcast_ref::<String>().cloned().unwrap_or_default())),
        }
    }
    wrong
}

/// The blank lines of the one shown; the free cells of an LCD are blank by design.
fn wordless(app: &Headless) -> Vec<String> {
    if *NAME.lock().unwrap() == Some("lcd_readout") {
        return vec![];
    }
    app.screen().layout_nodes().iter().filter(|n| !n.hidden && n.text.as_ref().is_some_and(|t| t.text.text.trim().is_empty())).map(|_| "a blank line".to_string()).collect()
}

/// The lines that say nothing.
fn silent() -> Vec<String> {
    wordless(&start_wide::<Blank>(PHONE).0)
}

/// The lines and controls left where every entry says nothing.
fn left() -> Vec<String> {
    wordless(&start_wide::<Emptied>(PHONE).0)
}

/// What reaches past a narrow phone's edge.
fn squeezed() -> Vec<String> {
    let (app, seen) = start_wide::<Long>(PHONE);
    past_width(&app, &seen.lock().unwrap(), PHONE)
}

/// The buttons a touch presses two of, where words are long.
fn crossed() -> Vec<String> {
    let (_, seen) = start_wide::<Long>(PHONE);
    let shared = shared_touches(&seen.lock().unwrap());
    shared
}

/// One after the other, as all use [`AT`].
#[test]
fn a_space_is_no_word_and_long_words_keep_to_a_phone() {
    let (blank, emptied, long, shared) = (wrongs(silent), wrongs(left), wrongs(squeezed), wrongs(crossed));
    assert!(blank.is_empty() && emptied.is_empty() && long.is_empty() && shared.is_empty(), "BLANK\n{}\nEMPTIED\n{}\nLONG\n{}\nSHARED\n{}", blank.join("\n"), emptied.join("\n"), long.join("\n"), shared.join("\n"));
}
