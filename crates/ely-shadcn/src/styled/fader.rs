//! 0305 Fader: a value on an upright throw, a cap that slides along a slot filled up to it.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    behavior::dial::Dial,
    motion::state_transition,
    styled::{
        knob::paint,
        look::{dimmed, ringed},
    },
    tokens::{color, radius, shadow, size, space, stroke},
};

/// The look of a [`Fader`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FaderVariant {
    /// A cap in the card color.
    #[default]
    Default,
    /// A cap in the primary color, for the fader of the whole mix.
    Filled,
}

/// The props of [`Fader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FaderProps {
    /// The value, in `min..=max`; the fader keeps where it was moved until the app sets another.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The value at the bottom.
    #[prop(default)]
    pub min: Prop<f32>,
    /// The value at the top.
    #[prop(default = 1.0)]
    pub max: Prop<f32>,
    /// The step the value snaps to; 0 moves freely.
    #[prop(default)]
    pub step: Prop<f32>,
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FaderVariant>,
    /// The height: 128, 160 or 224 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No moving.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Fader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FaderEvent {
    /// A drag ended or a key moved it to this value.
    Change(f32),
}

/// The height of the cap.
const CAP: Points = space::S5;

/// The width of the cap.
const CAP_WIDTH: Points = px(space::S6.0 + space::S1.0);

/// The width of the slot.
const SLOT: Points = space::S1_5;

/// The even parts of the throw the scale marks.
const PARTS: u32 = 4;

/// The length of a mark of the scale.
const MARK: Points = space::S1;

/// The height at `size`: 128, 160 or 224 pt.
pub(crate) fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 2.0,
        Size::Default => space::S16 * 2.0 + space::S8,
        Size::Large => space::S16 * 3.0 + space::S8,
    }
}

/// The drag of the whole throw at `size`.
pub(crate) fn throw(size: Size) -> f32 {
    (height(size) - CAP).0
}

/// The body of a fader for `dial`: the slot, the scale beside it and the cap, ringed with the keyboard focus.
pub(crate) fn channel(dial: Dial, size: Prop<Size>, filled: impl Fn() -> bool + Copy + 'static) -> View {
    let wide = touch_height(size::CONTROL_LARGE);
    let body = dynamic(move || {
        let (tall, span) = (height(size.get()), throw(size.get()));
        let travel = dial.travel.interpolate(&[0.0, span], &[0.0, span]);
        let scale = canvas(move || {
            let p = Painter::new().stroke_color(paint(color::muted_foreground())).line_width(stroke::BORDER.0);
            (0..=PARTS).fold(p, |p, i| {
                let y = CAP.0 / 2.0 + span * i as f32 / PARTS as f32;
                p.begin_path().move_to(0.0, y).line_to(MARK.0, y).move_to(wide.0 - MARK.0, y).line_to(wide.0, y).stroke()
            })
        });
        let slot = view()
            .absolute()
            .top(CAP / 2.0)
            .bottom(CAP / 2.0)
            .left((wide - SLOT) / 2.0)
            .w(SLOT)
            .rounded(radius::FULL)
            .overflow_hidden()
            .bg(color::muted)
            .child(view().size_full().bg(color::primary).bind_translate_y(&travel));
        let cap = view()
            .absolute()
            .top(space::S0)
            .left((wide - CAP_WIDTH) / 2.0)
            .w(CAP_WIDTH)
            .h(CAP)
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(move || if filled() { color::primary() } else { color::input() })
            .bg(move || if filled() { color::primary() } else { color::card() })
            .shadow(shadow::SM)
            .group_hover(|s| s.shadow(shadow::MD))
            .group_focus_visible(ringed)
            .bind_translate_y(&travel)
            .child(view().w(space::S3).h(stroke::LINE).rounded(radius::FULL).bg(move || if filled() { color::primary_foreground() } else { color::primary() }));
        view().w(wide).h(tall).child(scale.absolute().inset(space::S0)).child(slot).child(state_transition(cap))
    });
    view().group().w(wide).flex_shrink_0().cursor(Cursor::NsResize).disabled_style(dimmed).child(body)
}

/// A drag moves the cap; arrows, Page Up / Down, Home and End step it.
#[component]
pub fn Fader(props: FaderProps, cx: Scope<FaderEvent>) -> impl IntoElement {
    let dial = Dial::new(props.value, props.min, props.max, props.step, Prop::bind(move || throw(props.size.get())), true);
    let fader = channel(dial, props.size, move || props.variant.get() == FaderVariant::Filled);
    dial.control(fader, props.label, props.disabled, |v| format!("{v:.2}"), move |v| cx.emit(FaderEvent::Change(v)))
}
