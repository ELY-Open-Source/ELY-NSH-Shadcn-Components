//! 0331 StepSequencer: sixteen steps for each track over a row of accents, lighting up as the bar runs through them.

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{spring, state_transition},
    styled::{
        form::frame,
        look::{either, named, says},
        metronome::tempo,
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`StepSequencer`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StepSequencerVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`StepSequencer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepSequencerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The track names, top to bottom.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// One 16-bit mask of steps per track, bit 0 the first step; the one after the tracks is the row of accents.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// What screen readers say for a step, with `{track}` and `{step}`; then the name of the row of accents.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether it plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The tempo in beats per minute; a step is a sixteenth.
    #[prop(default = 120.0)]
    pub tempo: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StepSequencerVariant>,
    /// The height of a step: 24, 32 or 40 pt; an accent is half as tall.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`StepSequencer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepSequencerEvent {
    /// A step turned on or off; the row of accents is the track after the last.
    #[args(track, step, on)]
    Toggle(u32, u32, bool),
}

/// Beats in a bar.
const BEATS: u32 = 4;

/// Steps in a beat.
const PER_BEAT: u32 = 4;

/// Steps in a bar.
const STEPS: u32 = BEATS * PER_BEAT;

/// How small the fill of a step starts as it turns on.
const SHRUNK: f32 = 0.5;

/// The width of the track names.
const NAMES: Points = px(space::S16.0 + space::S2.0);

/// The room inside the scroller for the ring around the step at the cursor.
const RIM: Points = stroke::LINE;

/// A press turns a step on or off; with the focus, the arrow keys move a cursor and Enter or Space turns the step under it.
#[component]
pub fn StepSequencer(props: StepSequencerProps, cx: Scope<StepSequencerEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let rows = move || props.tracks.with(Vec::len) as u32 + 1;
    let name = move |r: u32| if r + 1 == rows() { word(1) } else { props.tracks.with(|t| t.get(r as usize).filter(|w| says(w)).cloned().unwrap_or_default()) };
    let tall = move |r: u32| {
        let step = match props.size.get() {
            Size::Small => space::S6,
            Size::Default => space::S8,
            Size::Large => space::S10,
        };
        touch_height(if r + 1 == rows() { step / 2.0 } else { step })
    };
    let masks = signal(props.values.get_untracked());
    effect(move || masks.set(props.values.get()));
    let on = move |r: u32, s: u32| masks.with(|m| m.get(r as usize).is_some_and(|bits| bits & (1 << s) != 0));
    let cursor = signal((0u32, 0u32));
    // Where the cursor stands: on the rows there are.
    let under = move || (cursor.get().0.min(rows() - 1), cursor.get().1);
    let toggle = move |r: u32, s: u32| {
        let lit = !untracked(move || on(r, s));
        cursor.set((r, s));
        masks.update(|m| {
            m.resize(m.len().max(r as usize + 1), 0);
            m[r as usize] ^= 1 << s;
        });
        cx.emit(StepSequencerEvent::Toggle(r, s, lit));
    };
    let head = animated_value(-1.0);
    effect(move || {
        let step_ms = 15000.0 / tempo(props.tempo.get());
        if props.playing.get() {
            head.keyframes([Keyframe::new(0.0), Keyframe::new(STEPS as f32)], KeyframeTiming::new(step_ms * STEPS as f32).easing(motion::steps(STEPS)).infinite());
        } else {
            head.stop();
            head.set(-1.0);
        }
    });
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let go = move |dr: i32, ds: i32| {
            let (r, s) = untracked(under);
            cursor.set(((r as i32 + dr).rem_euclid(rows() as i32) as u32, (s as i32 + ds).rem_euclid(STEPS as i32) as u32));
        };
        on_key_with("right", keys, move |_| go(0, 1));
        on_key_with("left", keys, move |_| go(0, -1));
        on_key_with("down", keys, move |_| go(1, 0));
        on_key_with("up", keys, move |_| go(-1, 0));
    });
    let cell = move |r: u32, s: u32| {
        let lit = animated_value(if untracked(move || on(r, s)) { 1.0 } else { 0.0 });
        effect(move || spring(&lit, if on(r, s) { 1.0 } else { 0.0 }, motion::SNAP));
        let at = s as f32;
        let pass = head.interpolate(&[at - 0.01, at, at + 0.99, at + 1.0], &[0.0, 1.0, 1.0, 0.0]);
        let layer = || view().absolute().inset(space::S0).rounded(radius::SM);
        let mark = layer()
            .bg(color::primary)
            .bind_opacity(&lit)
            .bind_transform(TransformKind::Scale, &lit.interpolate(&[0.0, 1.0], &[SHRUNK, 1.0]))
            .child(layer().bg(color::chart_1).bind_opacity(&pass));
        state_transition(view())
            .role(AccessibilityRole::Button)
            .accessible(true)
            .label(move || {
                let step = (s + 1).to_string();
                either(fill(&word(0), &[("track", &name(r)), ("step", &step)]), || format!("{} {step}", name(r)).trim().to_string().into())
            })
            .accessibility_state(move || AccessibilityState { selected: on(r, s), ..AccessibilityState::default() })
            .on_press(move || toggle(r, s))
            .relative()
            .flex_1()
            .h(move || tall(r))
            .rounded(radius::SM)
            .bg(color::muted)
            .hover(|s| s.bg(color::input))
            .group_focus_visible(move |style| style.ring(move || if under() == (r, s) { stroke::LINE } else { space::S0 }).ring_color(color::ring))
            .child(layer().bg(|| color::primary().opacity(opacity::TINT)).bind_opacity(&pass))
            .child(mark)
    };
    let beats = view()
        .flex_row()
        .gap(space::S3)
        .children((1..=BEATS).map(|beat| typeset(text(beat.to_string()), text::CAPTION).flex_1().tabular_nums().text_color(color::muted_foreground)));
    let line = move |r: u32| {
        let beat = move |b: u32| view().flex_1().flex_row().gap(space::S1).children((0..PER_BEAT).map(move |k| cell(r, b * PER_BEAT + k)));
        view().flex_row().gap(space::S3).children((0..BEATS).map(beat))
    };
    let title = move |r: u32| {
        let words = move || typeset(text(move || name(r)).number_of_lines(1), text::BODY).text_color(move || if r + 1 == rows() { color::muted_foreground() } else { color::foreground() });
        view().h(move || tall(r)).justify_center().child(named(move || name(r), words))
    };
    // On touch screens each step is as wide as a finger, and the bar scrolls.
    let least = touch_min() * STEPS as f32 + space::S1 * (STEPS - BEATS) as f32 + space::S3 * (BEATS - 1) as f32 + RIM * 2.0;
    let column = || view().py(RIM).gap(space::S1);
    let names = column().w(NAMES).child(view().h(text::CAPTION.line_height)).child(dynamic(move || view().gap(space::S1).children((0..rows()).map(title))));
    let steps = column().w_full().min_w(least).px(RIM).child(beats).child(dynamic(move || view().gap(space::S1).children((0..rows()).map(line))));
    frame(view(), move || props.variant.get() == StepSequencerVariant::Plain)
        .group()
        .role(AccessibilityRole::Group)
        .focusable(true)
        .label(props.label)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move |e: &PressEvent| {
            if e.clicks == 0 {
                let (r, s) = untracked(under);
                toggle(r, s);
            }
        })
        .child(view().flex_row().gap(space::S2).child(names).child(scroll().horizontal().scrollbar(false).flex_1().child(steps)))
}
