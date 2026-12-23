//! 0303 SteppedKnob: a rotary that clicks into named positions printed round its face; the drag sweeps the pointer, release snaps it to a detent, and the landed name lights (reference image 4 0303 STEPPEDKNOB, image 3 silkscreen legends).

use std::f32::consts::PI;

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    behavior::dial::Dial,
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, dial, radius, space, stroke, text},
};

/// The look of a [`SteppedKnob`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SteppedKnobVariant {
    /// Bone face, ink detents.
    #[default]
    Outline,
    /// Ink face, light detents.
    Inverse,
}

/// The props of [`SteppedKnob`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SteppedKnobProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The position names, from the left stop clockwise.
    #[prop(default)]
    pub positions: Prop<Vec<SharedString>>,
    /// The position chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SteppedKnobVariant>,
    /// The face: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SteppedKnob`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SteppedKnobEvent {
    /// The knob clicked into this position.
    #[args(index)]
    Change(u32),
}

fn face(size: Size) -> f32 {
    match size {
        Size::Small => space::S8.0,
        Size::Default => space::S9.0,
        Size::Large => space::S9.0 + space::S6.0,
    }
}

/// The angle in radians of the left stop; positions spread clockwise over the sweep.
fn start() -> f32 {
    PI / 2.0 + (360.0 - dial::SWEEP_DEGREES).to_radians() / 2.0
}

/// A stepped knob: a name pressed on the ring jumps there; drags and keys move one detent at a time.
#[component]
pub fn SteppedKnob(props: SteppedKnobProps, cx: Scope<SteppedKnobEvent>) -> impl IntoElement {
    let at = signal(props.value.get_untracked());
    effect(move || at.set(props.value.get()));
    let last = move || props.positions.with(Vec::len).saturating_sub(1) as f32;
    let knob = Dial::new(Prop::bind(move || at.get() as f32), Prop::from(0.0), Prop::bind(move || last().max(1.0)), Prop::from(1.0), dial::TRAVEL.0 / 2.0, true);
    let sweep = dial::SWEEP_DEGREES.to_radians();
    let angle = knob.travel.interpolate(&[0.0, knob.span.get_untracked()], &[start() + sweep, start()]);
    let name = move |i: usize| props.positions.with(|p| p.get(i).cloned().unwrap_or_default());
    let inverse = move || props.variant.get() == SteppedKnobVariant::Inverse;
    let r = move || face(props.size.get()) / 2.0;
    let total = move || face(props.size.get()) + 2.0 * space::S9.0;
    let spot = move |i: usize| start() + if last() > 0.0 { i as f32 / last() * sweep } else { 0.0 };
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let body = canvas(move || {
        let (r, mid) = (r(), face(props.size.get()) / 2.0 + space::S1.0);
        let (fill, line) = if inverse() { (color::inverse(), color::inverse_line()) } else { (color::card(), color::foreground()) };
        let mut p = Painter::new().line_width(stroke::BORDER.0).stroke_color(paint(color::foreground()));
        for i in 0..=last() as usize {
            let a = spot(i);
            p = p.begin_path().move_to(mid + (r - space::S1.0) * a.cos(), mid + (r - space::S1.0) * a.sin()).line_to(mid + (r + space::S1.0) * a.cos(), mid + (r + space::S1.0) * a.sin()).stroke();
        }
        p.fill_color(paint(fill))
            .stroke_color(paint(line))
            .begin_path()
            .arc(mid, mid, r - space::S1.0, 0.0, 2.0 * PI)
            .fill()
            .stroke()
            .save()
            .translate(mid, mid)
            .rotate(&angle)
            .fill_color(paint(color::accent()))
            .fill_rect(0.0, -space::S1.0 / 2.0, r - space::S2.0, space::S1.0)
            .fill_color(paint(if inverse() { color::inverse_foreground() } else { color::foreground() }))
            .begin_path()
            .arc(0.0, 0.0, space::S1.0, 0.0, 2.0 * PI)
            .fill()
            .restore()
    })
    .size(move || px(face(props.size.get()) + space::S2.0));
    let control = knob
        .control(
            view()
                .absolute()
                .left(move || px(total() / 2.0 - r() - space::S1.0))
                .top(move || px(total() / 2.0 - r() - space::S1.0))
                .hit_slop(move || touch_slop(nsh_core::Size::new(px(r() * 2.0), px(r() * 2.0))))
                .rounded(radius::PILL)
                .border(stroke::FOCUS)
                .border_color(AdaptiveColor::TRANSPARENT)
                .focus(|s| s.border_color(color::ring))
                .child(body),
            props.label,
            Prop::from(false),
            move |v| name(v as usize).to_string(),
            move |v| {
                at.set(v as u32);
                cx.emit(SteppedKnobEvent::Change(v as u32));
            },
        );
    let legend = move |i: usize| {
        let a = spot(i);
        let reach = r() + space::S5.0;
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(name(i)))
            .on_press(move || {
                at.set(i as u32);
                cx.emit(SteppedKnobEvent::Change(i as u32));
            })
            .absolute()
            .left(px(total() / 2.0 + reach * a.cos() - space::S9.0 / 2.0))
            .top(px(total() / 2.0 + reach * a.sin() - space::S2.0))
            .w(space::S9)
            .h(space::S4)
            .items_center()
            .justify_center()
            .border_b(stroke::BORDER)
            .border_color(move || if at.get() as usize == i { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .focus_visible(|s| s.border_color(color::ring))
            .child(typeset(text(move || name(i)), text::MICRO).uppercase().text_color(move || if at.get() as usize == i { color::foreground() } else { color::muted_foreground() }))
    };
    view()
        .relative()
        .size(move || px(total()))
        .child(control)
        .child(dynamic(move || view().absolute().inset(space::S0).children((0..=last() as usize).map(legend)).into_element()))
}
