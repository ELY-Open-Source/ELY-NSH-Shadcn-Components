//! 0304 DualKnob: two values on one shaft, a broad ring and a cap on top of it, each turned by its own drag inside its own arc.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    behavior::dial::Dial,
    styled::{
        knob::{GAP, RING, SWING, arcs, cap, pointer},
        look::{named, says},
        text::{fill, typeset},
    },
    tokens::{color, dial, radius, space, stroke, text},
};

/// The look of a [`DualKnob`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DualKnobVariant {
    /// Ring and cap in the card color.
    #[default]
    Default,
    /// The cap in the primary color.
    Filled,
}

/// The props of [`DualKnob`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DualKnobProps {
    /// What screen readers call the ring and the cap (empty: that part is not there), then the line under them: `{outer}` and `{inner}` are their values.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The ring's value, 0 to 1.
    #[prop(default)]
    pub outer: Prop<f32>,
    /// The cap's value, 0 to 1.
    #[prop(default)]
    pub inner: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DualKnobVariant>,
    /// The ring: 64, 96 or 128 pt; never under 96 pt on touch screens, so that a finger finds both parts.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DualKnob`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DualKnobEvent {
    /// A drag ended or a key moved a part: 0 the ring, 1 the cap, and its value.
    #[args(ring, value)]
    Change(u32, f32),
}

/// The side of the ring at `size`.
fn body(size: Size) -> Points {
    match size {
        Size::Small if is_desktop() => space::S16,
        Size::Small | Size::Default => space::S16 + space::S8,
        Size::Large => space::S16 * 2.0,
    }
}

/// The number shown and spoken for a value.
fn reading(value: f32) -> String {
    format!("{value:.2}")
}

/// Two dials on one shaft: a drag that starts on the cap turns only the cap; arrows, Page Up / Down, Home and End step the focused one.
#[component]
pub fn DualKnob(props: DualKnobProps, cx: Scope<DualKnobEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let unit = |value: Prop<f32>| Dial::new(value, Prop::from(0.0), Prop::from(1.0), Prop::from(0.0), dial::TRAVEL.0, true);
    let (outer, inner) = (unit(props.outer), unit(props.inner));
    let turn = |d: Dial| d.travel.interpolate(&[0.0, dial::TRAVEL.0], &[SWING, -SWING]);
    let big = move || body(props.size.get());
    let small = move || big() / 2.0;
    let rim = (GAP + RING) * 2.0;
    let filled = move || props.variant.get() == DualKnobVariant::Filled;
    let ring = move || {
        let outer_turn = turn(outer);
        let notch = view()
            .absolute()
            .inset(space::S0)
            .items_center()
            .pt(move || if big() > space::S16 { space::S1 } else { stroke::BORDER })
            .bind_transform(TransformKind::Rotate, &outer_turn)
            .child(view().w(stroke::RING).h(move || if big() > space::S16 { space::S2 } else { space::S1 }).rounded(radius::FULL).bg(color::primary));
        let scale = canvas(move || {
            let side = (big() + rim).0;
            arcs(Painter::new(), side, (side - RING.0) / 2.0, &outer_turn)
        });
        let ring = view()
            .group()
            .size(move || big() + rim)
            .min_w(touch_min())
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .cursor(Cursor::NsResize)
            .on_pan_start(move |_: &PanEvent| outer.follow())
            .child(scale.absolute().inset(space::S0))
            .child(cap(big, || false).child(notch));
        outer.control(ring, Prop::bind(move || word(0)), Prop::from(false), reading, move |v| cx.emit(DualKnobEvent::Change(0, v)))
    };
    let top = move || {
        let inner_turn = turn(inner);
        let pin = pointer(&inner_turn, filled);
        let inner_scale = canvas(move || {
            let side = (small() + rim).0;
            arcs(Painter::new(), side, (side - RING.0) / 2.0, &inner_turn)
        });
        let top = view()
            .group()
            .size(move || small() + rim)
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .cursor(Cursor::NsResize)
            .on_pan_start(move |_: &PanEvent| inner.follow())
            .child(inner_scale.absolute().inset(space::S0))
            .child(cap(small, filled).child(pin));
        inner.control(top, Prop::bind(move || word(1)), Prop::from(false), reading, move |v| cx.emit(DualKnobEvent::Change(1, v)))
    };
    let line = move || fill(&word(2), &[("outer", &reading(outer.shown())), ("inner", &reading(inner.shown()))]);
    let readout = dynamic(move || (!word(2).is_empty()).then(|| typeset(text(line).number_of_lines(1), text::LABEL).tabular_nums().text_color(color::foreground)));
    // Hugs the knob in a column without leaving the middle of a row.
    view().items_start().child(
        view()
            .items_center()
            .gap(space::S2)
            .child(
                view()
                    .size(move || big() + rim)
                    .min_w(touch_min())
                    .child(named(move || word(0), ring))
                    .child(view().absolute().inset(space::S0).items_center().justify_center().pointer_events(PointerEvents::BoxNone).child(named(move || word(1), top))),
            )
            .child(readout),
    )
}
