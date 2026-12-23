//! 0347 LfoShape: two cycles of the chosen wave with a dot that rides it at the set rate on the render thread; depth scales the trace natively, a new shape unfolds from the center line, and sync snaps the rate to tempo divisions (reference image 5 graticule, image 4 knob row).

use std::f32::consts::PI;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        knob::{KnobVariant, knob},
        segmented_control::{SegmentedControlVariant, segmented_control},
        text::typeset,
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`LfoShape`]; `inverse` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LfoShapeVariant {
    /// Ink screen, accent trace.
    #[default]
    Inverse,
    /// Bone screen, ink trace.
    Outline,
}

/// The props of [`LfoShape`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LfoShapeProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The shape names: sine, triangle, saw, square, sample and hold.
    #[prop(default)]
    pub shapes: Prop<Vec<SharedString>>,
    /// The shape in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The rate in hertz, 0.1 to 20, and the depth, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The rate, depth and sync legends, and the readout with `{value}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LfoShapeVariant>,
    /// The screen height: 64, 96 or 128 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`LfoShape`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LfoShapeEvent {
    /// Another shape was chosen.
    #[args(index)]
    Shape(u32),
    /// The rate changed, in hertz.
    #[args(hertz)]
    Rate(f32),
    /// The depth changed.
    #[args(depth)]
    Depth(f32),
    /// Sync turned on or off.
    #[args(on)]
    Sync(bool),
}

/// Samples per cycle of the riding dot.
const SAMPLES: usize = 32;
/// Held values per cycle of sample and hold.
const HOLDS: usize = 8;
/// The slowest and fastest rate in hertz.
const SLOWEST: f32 = 0.1;
const FASTEST: f32 = 20.0;

/// Shape `shape` at phase `t` (0..1 over a cycle), from -1 to 1.
fn wave(shape: u32, t: f32) -> f32 {
    let t = t.rem_euclid(1.0);
    match shape {
        0 => (2.0 * PI * t).sin(),
        1 => 4.0 * ((t + 0.75).rem_euclid(1.0) - 0.5).abs() - 1.0,
        2 => 1.0 - 2.0 * t,
        3 => if t < 0.5 { 1.0 } else { -1.0 },
        _ => {
            let k = (t * HOLDS as f32).floor() as u32;
            let n = k.wrapping_mul(2654435761) >> 20 & 0xff;
            n as f32 / 127.5 - 1.0
        }
    }
}

/// The rate nearest `hertz` that is a power of two, the tempo divisions at 120 BPM.
fn synced(hertz: f32) -> f32 {
    2f32.powf(hertz.max(SLOWEST).log2().round()).clamp(0.125, 16.0)
}

