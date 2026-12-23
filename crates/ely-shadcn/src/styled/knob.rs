//! 0301 Knob: a value turned by a vertical drag, a raised cap inside the ring that fills up to it.

use nsh_core::{Hsla, TransformKind, canvas::LineCap, element::AnimatedNode, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    behavior::dial::Dial,
    motion::state_transition,
    styled::look::{dimmed, ringed},
    tokens::{color, dial, radius, shadow, space, stroke},
};

/// The look of a [`Knob`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KnobVariant {
    /// A cap in the card color.
    #[default]
    Default,
    /// A cap in the primary color, for the one knob that matters.
    Filled,
}

/// The props of [`Knob`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KnobProps {
    /// The value, in `min..=max`; the knob keeps where it was turned until the app sets another.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The value at the left stop.
    #[prop(default)]
    pub min: Prop<f32>,
    /// The value at the right stop.
    #[prop(default = 1.0)]
    pub max: Prop<f32>,
    /// The step the value snaps to, each with its tick; 0 turns freely.
    #[prop(default)]
    pub step: Prop<f32>,
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KnobVariant>,
    /// The cap: 48, 64 or 96 pt; the ring and its ticks take 14 pt more on each side.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No turning.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Knob`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KnobEvent {
    /// A drag ended or a key moved it to this value.
    Change(f32),
}

/// How far the stops stand left and right of the top, in degrees.
pub(crate) const SWING: f32 = dial::SWEEP_DEGREES / 2.0;

/// The room between a cap and its ring.
pub(crate) const GAP: Points = space::S1;

/// The weight of the ring.
pub(crate) const RING: Points = space::S1;

/// The room between the ring and its ticks.
const TICK_GAP: Points = space::S0_5;

/// The length of a tick.
const TICK: Points = space::S1;

/// The distance of a pointer from the edge of its cap and its length, as shares of the cap.
const POINTER: (f32, f32) = (0.1, 0.3);

/// The even parts of the ring a knob without steps marks.
const QUARTERS: u32 = 4;

/// The most steps with a tick each.
const TICKS: f32 = 24.0;

/// The side of a cap at `size`: 48, 64 or 96 pt.
pub(crate) fn face(size: Size) -> Points {
    match size {
        Size::Small => space::S12,
        Size::Default => space::S16,
        Size::Large => space::S16 + space::S8,
    }
}

/// A theme color for a canvas.
pub(crate) fn paint(color: AdaptiveColor) -> Hsla {
    nsh_core::prelude::color(color)
}

/// `degrees` clockwise from the top as a canvas takes them: radians from the right.
pub(crate) fn radians(degrees: f32) -> f32 {
    (degrees - 90.0).to_radians()
}

/// The point `r` away from the middle `mid`, `degrees` clockwise from the top.
pub(crate) fn spot(mid: f32, r: f32, degrees: f32) -> (f32, f32) {
    let (y, x) = radians(degrees).sin_cos();
    (mid + r * x, mid + r * y)
}

/// The cap of a knob, a raised disc; ringed while the group around it has the keyboard focus.
pub(crate) fn cap(side: impl Fn() -> Points + Copy + 'static, filled: impl Fn() -> bool + Copy + 'static) -> View {
    let cap = view()
        .size(side)
        .flex_shrink_0()
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(move || if filled() { color::primary() } else { color::border() })
        .bg(move || if filled() { color::primary() } else { color::card() })
        .shadow(shadow::SM)
        .group_hover(|s| s.shadow(shadow::MD))
        .group_focus_visible(ringed);
    state_transition(cap)
}

/// The mark near the edge of a cap, `turn` degrees clockwise from its top.
pub(crate) fn pointer(turn: &AnimatedNode, filled: impl Fn() -> bool + Copy + 'static) -> View {
    view().absolute().inset(space::S0).items_center().pt(relative(POINTER.0)).bind_transform(TransformKind::Rotate, turn).child(
        view().w(stroke::RING).h(relative(POINTER.1)).rounded(radius::FULL).bg(move || if filled() { color::primary_foreground() } else { color::primary() }),
    )
}

/// A ring `r` from the middle of a `side` wide canvas: its track, and the value from the left stop up to `turn`.
pub(crate) fn arcs(p: Painter, side: f32, r: f32, turn: &AnimatedNode) -> Painter {
    let mid = side / 2.0;
    let end = turn.sub(90.0).mul(1.0_f32.to_radians());
    p.line_cap(LineCap::Round)
        .line_width(RING.0)
        .stroke_color(paint(color::muted()))
        .begin_path()
        .arc(mid, mid, r, radians(-SWING), radians(SWING))
        .stroke()
        .stroke_color(paint(color::primary()))
        .begin_path()
        .arc(mid, mid, r, radians(-SWING), &end)
        .stroke()
}

/// A drag up turns it to the right, down to the left; arrows, Page Up / Down, Home and End step it.
#[component]
pub fn Knob(props: KnobProps, cx: Scope<KnobEvent>) -> impl IntoElement {
    let dial = Dial::new(props.value, props.min, props.max, props.step, dial::TRAVEL.0, true);
    let turn = dial.travel.interpolate(&[0.0, dial::TRAVEL.0], &[SWING, -SWING]);
    let side = move || face(props.size.get());
    let whole = move || side() + (GAP + RING + TICK_GAP + TICK) * 2.0;
    let filled = move || props.variant.get() == KnobVariant::Filled;
    let marks = move || {
        let steps = ((props.max.get() - props.min.get()) / props.step.get()).round();
        if (2.0..=TICKS).contains(&steps) { steps as u32 } else { QUARTERS }
    };
    let scale = canvas(move || {
        let (side, r) = (whole().0, side().0 / 2.0 + GAP.0);
        let p = arcs(Painter::new(), side, r + RING.0 / 2.0, &turn).line_cap(LineCap::Butt).line_width(stroke::BORDER.0).stroke_color(paint(color::muted_foreground()));
        let from = r + RING.0 + TICK_GAP.0;
        (0..=marks()).fold(p, |p, i| {
            let at = SWING * (2.0 * i as f32 / marks() as f32 - 1.0);
            let ((x, y), (to_x, to_y)) = (spot(side / 2.0, from, at), spot(side / 2.0, from + TICK.0, at));
            p.begin_path().move_to(x, y).line_to(to_x, to_y).stroke()
        })
    })
    .absolute()
    .inset(space::S0);
    let knob = view()
        .group()
        .size(whole)
        .min_w(touch_min())
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(radius::FULL)
        .cursor(Cursor::NsResize)
        .disabled_style(dimmed)
        .child(scale)
        .child(cap(side, filled).child(pointer(&turn, filled)));
    dial.control(knob, props.label, props.disabled, |v| format!("{v:.2}"), move |v| cx.emit(KnobEvent::Change(v)))
}
