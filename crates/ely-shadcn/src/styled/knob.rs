//! 0301 Knob: a rotary value in the look of reference image 4, turned by a vertical drag on the UI thread.

use std::f32::consts::PI;

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    behavior::dial::Dial,
    tokens::{color, dial, radius, space, stroke},
};

/// The look of a [`Knob`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KnobVariant {
    /// Bone face, accent pointer (image 4 01 / GAIN).
    #[default]
    Outline,
    /// Ink face, accent pointer (image 4 03 / RESO).
    Inverse,
}

/// The props of [`Knob`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KnobProps {
    /// The value, in `min..=max`.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The value at the left stop.
    #[prop(default)]
    pub min: Prop<f32>,
    /// The value at the right stop.
    #[prop(default = 1.0)]
    pub max: Prop<f32>,
    /// The step the value snaps to; 0 turns freely.
    #[prop(default)]
    pub step: Prop<f32>,
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KnobVariant>,
    /// The face: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No turning; drawn in the disabled color.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Knob`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KnobEvent {
    /// A drag ended or a key moved it to this value.
    Change(f32),
}

fn face(size: Size) -> f32 {
    match size {
        Size::Small => space::S12.0,
        Size::Default => space::S16.0,
        Size::Large => space::S16.0 + space::S8.0,
    }
}

/// The angle in radians of the left stop; the sweep runs clockwise from it.
fn start() -> f32 {
    PI / 2.0 + (360.0 - dial::SWEEP_DEGREES).to_radians() / 2.0
}

/// A rotary value: ticks around a flat face, a pointer and an arc in the accent color up to the value.
#[component]
pub fn Knob(props: KnobProps, cx: Scope<KnobEvent>) -> impl IntoElement {
    let dial = Dial::new(
        props.value,
        props.min,
        props.max,
        props.step,
        dial::TRAVEL.0,
        true,
    );
    let sweep = dial::SWEEP_DEGREES.to_radians();
    let angle = dial.travel.interpolate(
        &[0.0, dial.span.get_untracked()],
        &[start() + sweep, start()],
    );
    let total = move || face(props.size.get()) + 2.0 * (space::S1.0 + space::S2.0);
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let knob = canvas(move || {
        let (r, mid) = (face(props.size.get()) / 2.0, total() / 2.0);
        let off = props.disabled.get();
        let inverse = props.variant.get() == KnobVariant::Inverse;
        let (fill, line) = if inverse {
            (color::card(), color::border())
        } else {
            (color::card(), color::border())
        };
        let ink = if off {
            color::muted_foreground()
        } else {
            color::foreground()
        };
        let accent = if off {
            color::muted_foreground()
        } else {
            color::primary()
        };
        let ticks = (dial::SWEEP_DEGREES / dial::TICK_DEGREES) as u32;
        let mut p = Painter::new().line_width(stroke::BORDER.0);
        for i in 0..=ticks {
            let a = start() + (i as f32 * dial::TICK_DEGREES).to_radians();
            let major = i % 3 == 0;
            let (inner, outer) = (
                r + space::S1.0,
                r + space::S1.0 + if major { space::S2.0 } else { space::S1.0 },
            );
            p = p
                .stroke_color(paint(if major {
                    ink
                } else {
                    color::muted_foreground()
                }))
                .begin_path()
                .move_to(mid + inner * a.cos(), mid + inner * a.sin())
                .line_to(mid + outer * a.cos(), mid + outer * a.sin())
                .stroke();
        }
        let band = r - stroke::BORDER.0 - space::S1.0 / 2.0;
        let bar = space::S1.0 + stroke::BORDER.0;
        p.fill_color(paint(fill))
            .begin_path()
            .arc(mid, mid, r, 0.0, 2.0 * PI)
            .fill()
            .stroke_color(paint(if off { color::muted_foreground() } else { line }))
            .line_width(stroke::LINE.0)
            .stroke()
            .stroke_color(paint(color::muted()))
            .line_width(space::S1.0)
            .begin_path()
            .arc(mid, mid, band, start(), start() + sweep)
            .stroke()
            .stroke_color(paint(accent))
            .begin_path()
            .arc(mid, mid, band, start(), &angle)
            .stroke()
            .stroke_color(paint(color::muted_foreground()))
            .line_width(stroke::BORDER.0)
            .begin_path()
            .move_to(mid - space::S1.0, mid)
            .line_to(mid + space::S1.0, mid)
            .move_to(mid, mid - space::S1.0)
            .line_to(mid, mid + space::S1.0)
            .stroke()
            .save()
            .translate(mid, mid)
            .rotate(&angle)
            .fill_color(paint(accent))
            .fill_rect(r * 0.35, -bar / 2.0, r * 0.5, bar)
            .stroke_color(paint(ink))
            .line_width(stroke::BORDER.0)
            .stroke_rect(bounds(
                point(px(r * 0.35), px(-bar / 2.0)),
                size(px(r * 0.5), px(bar)),
            ))
            .restore()
    })
    .size(move || px(total()))
    .hit_slop(move || touch_slop(nsh_core::Size::new(px(total()), px(total()))))
    .rounded(radius::FULL)
    .border(stroke::BORDER)
    .border_color(AdaptiveColor::TRANSPARENT)
    .focus(|s| s.border_color(color::ring));
    dial.control(
        knob,
        props.label,
        props.disabled,
        |v| format!("{v:.2}"),
        move |v| cx.emit(KnobEvent::Change(v)),
    )
}