/// An LFO: pick a shape, turn the rate and depth knobs; sync locks the rate to divisions.
#[component]
pub fn LfoShape(props: LfoShapeProps, cx: Scope<LfoShapeEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0,
        Size::Default => space::S9.0 + space::S6.0,
        Size::Large => space::S9.0 * 2.0,
    };
    let inverse = move || props.variant.get() == LfoShapeVariant::Inverse;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (shape, rate, depth, sync, wide) = (signal(0u32), signal(1.0f32), signal(1.0f32), signal(false), signal(0.0f32));
    effect(move || shape.set(props.value.get()));
    effect(move || {
        let v = props.values.get();
        rate.set(v.first().copied().unwrap_or(1.0).clamp(SLOWEST, FASTEST));
        depth.set(v.get(1).copied().unwrap_or(1.0).clamp(0.0, 1.0));
    });
    let heard = move || if sync.get() { synced(rate.get()) } else { rate.get() };
    let swing = animated_value(1.0);
    effect(move || {
        let _ = shape.get();
        swing.set(0.0);
        animate(&swing, depth.get_untracked(), motion::SLOW, motion::OUT);
    });
    effect(move || animate(&swing, depth.get(), motion::BASE, motion::OUT));
    let (ride_x, ride_y) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let (w, h, s, hz) = (wide.get(), tall(), shape.get(), heard());
        let amp = h / 2.0 - space::S2.0;
        if reduce_motion() || w <= 0.0 {
            ride_x.set(0.0);
            ride_y.set(h / 2.0 - wave(s, 0.0) * amp);
            return;
        }
        let period = 2000.0 / hz;
        let timing = KeyframeTiming::new(period).easing(motion::LINEAR).infinite();
        ride_x.keyframes([Keyframe::new(0.0), Keyframe::new(w)], timing.clone());
        let points = SAMPLES * 2;
        ride_y.keyframes((0..=points).map(|k| Keyframe::at(k as f32 / points as f32, h / 2.0 - wave(s, k as f32 * 2.0 / points as f32) * amp)), timing);
    });
    let trace = move || if inverse() { color::inverse_accent() } else { color::foreground() };
    let grid = canvas(move || {
        let (w, h) = (wide.get(), tall());
        let line = if inverse() { color::inverse_line() } else { color::border() };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(line)).line_width(stroke::HAIRLINE.0).begin_path().move_to(0.0, h / 2.0).line_to(w, h / 2.0).move_to(w / 2.0, 0.0).line_to(w / 2.0, h).stroke().line_dash(&[space::S1, space::S1]).begin_path();
        for k in [1.0, 3.0] {
            p = p.move_to(w * k / 4.0, 0.0).line_to(w * k / 4.0, h);
        }
        p.stroke().line_dash(&[])
    })
    .absolute()
    .inset(space::S0);
    let curve = canvas(move || {
        let (w, h, s) = (wide.get(), tall(), shape.get());
        let amp = h / 2.0 - space::S2.0;
        let steps = (w / stroke::BORDER.0).max(2.0) as usize;
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(trace())).line_width(stroke::BORDER.0).begin_path().move_to(0.0, h / 2.0 - wave(s, 0.0) * amp);
        for k in 1..=steps {
            let t = k as f32 / steps as f32;
            p = p.line_to(t * w, h / 2.0 - wave(s, t * 2.0) * amp);
        }
        p.stroke()
    })
    .absolute()
    .inset(space::S0);
    let lit = move || if inverse() { color::signal() } else { color::accent() };
    let screen = view()
        .role(AccessibilityRole::Image)
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), props.shapes.with(|n| n.get(shape.get() as usize).cloned().unwrap_or_default()))))
        .relative()
        .w_full()
        .h(move || px(tall()))
        .overflow_hidden()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if inverse() { color::inverse() } else { color::card() })
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(grid)
        .child(
            view()
                .absolute()
                .inset(space::S0)
                .origin_center()
                .bind_transform(TransformKind::ScaleY, &swing)
                .child(curve)
                .child(view().absolute().left(px(-space::S1.0)).top(px(-space::S1.0)).size(space::S2).rounded(radius::PILL).bg(lit).bind_transform(TransformKind::TranslateX, &ride_x).bind_transform(TransformKind::TranslateY, &ride_y)),
        );
    let dial = move |legend: usize, value: Signal<f32>, low: f32, high: f32, step: f32, report: fn(f32) -> LfoShapeEvent| {
        knob()
            .label(Prop::bind(move || word(legend)))
            .value(Prop::bind(move || value.get()))
            .min(low)
            .max(high)
            .step(step)
            .variant(Prop::bind(move || if inverse() { KnobVariant::Inverse } else { KnobVariant::Outline }))
            .size(Size::Small)
            .on_change(move |v: &f32| {
                value.set(*v);
                cx.emit(report(*v));
            })
    };
    let readout = move || SharedString::from(word(3).replace("{value}", &format!("{:.2}", heard())));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S3)
        .child(
            segmented_control()
                .label(props.label)
                .items(props.shapes)
                .value(Prop::bind(move || shape.get()))
                .variant(SegmentedControlVariant::Solid)
                .size(Size::Small)
                .on_change(move |i: &u32| {
                    shape.set(*i);
                    cx.emit(LfoShapeEvent::Shape(*i));
                }),
        )
        .child(screen)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S4)
                .child(dial(0, rate, SLOWEST, FASTEST, 0.1, LfoShapeEvent::Rate))
                .child(dial(1, depth, 0.0, 1.0, 0.01, LfoShapeEvent::Depth))
                .child(
                    view()
                        .flex_1()
                        .items_end()
                        .gap(space::S2)
                        .child(typeset(text(readout), text::READOUT).text_color(color::foreground))
                        .child(
                            toggle_button()
                                .label(Prop::bind(move || word(2)))
                                .pressed(Prop::bind(move || sync.get()))
                                .variant(ToggleButtonVariant::Accent)
                                .size(Size::Small)
                                .on_change(move |on: &bool| {
                                    sync.set(*on);
                                    cx.emit(LfoShapeEvent::Sync(*on));
                                }),
                        ),
                ),
        )
}
