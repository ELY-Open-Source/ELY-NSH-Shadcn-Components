//! 0337 Metronome: a pendulum beside its tempo, a row of dots for the beats of the bar, a button for the time and one to start.

use std::f32::consts::PI;

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    behavior::dial::steps,
    motion::{animate, state_transition},
    styled::{
        button::{ButtonVariant, button},
        icon::IconGlyph,
        knob::{paint, radians},
        look::{card, either, named, ringed, says, told},
        text::{fill, typeset},
    },
    tokens::{color, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`Metronome`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MetronomeVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`Metronome`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MetronomeProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The tempo in beats per minute, 20 to 300.
    #[prop(default = 120.0)]
    pub value: Prop<f32>,
    /// The time signatures, as `beats/unit`.
    #[prop(default)]
    pub meters: Prop<Vec<SharedString>>,
    /// The time signature in use: its index.
    #[prop(default)]
    pub meter: Prop<u32>,
    /// The start and stop buttons' names, the readout with `{value}`, and what screen readers say for a beat, with `{beat}` and `{total}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether it ticks.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MetronomeVariant>,
    /// The height of the pendulum's window: 128, 176 or 240 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Metronome`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MetronomeEvent {
    /// It started or stopped.
    #[args(on)]
    Play(bool),
    /// A press on the time signature chose the next one.
    #[args(index)]
    Meter(u32),
    /// The arrow keys moved the tempo by one.
    #[args(bpm)]
    Change(f32),
}

/// The pendulum's swing in degrees each side.
const SWING: f32 = 28.0;

/// Samples of the sine per swing cycle.
const SAMPLES: usize = 16;

/// The slowest and the fastest tempo.
const TEMPOS: (f32, f32) = (20.0, 300.0);

/// `bpm` held to the tempos there are; one that is not a number is the slowest.
pub(crate) fn tempo(bpm: f32) -> f32 {
    if bpm.is_nan() { TEMPOS.0 } else { bpm.clamp(TEMPOS.0, TEMPOS.1) }
}

/// The width of the window, the depth of the pivot, the length of the rod and of the marks' far end, as shares of the window's height.
const WIDTH: f32 = 0.85;
const PIVOT: f32 = 0.88;
const ROD: f32 = 0.7;
const FAR: f32 = 0.82;

/// How long a mark is as a share of the window's height, a long one and a short one.
const MARKS: (f32, f32) = (0.06, 0.03);

/// Marks on each side of the middle one.
const EACH: i32 = 4;

/// How far down the rod the weight stands at the fastest tempo.
const LOWEST: f32 = 0.7;

