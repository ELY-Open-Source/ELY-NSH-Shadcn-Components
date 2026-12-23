//! 0344 Oscilloscope: two periods of a signal running over a grid.

use nsh_core::{canvas::LineJoin, prelude::*};

use crate::{
    Size,
    styled::{knob::paint, look::card},
    tokens::{color, motion, scope, space, stroke},
};

/// The look of an [`Oscilloscope`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OscilloscopeVariant {
    /// In a card.
    #[default]
    Default,
    /// On a quiet fill, without a border.
    Secondary,
}

/// The props of [`Oscilloscope`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OscilloscopeProps {
    /// One period of the signal, from -1 to 1; the screen shows two.
    pub samples: Prop<Vec<f32>>,
    /// Periods the trace moves by per second; 0 holds it still.
    #[prop(default)]
    pub rate: Prop<f32>,
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<OscilloscopeVariant>,
    /// The grid cell: 16, 24 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The side of a grid cell at `size`.
fn cell(size: Size) -> f32 {
    match size {
        Size::Small => space::S4.0,
        Size::Default => space::S6.0,
        Size::Large => space::S8.0,
    }
}

/// Points of the trace per division, at least.
const FINE: u32 = 5;

/// The trace runs on the render thread, so that a busy app never holds it up.
#[component]
pub fn Oscilloscope(props: OscilloscopeProps) -> impl IntoElement {
    let phase = animated_value(0.0);
    // The card's border is part of its width.
    let width = move || cell(props.size.get()) * scope::COLUMNS as f32 - (stroke::BORDER * 2.0).0;
    let square = move || width() / scope::COLUMNS as f32;
    let height = move || square() * scope::ROWS as f32;
    let period = move || width() / 2.0;
    effect(move || {
        let (rate, period) = (props.rate.get(), period());
        if !(rate > 0.0 && rate.is_finite()) || reduce_motion() {
            phase.set(0.0);
            return;
        }
        let ms = 1000.0 / rate;
        phase.keyframes(
            [Keyframe::new(0.0), Keyframe::new(period)],
            KeyframeTiming::new(ms).easing(motion::LINEAR).infinite(),
        );
    });
    let secondary = move || props.variant.get() == OscilloscopeVariant::Secondary;
    let screen = canvas(move || {
        let (c, w, h) = (square(), width(), height());
        let grid = Painter::new().line_width(stroke::BORDER.0).stroke_color(paint(color::border())).begin_path();
        let grid = (1..scope::COLUMNS).fold(grid, |p, i| p.move_to(i as f32 * c, 0.0).line_to(i as f32 * c, h));
        let grid = (1..scope::ROWS).fold(grid, |p, j| p.move_to(0.0, j as f32 * c).line_to(w, j as f32 * c));
        let p = grid.stroke();
        let samples = props.samples.get();
        if samples.len() < 2 {
            return p;
        }
        let period = period();
        let amplitude = h / 2.0 - c;
        let at = |x: f32| {
            let t = (x.rem_euclid(period) / period) * samples.len() as f32;
            let (i, f) = (t.floor() as usize % samples.len(), t.fract());
            let next = samples[(i + 1) % samples.len()];
            h / 2.0 - (samples[i] * (1.0 - f) + next * f) * amplitude
        };
        let steps = samples.len().max((scope::COLUMNS * FINE) as usize) * 3;
        let dx = (w + period) / steps as f32;
        let trace = p.save().translate(&phase.mul(-1.0), 0.0).stroke_color(paint(color::primary())).line_width(stroke::LINE.0).line_join(LineJoin::Round);
        (1..=steps).fold(trace.begin_path().move_to(0.0, at(0.0)), |p, i| p.line_to(i as f32 * dx, at(i as f32 * dx))).stroke().restore()
    })
    .w(move || px(width()))
    .h(move || px(height()));
    card(view())
        .self_start()
        .overflow_hidden()
        .style_when(secondary, |s| s.border_color(AdaptiveColor::TRANSPARENT).bg(color::muted).shadow_none())
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .child(screen)
}
