//! 0326 BpmDisplay: a tempo in seven-segment digits with a dot that beats it, a button to tap it in and a badge while a clock sets it.

use nsh_core::{element::linked_signal, prelude::*, time::Instant};

use crate::{
    Size,
    styled::{
        badge::{BadgeVariant, badge},
        button::{ButtonVariant, button},
        look::{named, says},
        number_display::YIELD,
        segment_display::{beside, digits, screen, tall, tones},
    },
    tokens::{color, motion, radius, space},
};

/// The look of a [`BpmDisplay`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BpmDisplayVariant {
    /// Digits in the primary color on a card.
    #[default]
    Default,
    /// Light digits on a face in the primary color.
    Filled,
}

/// The props of [`BpmDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BpmDisplayProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The tempo in beats per minute, 20 to 300; the display keeps what was tapped until the app sets another.
    #[prop(default = 120.0)]
    pub value: Prop<f32>,
    /// The tap button's label (empty: no button), the unit, then the badge's word.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// An outside clock sets the tempo: the badge shows and the tap button takes no presses.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BpmDisplayVariant>,
    /// The digits' height: 24, 40 or 64 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`BpmDisplay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BpmDisplayEvent {
    /// Taps set another tempo: beats per minute, to a tenth.
    #[args(bpm)]
    Change(f32),
}

/// The slowest and the fastest tempo.
const SLOWEST: f32 = 20.0;
const FASTEST: f32 = 300.0;

/// The beats averaged into a tempo.
const BEATS: usize = 4;

/// A pause longer than this, in seconds, starts the taps anew: a late beat of the slowest tempo is none.
pub(crate) const PAUSE: f32 = 60.0 / SLOWEST * 1.5;

/// The places of the digits: three and a tenth.
const PLACES: usize = 4;

/// The steps of a tempo in a beat per minute.
const TENTHS: f32 = 10.0;

/// The share of a beat its dot takes to fade.
const FADE: f32 = 0.35;

/// `bpm` held to the tempos there are and rounded to the tenth shown; one that is not a number is the slowest.
fn tempo(bpm: f32) -> f32 {
    (bpm.max(SLOWEST).min(FASTEST) * TENTHS).round() / TENTHS
}

/// Two taps or more set the tempo, the last five counting; Space taps while the button has the focus.
#[component]
pub fn BpmDisplay(props: BpmDisplayProps, cx: Scope<BpmDisplayEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let bpm = linked_signal(move || tempo(props.value.get()));
    let taps = stored(Vec::<Instant>::new());
    let tap = move || {
        let now = nsh_core::time::now();
        let run = taps.with(|t| {
            if t.last().is_some_and(|&last| now.duration_since(last).as_secs_f32() > PAUSE) {
                t.clear();
            }
            t.push(now);
            if t.len() > BEATS + 1 {
                t.remove(0);
            }
            (now.duration_since(t[0]).as_secs_f32(), t.len() - 1)
        });
        if let (seconds, beats @ 1..) = run {
            let to = tempo(60.0 * beats as f32 / seconds);
            bpm.set(to);
            cx.emit(BpmDisplayEvent::Change(to));
        }
    };
    let beat = animated_value(0.0);
    effect(move || {
        let period = 60.0 * motion::TICK / bpm.get();
        if reduce_motion() {
            beat.set(0.0);
        } else {
            beat.keyframes([Keyframe::new(1.0), Keyframe::at(FADE, 0.0), Keyframe::new(0.0)], KeyframeTiming::new(period).easing(motion::LINEAR).infinite());
        }
    });
    let filled = move || props.variant.get() == BpmDisplayVariant::Filled;
    let shown = move || format!("{:.1}", bpm.get());
    let small = move || props.size.get() == Size::Small;
    let dot = view()
        .size(move || if small() { space::S1_5 } else { space::S2 })
        .rounded(radius::FULL)
        .bg(move || if filled() { tones(true).1 } else { color::input() })
        .child(view().size_full().rounded(radius::FULL).bg(move || tones(filled()).0).bind_opacity(&beat));
    let face = screen(filled)
        .accessible(true)
        .label(move || SharedString::from(format!("{} {} {}", props.label.get(), shown(), word(1)).trim().to_string()))
        .flex_row()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .gap(space::S3)
        .px(space::S4)
        .py(space::S3)
        .child(digits(shown, || PLACES, move || tall(props.size.get()), move || tones(filled()), animated_value(1.0)))
        .child(view().justify_between().flex_shrink(YIELD).min_w(space::S0).child(dot).child(named(move || word(1), move || beside(text(move || word(1)), props.size, filled))));
    let tapper = move || button().label(move || word(0)).variant(ButtonVariant::Outline).size(props.size).disabled(props.connected).on_press(tap);
    let synced = dynamic(move || (props.connected.get() && !word(2).is_empty()).then(|| badge().label(word(2)).variant(BadgeVariant::Live)));
    view().flex_row().flex_wrap().items_center().gap(space::S3).text_color(color::foreground).child(face).child(named(move || word(0), tapper)).child(synced)
}
