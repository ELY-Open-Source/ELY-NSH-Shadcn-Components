//! Hardware whose entries have no name leaves them out and keeps the others' indices; a button that goes takes what it turned on with it.

use std::time::{Duration, SystemTime};

use ely_nsh_shadcn::{tokens::dial, *};
use nsh_core::{Checked, EventKind, EventPayload, platform::Os, prelude::{text, *}, time::Clock};
use nsh_testing::Headless;

use crate::{listens, start, start_on};

/// `words` as shared strings.
fn names<const N: usize>(words: [&'static str; N]) -> Vec<SharedString> {
    words.map(SharedString::from).to_vec()
}

/// A line that reads `said:` and what was reported.
fn heard(said: Signal<String>) -> impl IntoElement {
    text(move || format!("said:{}", said.get()))
}

/// Whether what was reported is `said`, and no more.
fn says(app: &Headless, said: &str) -> bool {
    app.screen().texts().contains(&format!("said:{said}").as_str())
}

/// Presses each of `targets` in turn.
fn press_all(app: &mut Headless, targets: &[&str]) {
    for target in targets {
        app.press(&format!("label:{target}")).unwrap();
        assert!(app.settle(), "the app never settled");
    }
}

/// `C` with a keyboard, after `keys`.
fn typed<C: Component>(keys: &[&str]) -> Headless
where
    C::Props: Default,
{
    let (mut app, _) = start::<C>();
    app.set_environment("macos", |e| e.os = Os::MacOs).unwrap();
    for key in keys {
        app.press_key(key).unwrap();
    }
    assert!(app.settle(), "the app never settled");
    app
}

#[component]
fn Encoder() -> impl IntoElement {
    let said = signal(String::new());
    view().child(endless_encoder().label("dial").items(names(["cut", " ", "drive"])).on_change(move |i: &u32| said.set(format!("change {i}")))).child(heard(said))
}

#[component]
fn Browser() -> impl IntoElement {
    let said = signal(String::new());
    let browser = push_encoder().label("preset").options(names(["init", " ", "tape"])).labels(names(["load", "active: {value}"]));
    view().child(browser.on_change(move |i: &u32| said.update(|s| *s += &format!("change {i};"))).on_push(move |i: &u32| said.update(|s| *s += &format!("push {i};")))).child(heard(said))
}

#[component]
fn Board() -> impl IntoElement {
    let said = signal(String::new());
    view().child(dot_matrix_display().label("board").messages(names(["ONE", " ", "SIX"])).on_change(move |i: &u32| said.set(format!("change {i}")))).child(heard(said))
}

#[component]
fn Voice() -> impl IntoElement {
    let said = signal(String::new());
    let voice = parameter_readout().label("voice").names(names(["CUT", " ", "RES"])).values(vec![0.5, 0.1, 0.25]).stored(vec![0.5, 0.1, 0.25]).labels(names(["{name}: {value}"]));
    view().child(voice.on_select(move |i: &u32| said.set(format!("select {i}")))).child(heard(said))
}

#[component]
fn Banks() -> impl IntoElement {
    let said = signal(String::new());
    let pads = pad_grid().label("grid").pads(names(["kick"])).banks(names(["one", " ", "six"])).labels(names(["{name}, {bank}"]));
    view().child(pads.on_bank(move |i: &u32| said.update(|s| *s += &format!("bank {i};"))).on_hit(move |e: &PadGridEvent| {
        if let PadGridEvent::Hit(p, _) = e {
            said.update(|s| *s += &format!("hit {p};"));
        }
    })).child(heard(said))
}

#[test]
fn an_entry_after_a_nameless_one_reports_its_own_index() {
    assert!(says(&typed::<Encoder>(&["tab", "up"]), "change 2"));
    assert!(says(&typed::<Browser>(&["tab", "up", "enter"]), "change 2;push 2;"));
    for (mut app, press, said) in [(start::<Board>().0, &["board: ONE"][..], "change 2"), (start::<Voice>().0, &["voice CUT: 50"], "select 2"), (start::<Banks>().0, &["six", "kick, six"], "bank 2;hit 2;")] {
        press_all(&mut app, press);
        assert!(says(&app, said), "{said}: {:?}", app.screen().texts());
    }
}

/// A transport with `words` until `turn` is pressed, then with `less`.
fn transport(words: Vec<SharedString>, less: Vec<SharedString>) -> impl IntoElement {
    let (said, gone) = (signal(String::new()), signal(false));
    let say = move |line: String| said.update(|s| *s += &format!("{line};"));
    let keys = transport_key().labels(move || if gone.get() { less.clone() } else { words.clone() });
    view()
        .child(keys.on_play(move || say("play".into())).on_pause(move || say("pause".into())).on_record(move |on: &bool| say(format!("record {on}"))))
        .child(button().label("turn").on_press(move || gone.set(true)))
        .child(heard(said))
}

#[component]
fn Recorder() -> impl IntoElement {
    transport(names(["play", "pause", "stop", "rec"]), names(["play", "pause", "stop", " "]))
}

#[test]
fn a_record_button_that_goes_disarms() {
    let (mut app, _) = start::<Recorder>();
    press_all(&mut app, &["rec", "turn"]);
    assert!(says(&app, "record true;record false;"), "{:?}", app.screen().texts());
}

#[component]
fn OneWord() -> impl IntoElement {
    transport(names(["go", " "]), vec![])
}

#[test]
fn a_transport_with_one_word_can_be_paused() {
    let (mut app, _) = start::<OneWord>();
    press_all(&mut app, &["go", "go"]);
    assert!(says(&app, "play;pause;"), "{:?}", app.screen().texts());
}

#[component]
fn StopOnly() -> impl IntoElement {
    transport(names([" ", " ", "stop", " "]), vec![])
}

#[test]
fn a_key_of_a_button_that_is_not_there_does_nothing() {
    let app = typed::<StopOnly>(&["tab", "p", "r"]);
    assert!(says(&app, ""), "{:?}", app.screen().texts());
}

#[component]
fn Shift() -> impl IntoElement {
    let (said, gone) = (signal(String::new()), signal(false));
    let key = shift_key().labels(move || names([if gone.get() { " " } else { "shift" }, "latched"])).secondary(names(["save"]));
    view()
        .child(key.on_shift(move |on: &bool| said.update(|s| *s += &format!("{on};"))))
        .child(button().label("turn").on_press(move || gone.set(true)))
        .child(heard(said))
}

#[test]
fn a_shift_key_that_goes_lets_go() {
    let mut app = typed::<Shift>(&["tab", "enter"]);
    // Return holds it, lets it go, then latches it.
    assert!(says(&app, "true;false;true;"), "{:?}", app.screen().texts());
    press_all(&mut app, &["turn"]);
    assert!(says(&app, "true;false;true;false;"), "{:?}", app.screen().texts());
}

/// A wheel and a strip whose modes lose their names on one press and have them back on the next.
#[component]
fn Modes() -> impl IntoElement {
    let gone = signal(false);
    let words = move |of: [&'static str; 2]| if gone.get() { names([" ", " "]) } else { names(of) };
    view()
        .child(button().label("turn").on_press(move || gone.set(!gone.get())))
        .child(jog_wheel().label("wheel").modes(move || words(["jog", "scrub"])))
        .child(touch_strip().label("strip").modes(move || words(["pitch", "mod"])))
}

#[test]
fn a_mode_goes_back_to_the_apps_once_there_is_no_choice() {
    let (mut app, _) = start::<Modes>();
    let on = |app: &Headless, name: &str| app.screen().accessibility_state(&format!("label:{name}")).unwrap().checked == Some(Checked::True);
    press_all(&mut app, &["scrub", "mod"]);
    assert!(on(&app, "scrub") && on(&app, "mod"));
    press_all(&mut app, &["turn", "turn"]);
    assert!(on(&app, "jog") && on(&app, "pitch"));
}

/// Two modes of each until `turn` is pressed, then the first alone, then both again.
#[component]
fn Shrinking() -> impl IntoElement {
    let less = signal(false);
    let words = move |of: [&'static str; 2]| names(of)[..if less.get() { 1 } else { 2 }].to_vec();
    view()
        .child(button().label("turn").on_press(move || less.set(!less.get())))
        .child(crossfader().label("bus").curves(move || words(["smooth", "sharp"])))
        .child(jog_wheel().label("wheel").modes(move || words(["jog", "scrub"])))
        .child(touch_strip().label("strip").modes(move || words(["pitch", "mod"])))
}

#[test]
fn a_mode_that_is_gone_is_not_the_one_at_work() {
    let (mut app, _) = start::<Shrinking>();
    press_all(&mut app, &["sharp", "scrub", "mod", "turn", "turn"]);
    for name in ["smooth", "jog", "pitch"] {
        assert_eq!(app.screen().accessibility_state(&format!("label:{name}")).unwrap().checked, Some(Checked::True), "{name}");
    }
}

#[component]
fn Levers() -> impl IntoElement {
    let other = signal(false);
    view()
        .child(button().label("turn").on_press(move || other.set(true)))
        .child(toggle_lever().labels(move || names(["phantom", if other.get() { "slope" } else { "pad" }])).positions(vec![names(["on", "off"]), names(["on", "off"])]))
}

#[test]
fn a_new_name_leaves_the_other_lever_as_thrown() {
    let (mut app, _) = start::<Levers>();
    press_all(&mut app, &["phantom: on", "turn"]);
    assert!(app.screen().matches("label:phantom: off").unwrap(), "the lever went back");
    assert!(app.screen().matches("label:slope: on").unwrap());
}

#[component]
fn Nameless() -> impl IntoElement {
    parameter_readout().label("voice").names(names([" "])).values(vec![0.5]).stored(vec![0.3]).labels(names(["{name}: {value}", "edited"]))
}

#[test]
fn a_parameter_without_a_name_is_not_edited() {
    let (app, _) = start::<Nameless>();
    assert!(!app.shows("edited") && app.screen().matches("label:voice").unwrap(), "{:?}", app.screen().texts());
}

/// Pads whose spoken names say nothing.
#[component]
fn Unspoken() -> impl IntoElement {
    view().child(pad_grid().label("grid").pads(names(["kick"])).labels(names(["{bank}"]))).child(drum_pad().pads(names(["snare"])).labels(vec![" ".into()]))
}

#[test]
fn a_pad_whose_line_says_nothing_is_called_by_its_name() {
    let (app, _) = start::<Unspoken>();
    assert!(app.screen().matches("label:kick").unwrap() && app.screen().matches("label:snare").unwrap());
}

#[component]
fn Silent() -> impl IntoElement {
    view()
        .child(vu_meter().label("vu").values(vec![f32::NAN]).readout("{value} vu"))
        .child(peak_meter().label("peak").values(vec![f32::NEG_INFINITY, f32::NAN]).labels(names([" ", " ", " ", "{value} db"])))
}

#[test]
fn levels_that_are_no_numbers_read_as_a_dash() {
    let (app, _) = start::<Silent>();
    assert!(app.shows("– vu") && app.shows("– db"), "{:?}", app.screen().texts());
}

#[component]
fn Endless() -> impl IntoElement {
    let said = signal(String::new());
    view().child(knob().label("gain").value(0.0).min(-3e38).max(3e38).on_change(move |v: &f32| said.set(format!("{}", (0.0..1e37).contains(v))))).child(heard(said))
}

#[test]
fn a_key_moves_a_dial_of_any_range_by_a_step() {
    let app = typed::<Endless>(&["tab", "up"]);
    assert!(says(&app, "true"), "{:?}", app.screen().texts());
}

#[component]
fn Slow() -> impl IntoElement {
    let said = signal(String::new());
    let say = move |v: &f32| said.update(|s| *s += &format!("{v:.0};"));
    view()
        .child(bpm_display().label("tempo").labels(names(["tap"])).on_change(say))
        .child(tempo_tap().label("pad").on_change(say))
        .child(heard(said))
}

#[test]
fn taps_three_seconds_apart_set_the_slowest_tempo() {
    let (mut app, _) = start_on::<Slow>(Clock::manual(SystemTime::UNIX_EPOCH));
    app.pause_clock().unwrap();
    for _ in 0..2 {
        app.press("label:tap").unwrap();
        app.press("label:pad").unwrap();
        app.run_for(Duration::from_secs(3)).unwrap();
    }
    assert!(says(&app, "20;20;"), "{:?}", app.screen().texts());
}

/// Meters of which one channel is no level until `next` is pressed.
#[component]
fn Broken() -> impl IntoElement {
    let fine = signal(false);
    let levels = move || vec![-12.0, if fine.get() { -9.0 } else { f32::INFINITY }];
    view()
        .child(view().size(px(44.0)).role(nsh_core::AccessibilityRole::Button).label("next").focusable(true).on_press(move || fine.set(true)))
        .child(vu_meter().label("vu").values(levels).readout("{value} vu"))
        .child(peak_meter().label("peak").values(levels).labels(names([" ", " ", " ", "{value} db"])))
}

#[test]
fn a_level_that_is_no_number_leaves_the_others_heard() {
    let (mut app, _) = start::<Broken>();
    assert!(app.shows("−12.0 vu") && app.shows("−12.0 db"), "{:?}", app.screen().texts());
    press_all(&mut app, &["next"]);
    assert!(app.shows("−9.0 vu") && app.shows("−9.0 db"), "{:?}", app.screen().texts());
}

/// A knob of `range` in steps of `step` from `value` that says each value it reports.
fn stepping(value: f32, range: (f32, f32), step: f32) -> impl IntoElement {
    let said = signal(String::new());
    view().child(knob().label("gain").value(value).min(range.0).max(range.1).step(step).on_change(move |v: &f32| said.update(|s| *s += &format!("{v:?};")))).child(heard(said))
}

#[component]
fn Fine() -> impl IntoElement {
    stepping(0.0, (-1e8, 1e8), 0.1)
}

#[component]
fn Vast() -> impl IntoElement {
    stepping(-3e38, (-3e38, 3e38), 5e37)
}

#[component]
fn Tenths() -> impl IntoElement {
    stepping(-0.1, (-0.3, 0.3), 0.1)
}

#[component]
fn Full() -> impl IntoElement {
    stepping(1.0, (0.0, 1.0), 0.4)
}

#[test]
fn a_dial_counts_in_whole_steps() {
    let app = typed::<Fine>(&["tab", "up"]);
    assert!(says(&app, "0.1;"), "{:?}", app.screen().texts());
    let app = typed::<Vast>(&["tab", "pageup"]);
    assert!(says(&app, &format!("{:?};", 2e38_f32)), "{:?}", app.screen().texts());
    let app = typed::<Tenths>(&["tab", "up", "down", "up"]);
    assert!(says(&app, "0.0;-0.1;0.0;"), "{:?}", app.screen().texts());
}

#[test]
fn a_dial_at_its_stop_reports_nothing() {
    let app = typed::<Full>(&["tab", "up", "end", "down"]);
    assert!(says(&app, "0.8;"), "{:?}", app.screen().texts());
}

#[component]
fn Uneven() -> impl IntoElement {
    stepping(0.7, (0.0, 0.7), 0.2)
}

#[component]
fn Cosmic() -> impl IntoElement {
    stepping(5e22, (-3e23, 3e23), 5e22)
}

#[test]
fn a_dial_has_a_detent_at_its_end_and_at_zero() {
    let app = typed::<Uneven>(&["tab", "down", "end"]);
    assert!(says(&app, "0.6;0.7;"), "{:?}", app.screen().texts());
    let app = typed::<Cosmic>(&["tab", "down"]);
    assert!(says(&app, "0.0;"), "{:?}", app.screen().texts());
}

/// The values of [`Smooth`]'s knobs: a drag's position does not hold them exactly.
const SMOOTH: [f32; 4] = [0.1, 0.3, 0.6, 0.7];

/// Knobs without steps, along the top.
#[component]
fn Smooth() -> impl IntoElement {
    let said = signal(String::new());
    let one = move |v: f32| knob().label(format!("k{v}")).value(v).on_change(move |to: &f32| said.update(|s| *s += &format!("{v}:{to:?};")));
    view().child(view().flex_row().children(SMOOTH.map(one))).child(heard(said))
}

#[test]
fn a_drag_that_ends_where_it_began_reports_nothing() {
    let (mut app, seen) = start::<Smooth>();
    let knobs: Vec<_> = app.screen().layout_nodes().iter().map(|n| n.id).filter(|&id| listens(&seen.lock().unwrap(), id, EventKind::PanEnd)).collect();
    assert_eq!(knobs.len(), SMOOTH.len());
    let let_go = |id, value: f32| {
        let origin = point(px(0.0), px(0.0));
        let value_y = Some(dial::TRAVEL * (1.0 - value));
        app.engine().control().dispatch_event(id, EventKind::PanEnd, EventPayload::Pan { origin, translation: origin, velocity_x: 0.0, velocity_y: 0.0, value_x: None, value_y });
    };
    for (&id, value) in knobs.iter().zip(SMOOTH) {
        let_go(id, value);
    }
    let_go(knobs[0], 0.5);
    assert!(app.settle(), "the app never settled");
    assert!(says(&app, "0.1:0.5;"), "{:?}", app.screen().texts());
}

static BAD: std::sync::Mutex<f32> = std::sync::Mutex::new(0.0);

#[component]
fn Unreal() -> impl IntoElement {
    let bad = *BAD.lock().unwrap();
    view().children([
        analog_gauge().label("a").value(bad).into_element(),
        battery_gauge().label("a").value(bad).into_element(),
        bpm_display().label("a").value(bad).into_element(),
        crossfader().label("a").value(bad).into_element(),
        dual_knob().labels(names(["a", "b", "{outer} {inner}"])).outer(bad).inner(bad).into_element(),
        fader_bank().label("a").channels(names(["a"])).values(vec![bad]).labels(names(["main", "{value} db"])).into_element(),
        knob().label("a").value(bad).into_element(),
        led_bar().label("a").value(bad).readout("{value}%").into_element(),
        led_ring().label("a").value(bad).into_element(),
        parameter_readout().label("a").names(names(["a"])).values(vec![bad]).stored(vec![bad]).labels(names(["{name} {value}", "edited"])).into_element(),
        peak_meter().label("a").values(vec![bad]).labels(names(["a", "b", "c", "{value} db"])).into_element(),
        touch_strip().label("a").value(bad).labels(names(["hold", "{value}"])).into_element(),
        vu_meter().label("a").values(vec![bad]).readout("{value} vu").into_element(),
        xy_pad().label("a").value(vec![bad, bad]).labels(names(["x", "y", "{x} {y}"])).into_element(),
    ])
}

#[test]
fn no_part_says_or_reads_a_number_that_is_none() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        *BAD.lock().unwrap() = bad;
        let (app, seen) = start::<Unreal>();
        let read = seen.lock().unwrap().iter().filter_map(|item| match item {
            nsh_core::MountItem::ViewProps { props, .. } => Some(format!("{:?} {:?}", props.accessibility.label, props.accessibility.value)),
            _ => None,
        }).collect::<Vec<_>>();
        let wrong: Vec<_> = app.screen().texts().iter().map(ToString::to_string).chain(read).filter(|t| t.contains("NaN") || t.contains("inf")).collect();
        assert!(wrong.is_empty(), "{bad}: {wrong:?}");
    }
}
