//! 0347 LfoShape: two cycles of a slow wave with a dot that rides it at its rate, over knobs for the rate and the depth.

use std::f32::consts::PI;

use nsh_core::{TransformKind, canvas::LineJoin, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        form::frame,
        knob::{KnobElement, knob, paint},
        look::{named, raised},
        segmented_control::segmented_control,
        text::{fill, typeset},
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`LfoShape`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LfoShapeVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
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
    /// The names of the rate knob, the depth knob and the sync button, and the readout with `{value}`.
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

/// The side of the riding dot, its rim included.
const DOT: Points = space::S3;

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

/// A small knob over its name.
pub(crate) fn dial(knob: KnobElement, name: impl Fn() -> SharedString + Copy + 'static) -> View {
    view()
        .items_center()
        .gap(space::S1)
        .child(knob.label(name).size(Size::Small))
        .child(typeset(text(name).number_of_lines(1), text::LABEL).text_color(color::foreground))
}

/// A new shape or depth unfolds from the middle; sync holds the rate to the divisions of the tempo.
#[component]
pub fn LfoShape(props: LfoShapeProps, cx: Scope<LfoShapeEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S16.0,
        Size::Default => space::S16.0 + space::S8.0,
        Size::Large => space::S16.0 * 2.0,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (shape, rate, depth, sync, wide) = (signal(0u32), signal(1.0f32), signal(1.0f32), signal(false), signal(0.0f32));
    effect(move || shape.set(props.value.get()));
    effect(move || {
        let v = props.values.get();
        rate.set(v.first().copied().filter(|v| v.is_finite()).unwrap_or(1.0).clamp(SLOWEST, FASTEST));
        depth.set(v.get(1).copied().filter(|v| v.is_finite()).unwrap_or(1.0).clamp(0.0, 1.0));
    });
    let heard = move || if sync.get() { synced(rate.get()) } else { rate.get() };
    let (swing, drawn) = (animated_value(1.0), signal(0.0f32));
    effect(move || {
        let (_, to) = (shape.get(), depth.get_untracked());
        drawn.set(to);
        swing.set(0.0);
        animate(&swing, 1.0, motion::SLOW, motion::OUT);
    });
    effect(move || {
        let (from, to) = (drawn.get_untracked(), depth.get());
        if from == to {
            return;
        }
        drawn.set(to);
        swing.set(if to > 0.0 { from / to } else { 1.0 });
        animate(&swing, 1.0, motion::BASE, motion::OUT);
    });
    let (ride_x, ride_y) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let (w, h, s, hz) = (wide.get(), tall(), shape.get(), heard());
        let amp = (h / 2.0 - space::S3.0) * depth.get();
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
    let grid = canvas(move || {
        let (w, h) = (wide.get(), tall());
        let p = Painter::new().stroke_color(paint(color::border())).line_width(stroke::BORDER.0).begin_path().move_to(0.0, h / 2.0).line_to(w, h / 2.0);
        (1..4).fold(p, |p, k| p.move_to(w * k as f32 / 4.0, 0.0).line_to(w * k as f32 / 4.0, h)).stroke()
    })
    .absolute()
    .inset(space::S0);
    let curve = canvas(move || {
        let (w, h, s) = (wide.get(), tall(), shape.get());
        let amp = (h / 2.0 - space::S3.0) * depth.get();
        let steps = w.max(2.0) as usize;
        let at = |k: usize| (k as f32 / steps as f32 * w, h / 2.0 - wave(s, (k as f32 * 2.0 / steps as f32).min(2.0 - f32::EPSILON)) * amp);
        let p = Painter::new().stroke_color(paint(color::primary())).line_width(stroke::LINE.0).line_join(LineJoin::Round).begin_path().move_to(0.0, at(0).1);
        (1..=steps).fold(p, |p, k| p.line_to(at(k).0, at(k).1)).stroke()
    })
    .absolute()
    .inset(space::S0);
    let screen = view()
        .role(AccessibilityRole::Image)
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), props.shapes.with(|n| n.get(shape.get() as usize).cloned().unwrap_or_default()))))
        .relative()
        .h(move || px(tall()) + stroke::BORDER * 2.0)
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(raised)
        .on_layout(move |b: &Bounds<Points>| wide.set((b.size.width - stroke::BORDER * 2.0).0))
        .child(grid)
        .child(view().absolute().inset(space::S0).origin_center().bind_transform(TransformKind::ScaleY, &swing).child(curve))
        .child(
            view()
                .absolute()
                .left(-DOT / 2.0)
                .top(-DOT / 2.0)
                .size(DOT)
                .rounded(radius::FULL)
                .border(stroke::LINE)
                .border_color(color::background)
                .bg(color::primary)
                .bind_transform(TransformKind::TranslateX, &ride_x)
                .bind_transform(TransformKind::TranslateY, &ride_y),
        );
    let shapes = move || segmented_control().label(props.label).items(props.shapes).value(move || shape.get()).size(Size::Small).on_change(move |i: &u32| {
        shape.set(*i);
        cx.emit(LfoShapeEvent::Shape(*i));
    });
    let turn = move |value: Signal<f32>, report: fn(f32) -> LfoShapeEvent| {
        knob().value(move || value.get()).on_change(move |v: &f32| {
            value.set(*v);
            cx.emit(report(*v));
        })
    };
    let figure = |words: Text| typeset(words, text::BODY).tabular_nums().text_color(color::muted_foreground);
    let speed = move || dial(turn(rate, LfoShapeEvent::Rate).min(SLOWEST).max(FASTEST).step(0.1), move || word(0)).child(figure(text(move || fill(&word(3), &[("value", &format!("{:.2}", heard()))]))));
    let amount = move || dial(turn(depth, LfoShapeEvent::Depth).step(0.01), move || word(1)).child(figure(text(move || format!("{:.0}%", depth.get() * 100.0))));
    let lock = move || toggle_button().label(move || word(2)).pressed(move || sync.get()).variant(ToggleButtonVariant::Outline).size(Size::Small).on_change(move |on: &bool| {
        sync.set(*on);
        cx.emit(LfoShapeEvent::Sync(*on));
    });
    frame(view(), move || props.variant.get() == LfoShapeVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S4)
        .child(when(move || !props.shapes.with(Vec::is_empty), shapes))
        .child(screen)
        .child(view().flex_row().items_center().justify_between().gap(space::S4).child(view().flex_row().gap(space::S6).child(named(move || word(0), speed)).child(named(move || word(1), amount))).child(named(move || word(2), lock)))
}
