//! 0337 Metronome: a pendulum swings on the render thread in a sampled sine, its weight rides lower as the tempo rises, and a row of lamps flashes each beat with the downbeat in accent (reference image 5 graticule, image 2 lamps).

use std::f32::consts::PI;

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Metronome`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MetronomeVariant {
    /// A bone face with an ink rod.
    #[default]
    Panel,
    /// An ink face with an accent rod.
    Ink,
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
    /// The time signature in use.
    #[prop(default)]
    pub meter: Prop<u32>,
    /// The start and stop legends, the readout with `{value}`, and the spoken beat with `{beat}` and `{total}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether it ticks.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MetronomeVariant>,
    /// The face height: 128, 176 or 240 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Metronome`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MetronomeEvent {
    /// It started or stopped.
    #[args(on)]
    Play(bool),
    /// A press on the signature chose the next one.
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

/// A metronome: the start key runs it, a press on the signature cycles it, and with the face focused the arrow keys move the tempo.
#[component]
pub fn Metronome(props: MetronomeProps, cx: Scope<MetronomeEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0 * 2.0,
        Size::Default => space::S9.0 * 2.75,
        Size::Large => space::S9.0 * 3.75,
    };
    let ink = move || props.variant.get() == MetronomeVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (bpm, meter, running) = (signal(120.0f32), signal(0u32), signal(false));
    effect(move || bpm.set(props.value.get().clamp(20.0, 300.0)));
    effect(move || meter.set(props.meter.get()));
    effect(move || running.set(props.playing.get()));
    let signature = move || props.meters.with(|m| m.get(meter.get() as usize).cloned().unwrap_or_default());
    let beats = move || signature().split('/').next().and_then(|n| n.trim().parse::<u32>().ok()).unwrap_or(4).clamp(1, 12);
    let beat_ms = move || 60000.0 / bpm.get();
    let (rod, beat, weight) = (animated_value(0.0), animated_value(-1.0), animated_value(0.5));
    effect(move || animate(&weight, (bpm.get() - 20.0) / 280.0, motion::SLOW, motion::OUT));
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
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let nudge = move |by: f32| {
            let to = (bpm.get_untracked() + by).clamp(20.0, 300.0);
            bpm.set(to);
            cx.emit(MetronomeEvent::Change(to));
        };
        on_key_with("up", keys.clone(), move |_| nudge(1.0));
        on_key_with("down", keys.clone(), move |_| nudge(-1.0));
    });
    let line = move || if ink() { color::inverse_foreground() } else { color::foreground() };
    let body = canvas(move || {
        let h = tall();
        let w = h * 0.7;
        let mut p = Painter::new()
            .stroke_color(nsh_core::prelude::color(line()))
            .line_width(stroke::BORDER.0)
            .begin_path()
            .move_to(w * 0.3, 0.0)
            .line_to(w * 0.7, 0.0)
            .line_to(w, h)
            .line_to(0.0, h)
            .close_path()
            .stroke()
            .line_width(stroke::HAIRLINE.0);
        let (cx0, cy0) = (w / 2.0, h * 0.85);
        for k in -4..=4 {
            let a = (k as f32 * SWING / 4.0 - 90.0) * PI / 180.0;
            let (r0, r1) = (h * 0.58, h * if k % 2 == 0 { 0.66 } else { 0.62 });
            p = p.begin_path().move_to(cx0 + r0 * a.cos(), cy0 + r0 * a.sin()).line_to(cx0 + r1 * a.cos(), cy0 + r1 * a.sin()).stroke();
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let arm = move || tall() * 0.72;
    let face = state_transition(view())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(move || SharedString::from(format!("{} {} {}", props.label.get(), word(2).replace("{value}", &format!("{:.0}", bpm.get())), signature())))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .relative()
        .w(move || px(tall() * 0.7))
        .h(move || px(tall()))
        .rounded(radius::MICRO)
        .border(stroke::HAIRLINE)
        .border_color(AdaptiveColor::TRANSPARENT)
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(body)
        .child(
            view()
                .absolute()
                .left(move || px(tall() * 0.35 - stroke::BORDER.0 / 2.0))
                .top(move || px(tall() * 0.85 - arm()))
                .w(stroke::BORDER)
                .h(move || px(arm() * 2.0))
                .bind_transform(TransformKind::Rotate, &rod)
                .child(
                    view()
                        .relative()
                        .w_full()
                        .h(move || px(arm()))
                        .bg(move || if ink() { color::inverse_accent() } else { color::foreground() })
                        .child(view().absolute().left(px(-space::S2.0)).top(space::S0).w(space::S4).h(space::S3).rounded(radius::KEY).bg(color::accent).bind_transform(TransformKind::TranslateY, &weight.interpolate(&[0.0, 1.0], &[space::S2.0, arm() * 0.7]))),
                ),
        );
    let lamps = move || {
        let count = beats();
        view()
            .flex_row()
            .gap(space::S1)
            .children((0..count).map(move |i| {
                let at = i as f32;
                view()
                    .accessible(true)
                    .label(move || SharedString::from(word(3).replace("{beat}", &(i + 1).to_string()).replace("{total}", &count.to_string())))
                    .relative()
                    .size(space::S3)
                    .rounded(radius::PILL)
                    .bg(color::led_off)
                    .child(view().absolute().inset(space::S0).rounded(radius::PILL).bg(move || if i == 0 { color::accent() } else { color::signal() }).bind_opacity(&beat.interpolate(&[at - 0.001, at, at + 0.4, at + 1.0], &[0.0, 1.0, 0.0, 0.0])))
            }))
            .into_element()
    };
    view()
        .flex_row()
        .self_start()
        .gap(space::S4)
        .p(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if ink() { color::inverse() } else { color::foreground() })
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .child(face)
        .child(
            view()
                .justify_between()
                .gap(space::S3)
                .child(typeset(text(move || word(2).replace("{value}", &format!("{:.0}", bpm.get()))), text::READOUT).text_color(line))
                .child(dynamic(lamps))
                .child(
                    state_transition(nsh_base::button())
                        .accessibility_label(move || Some(signature()))
                        .on_press(move || {
                            let n = props.meters.with(Vec::len).max(1) as u32;
                            let to = (meter.get_untracked() + 1) % n;
                            meter.set(to);
                            cx.emit(MetronomeEvent::Meter(to));
                        })
                        .self_start()
                        .px(space::S2)
                        .h(touch_height(size::CONTROL_SMALL))
                        .justify_center()
                        .rounded(radius::KEY)
                        .border(stroke::HAIRLINE)
                        .border_color(line)
                        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                        .child(typeset(text(signature), text::LABEL).text_color(line)),
                )
                .child(
                    state_transition(nsh_base::button())
                        .accessibility_label(move || Some(if running.get() { word(1) } else { word(0) }))
                        .selected(running)
                        .on_press(play)
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .px(space::S3)
                        .h(touch_height(size::CONTROL))
                        .rounded(radius::KEY)
                        .border(stroke::BORDER)
                        .border_color(line)
                        .bg(move || if running.get() { color::accent() } else { AdaptiveColor::TRANSPARENT })
                        .focus_visible(|s| s.border_color(color::ring))
                        .child(view().size(space::S2).rounded(radius::PILL).bg(move || if running.get() { color::signal() } else { color::led_off() }))
                        .child(typeset(text(move || if running.get() { word(1) } else { word(0) }), text::LABEL).text_color(move || if running.get() { color::accent_foreground() } else { line() })),
                ),
        )
}