/// The weight moves down the rod as the tempo rises; with the focus on the window, Up and Down change the tempo.
#[component]
pub fn Metronome(props: MetronomeProps, cx: Scope<MetronomeEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S16.0 * 2.0,
        Size::Default => space::S16.0 * 2.75,
        Size::Large => space::S16.0 * 3.75,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let (bpm, meter, running) = (signal(120.0f32), signal(0u32), signal(false));
    effect(move || bpm.set(tempo(props.value.get())));
    effect(move || meter.set(props.meter.get()));
    effect(move || running.set(props.playing.get()));
    let offered = told(props.meters);
    // The meter in use: the chosen one while it has a name, else the first that has.
    let current = move || offered.with(|o| Some(meter.get() as usize).filter(|at| o.contains(at)).or(o.first().copied()));
    let signature = move || current().map(|at| props.meters.with(|m| m[at].clone())).unwrap_or_default();
    let beats = move || signature().split('/').next().and_then(|n| n.trim().parse::<u32>().ok()).unwrap_or(4).clamp(1, 12);
    let beat_ms = move || 60000.0 / bpm.get();
    let readout = move || fill(&word(2), &[("value", &format!("{:.0}", bpm.get()))]);
    let (rod, beat, weight) = (animated_value(0.0), animated_value(-1.0), animated_value(0.5));
    effect(move || animate(&weight, (bpm.get() - TEMPOS.0) / (TEMPOS.1 - TEMPOS.0), motion::SLOW, motion::OUT));
    effect(move || {
        let (period, count) = (beat_ms(), beats());
        if !running.get() || reduce_motion() {
            rod.stop();
            beat.stop();
            animate(&rod, 0.0, motion::SLOW, motion::OUT);
            beat.set(if running.get() { 0.0 } else { -1.0 });
            return;
        }
        rod.keyframes((0..=SAMPLES).map(|k| Keyframe::at(k as f32 / SAMPLES as f32, SWING * (2.0 * PI * k as f32 / SAMPLES as f32).sin())), KeyframeTiming::new(period * 2.0).easing(motion::LINEAR).infinite());
        beat.keyframes([Keyframe::new(0.0), Keyframe::new(count as f32)], KeyframeTiming::new(period * count as f32).easing(motion::LINEAR).infinite());
    });
    let play = move || {
        let on = !running.get_untracked();
        running.set(on);
        cx.emit(MetronomeEvent::Play(on));
    };
    let turn = move || {
        let Some(at) = untracked(current) else { return };
        let to = offered.with_untracked(|o| o.iter().copied().find(|&i| i > at).unwrap_or(o[0])) as u32;
        meter.set(to);
        cx.emit(MetronomeEvent::Meter(to));
    };
    let nudge = move |by: f32| {
        let to = tempo(bpm.get_untracked() + by);
        bpm.set(to);
        cx.emit(MetronomeEvent::Change(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("up", keys, move |_| nudge(1.0));
        on_key_with("down", keys, move |_| nudge(-1.0));
    });
    let marks = canvas(move || {
        let (h, middle) = (tall(), tall() * WIDTH / 2.0);
        (-EACH..=EACH).fold(Painter::new().line_width(stroke::BORDER.0).stroke_color(paint(color::muted_foreground())), |p, k| {
            let (y, x) = radians(k as f32 * SWING / EACH as f32).sin_cos();
            let near = FAR - if k % 2 == 0 { MARKS.0 } else { MARKS.1 };
            p.begin_path().move_to(middle + h * near * x, h * (PIVOT + near * y)).line_to(middle + h * FAR * x, h * (PIVOT + FAR * y)).stroke()
        })
    })
    .absolute()
    .inset(space::S0);
    let pendulum = move || {
        let (h, long) = (tall(), tall() * ROD);
        let bob = view()
            .absolute()
            .top(space::S0)
            .left((stroke::LINE - space::S5) / 2.0)
            .w(space::S5)
            .h(space::S4)
            .rounded(radius::CHECK)
            .bg(color::primary)
            .shadow(shadow::SM)
            .bind_transform(TransformKind::TranslateY, &weight.interpolate(&[0.0, 1.0], &[space::S2.0, long * LOWEST]));
        let arm = view().h(px(long)).rounded(radius::FULL).bg(color::primary).child(bob);
        let pivot = view().absolute().left(px(h * WIDTH / 2.0) - space::S1).top(px(h * PIVOT) - space::S1).size(space::S2).rounded(radius::FULL).bg(color::primary);
        let swinging = view().absolute().left(px(h * WIDTH / 2.0) - stroke::LINE / 2.0).top(px(h * PIVOT - long)).w(stroke::LINE).h(px(long * 2.0)).bind_transform(TransformKind::Rotate, &rod).child(arm);
        view().absolute().inset(space::S0).child(swinging).child(pivot).into_element()
    };
    let window = steps(state_transition(view()), nudge)
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(TEMPOS.0), max: Some(TEMPOS.1), now: Some(bpm.get()), text: Some(readout()).filter(|w| says(w)).map(|w| format!("{w} {}", signature()).trim_end().to_string().into()), ..Default::default() }))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .relative()
        .flex_shrink_0()
        .w(move || px(tall() * WIDTH))
        .h(move || px(tall()))
        .overflow_hidden()
        .rounded(radius::LG)
        .bg(color::muted)
        .focus_visible(ringed)
        .child(marks)
        .child(dynamic(pendulum));
    let dots = move || {
        let count = beats();
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(space::S2)
            .children((0..count).map(move |i| {
                let at = i as f32;
                let lit = beat.interpolate(&[at - 0.001, at, at + 0.4, at + 1.0], &[0.0, 1.0, 0.0, 0.0]);
                view()
                    .accessible(move || !word(3).is_empty())
                    .label(move || fill(&word(3), &[("beat", &(i + 1).to_string()), ("total", &count.to_string())]))
                    .relative()
                    .w(if i == 0 { space::S6 } else { space::S2 })
                    .h(space::S2)
                    .rounded(radius::FULL)
                    .bg(color::input)
                    .child(view().absolute().inset(space::S0).rounded(radius::FULL).bg(color::primary).bind_opacity(&lit))
            }))
            .into_element()
    };
    // One word serves both, so that what was started can be stopped.
    let doing = move || either(word(usize::from(running.get())), || word(usize::from(!running.get())));
    let starter = move || button()
        .label(doing)
        .icon(move || Some(if running.get() { IconGlyph::Stop } else { IconGlyph::Play }))
        .variant(move || if running.get() { ButtonVariant::Secondary } else { ButtonVariant::Default })
        .on_press(play);
    let controls = view()
        .flex_shrink(1.0)
        .max_w(relative(1.0))
        .justify_between()
        .gap(space::S4)
        .child(view().gap(space::S3).child(named(readout, move || typeset(text(readout).number_of_lines(1), text::STAT).tabular_nums().text_color(color::foreground))).child(dynamic(dots)))
        .child(view().flex_row().flex_wrap().gap(space::S2).child(named(doing, starter)).child(named(signature, move || button().label(signature).variant(ButtonVariant::Outline).on_press(turn))));
    let row = move |frame: View| frame.flex_row().flex_wrap().self_start().max_w(relative(1.0)).gap(space::S4);
    let plain = move || props.variant.get() == MetronomeVariant::Plain;
    row(card(view())).p(space::S4).style_when(plain, |s| s.p(space::S0).rounded(radius::NONE).border(space::S0).bg(AdaptiveColor::TRANSPARENT).shadow_none()).child(window).child(controls)
}

#[cfg(test)]
mod tests {
    use super::{TEMPOS, tempo};

    #[test]
    fn every_number_becomes_a_tempo_there_is() {
        for bits in (0..=u32::MAX).step_by(65_537) {
            let held = tempo(f32::from_bits(bits));
            assert!((TEMPOS.0..=TEMPOS.1).contains(&held), "{} became {held}", f32::from_bits(bits));
        }
        assert_eq!(tempo(120.0), 120.0);
    }
}
