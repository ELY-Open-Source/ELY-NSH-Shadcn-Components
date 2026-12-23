//! 0304 DualKnob: two values on one shaft, a broad outer ring and a small inner cap, each turned by its own drag; the ring arcs its value in accent, the cap its value in ink, and one readout names both (reference image 4 knob faces, image 4 LCD readouts).

use std::f32::consts::PI;

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    behavior::dial::Dial,
    styled::text::typeset,
    tokens::{color, dial, radius, space, stroke, text},
};

/// The look of a [`DualKnob`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DualKnobVariant {
    /// Bone ring, ink cap.
    #[default]
    Outline,
    /// Ink ring, bone cap.
    Inverse,
}

/// The props of [`DualKnob`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DualKnobProps {
    /// The ring's name, the cap's name, then the readout with `{outer}` and `{inner}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The ring's value, in `0..=1`.
    #[prop(default)]
    pub outer: Prop<f32>,
    /// The cap's value, in `0..=1`.
    #[prop(default)]
    pub inner: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DualKnobVariant>,
    /// The ring: 64, 96 or 128 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DualKnob`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DualKnobEvent {
    /// A ring changed: 0 the outer, 1 the inner, and its value.
    #[args(ring, value)]
    Change(u32, f32),
}

fn face(size: Size) -> f32 {
    match size {
        Size::Small => space::S9.0,
        Size::Default => space::S9.0 + space::S6.0,
        Size::Large => 2.0 * space::S9.0,
    }
}

fn start() -> f32 {
    PI / 2.0 + (360.0 - dial::SWEEP_DEGREES).to_radians() / 2.0
}

/// A concentric pair: the cap sits on top, so a drag that starts on it turns only the cap.
#[component]
pub fn DualKnob(props: DualKnobProps, cx: Scope<DualKnobEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let unit = |value: Prop<f32>| Dial::new(value, Prop::from(0.0), Prop::from(1.0), Prop::from(0.0), dial::TRAVEL.0, true);
    let (outer, inner) = (unit(props.outer), unit(props.inner));
    let sweep = dial::SWEEP_DEGREES.to_radians();
    let turn = |d: Dial| d.travel.interpolate(&[0.0, d.span.get_untracked()], &[start() + sweep, start()]);
    let (ring_at, cap_at) = (turn(outer), turn(inner));
    let inverse = move || props.variant.get() == DualKnobVariant::Inverse;
    let big = move || face(props.size.get());
    let small = move || big() * 0.5;
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let ring = canvas(move || {
        let (mid, r) = (big() / 2.0, big() / 2.0 - stroke::BORDER.0);
        let fill = if inverse() { color::inverse() } else { color::card() };
        let mut p = Painter::new().fill_color(paint(fill)).stroke_color(paint(color::foreground())).line_width(stroke::BORDER.0).begin_path().arc(mid, mid, r, 0.0, 2.0 * PI).fill().stroke();
        p = p.stroke_color(paint(color::muted())).line_width(space::S1.0).begin_path().arc(mid, mid, r - space::S2.0, start(), start() + sweep).stroke();
        p = p.stroke_color(paint(color::accent())).begin_path().arc(mid, mid, r - space::S2.0, start(), &ring_at).stroke();
        p.save().translate(mid, mid).rotate(&ring_at).fill_color(paint(color::accent())).fill_rect(r - space::S4.0, -space::S1.0 / 2.0, space::S3.0, space::S1.0).restore()
    })
    .size(move || px(big()));
    let cap = canvas(move || {
        let (mid, r) = (small() / 2.0, small() / 2.0 - stroke::BORDER.0);
        let (fill, ink) = if inverse() { (color::card(), color::foreground()) } else { (color::inverse(), color::inverse_foreground()) };
        Painter::new()
            .fill_color(paint(fill))
            .stroke_color(paint(color::foreground()))
            .line_width(stroke::BORDER.0)
            .begin_path()
            .arc(mid, mid, r, 0.0, 2.0 * PI)
            .fill()
            .stroke()
            .stroke_color(paint(ink))
            .line_width(space::S1.0)
            .begin_path()
            .arc(mid, mid, r - space::S2.0, start(), &cap_at)
            .stroke()
            .save()
            .translate(mid, mid)
            .rotate(&cap_at)
            .fill_color(paint(ink))
            .fill_rect(0.0, -stroke::BORDER.0 / 2.0, r - space::S1.0, stroke::BORDER.0)
            .restore()
    })
    .size(move || px(small()));
    let ring_control = outer.control(
        view()
            .absolute()
            .inset(space::S0)
            .rounded(radius::PILL)
            .border(stroke::FOCUS)
            .border_color(AdaptiveColor::TRANSPARENT)
            .focus(|s| s.border_color(color::ring))
            .hit_slop(move || touch_slop(nsh_core::Size::new(px(big()), px(big()))))
            .child(ring),
        Prop::bind(move || word(0)),
        Prop::from(false),
        |v| format!("{v:.2}"),
        move |v| cx.emit(DualKnobEvent::Change(0, v)),
    );
    let cap_control = inner.control(
        view()
            .absolute()
            .left(move || px(big() / 4.0))
            .top(move || px(big() / 4.0))
            .rounded(radius::PILL)
            .border(stroke::FOCUS)
            .border_color(AdaptiveColor::TRANSPARENT)
            .focus(|s| s.border_color(color::ring))
            .hit_slop(move || touch_slop(nsh_core::Size::new(px(small()), px(small()))))
            .child(cap),
        Prop::bind(move || word(1)),
        Prop::from(false),
        |v| format!("{v:.2}"),
        move |v| cx.emit(DualKnobEvent::Change(1, v)),
    );
    view()
        .items_center()
        .gap(space::S2)
        .child(view().relative().size(move || px(big())).child(ring_control).child(cap_control))
        .child(
            typeset(text(move || word(2).replace("{outer}", &format!("{:.2}", outer.value.get())).replace("{inner}", &format!("{:.2}", inner.value.get()))), text::READOUT)
                .text_size(text::LABEL.size)
                .line_height(text::LABEL.line_height)
                .text_color(color::foreground),
        )
}
