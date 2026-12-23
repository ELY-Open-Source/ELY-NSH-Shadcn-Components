//! 0344 Oscilloscope: a running trace over a graticule in the look of reference image 5, scrolled on the UI thread.

use nsh_core::{canvas::LineJoin, prelude::*};

use crate::{
    Size,
    tokens::{color, radius, scope, space, stroke},
};

/// The look of an [`Oscilloscope`]; `inverse` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OscilloscopeVariant {
    /// Ink screen, accent trace (image 5 0344 OSCILLOSCOPE).
    #[default]
    Inverse,
    /// Bone screen, accent trace (image 5 0346 ENVELOPE grid).
    Outline,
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

fn cell(size: Size) -> f32 {
    match size {
        Size::Small => space::S4.0,
        Size::Default => space::S5.0,
        Size::Large => space::S6.0,
    }
}

/// Minor ticks per division on the center axes (image 5).
const MINOR: u32 = 5;

/// A graticule of 10 by 8 divisions with dashed trigger and cursor lines and a trace of `samples` moving at `rate`.
#[component]
pub fn Oscilloscope(props: OscilloscopeProps) -> impl IntoElement {
    let phase = animated_value(0.0);
    let width = move || cell(props.size.get()) * scope::COLUMNS as f32;
    let height = move || cell(props.size.get()) * scope::ROWS as f32;
    let period = move || width() / 2.0;
    effect(move || {
        let (rate, period) = (props.rate.get(), period());
        if rate <= 0.0 || reduce_motion() {
            phase.set(0.0);
            return;
        }
        let ms = 1000.0 / rate;
        phase.keyframes(
            [Keyframe::new(0.0), Keyframe::new(period)],
            KeyframeTiming::new(ms).easing(Easing::Linear).infinite(),
        );
    });
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let screen = canvas(move || {
        let (c, w, h) = (cell(props.size.get()), width(), height());
        let inverse = props.variant.get() == OscilloscopeVariant::Inverse;
        let (grid, axis) = if inverse {
            (color::inverse_line(), color::inverse_foreground())
        } else {
            (color::border(), color::foreground())
        };
        let trace = if inverse {
            color::inverse_accent()
        } else {
            color::accent()
        };
        let mut p = Painter::new()
            .line_width(stroke::HAIRLINE.0)
            .stroke_color(paint(grid))
            .begin_path();
        for i in 0..=scope::COLUMNS {
            p = p.move_to(i as f32 * c, 0.0).line_to(i as f32 * c, h);
        }
        for j in 0..=scope::ROWS {
            p = p.move_to(0.0, j as f32 * c).line_to(w, j as f32 * c);
        }
        p = p.stroke().stroke_color(paint(axis)).begin_path();
        let tick = space::S1.0 / 2.0;
        for i in 0..=scope::COLUMNS * MINOR {
            let x = i as f32 * c / MINOR as f32;
            p = p.move_to(x, h / 2.0 - tick).line_to(x, h / 2.0 + tick);
        }
        for j in 0..=scope::ROWS * MINOR {
            let y = j as f32 * c / MINOR as f32;
            p = p.move_to(w / 2.0 - tick, y).line_to(w / 2.0 + tick, y);
        }
        p = p
            .stroke()
            .line_dash(&[space::S1, space::S1])
            .begin_path()
            .move_to(0.0, h / 2.0)
            .line_to(w, h / 2.0)
            .move_to(w * 0.6, 0.0)
            .line_to(w * 0.6, h)
            .stroke()
            .line_dash(&[])
            .fill_color(paint(if inverse {
                color::inverse()
            } else {
                color::card()
            }))
            .fill_rect(
                w * 0.6 - space::S1.0,
                h / 2.0 - space::S1.0,
                space::S2.0,
                space::S2.0,
            )
            .stroke_rect(bounds(
                point(px(w * 0.6 - space::S1.0), px(h / 2.0 - space::S1.0)),
                size(px(space::S2.0), px(space::S2.0)),
            ));
        let samples = props.samples.get();
        if samples.len() < 2 {
            return p;
        }
        let period = period();
        let amplitude = h / 2.0 - c / 2.0;
        let at = |x: f32| {
            let t = (x.rem_euclid(period) / period) * samples.len() as f32;
            let (i, f) = (t.floor() as usize % samples.len(), t.fract());
            let next = samples[(i + 1) % samples.len()];
            h / 2.0 - (samples[i] * (1.0 - f) + next * f) * amplitude
        };
        let steps = samples.len().max(scope::COLUMNS as usize * MINOR as usize) * 3;
        let dx = (w + period) / steps as f32;
        p = p
            .save()
            .begin_path()
            .rect(bounds(point(px(0.0), px(0.0)), size(px(w), px(h))))
            .clip()
            .translate(&phase.mul(-1.0), 0.0);
        p = p
            .stroke_color(paint(trace))
            .line_width(stroke::BORDER.0)
            .line_join(LineJoin::Round)
            .begin_path()
            .move_to(0.0, at(0.0));
        for i in 1..=steps {
            let x = i as f32 * dx;
            p = p.line_to(x, at(x));
        }
        p.stroke().restore()
    })
    .w(move || px(width()))
    .h(move || px(height()));
    view()
        .self_start()
        .p(space::S3)
        .rounded(radius::MICRO)
        .bg(move || {
            if props.variant.get() == OscilloscopeVariant::Inverse {
                color::inverse()
            } else {
                color::card()
            }
        })
        .border(stroke::BORDER)
        .border_color(color::border)
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .child(screen)
}
