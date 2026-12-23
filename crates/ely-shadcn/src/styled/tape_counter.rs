//! 0325 TapeCounter: a four-wheel mechanical tape counter; each wheel rolls the short way through its carry, the drum shading curves the figures, and reset spins every wheel home (reference image 4 counter windows, image 2 legend keys).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`TapeCounter`]; `drum` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TapeCounterVariant {
    /// Ink figures on bone wheels.
    #[default]
    Drum,
    /// Bone figures on ink wheels.
    Ink,
}

/// The props of [`TapeCounter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TapeCounterProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The count; it wraps at 10000 like the mechanism.
    #[prop(default)]
    pub value: Prop<i32>,
    /// The reset key's legend and the spoken readout with `{value}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TapeCounterVariant>,
    /// The figure height: 16, 24 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TapeCounter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TapeCounterEvent {
    /// The reset key zeroed the count.
    Reset,
}

/// Wheels in the window.
const WHEELS: u32 = 4;

/// A tape counter; screen readers hear the spoken readout.
#[component]
pub fn TapeCounter(props: TapeCounterProps, cx: Scope<TapeCounterEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S4.0,
        Size::Default => space::S5.0 + space::S1.0,
        Size::Large => space::S6.0 + space::S2.0,
    };
    let ink = move || props.variant.get() == TapeCounterVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let count = signal(props.value.get_untracked().rem_euclid(10000));
    effect(move || count.set(props.value.get().rem_euclid(10000)));
    let shown = move || format!("{:04}", count.get());
    let wheel = move |k: u32| {
        let digit = move || (count.get() / 10i32.pow(WHEELS - 1 - k)) % 10;
        let (roll, last) = (animated_value(untracked(digit) as f32), signal(untracked(digit)));
        effect(move || {
            let (to, from) = (digit(), last.get_untracked());
            last.set(to);
            if to == from {
                return;
            }
            let ahead = (to - from).rem_euclid(10) <= 5;
            let (start, end) = match (ahead, to < from) {
                (true, true) => (from, to + 10),
                (false, false) => (from + 10, to),
                _ => (from, to),
            };
            roll.set(start as f32);
            animate(&roll, end as f32, if reduce_motion() { motion::INSTANT } else { motion::SLOW }, motion::OUT);
        });
        let h = tall();
        let fig = move || if ink() { color::inverse_foreground() } else { color::foreground() };
        let shade = canvas(move || {
            let (w, h) = (tall() * 0.75, tall());
            let shadow = if ink() { color::inverse() } else { color::foreground() };
            let mut p = Painter::new().fill_color(nsh_core::prelude::color(shadow));
            for band in 0..4 {
                let edge = h * 0.06 * (4 - band) as f32;
                p = p.global_alpha(0.12).fill_rect(0.0, 0.0, w, edge).fill_rect(0.0, h - edge, w, edge);
            }
            p.global_alpha(1.0)
        })
        .absolute()
        .inset(space::S0);
        view()
            .relative()
            .w(px(h * 0.75))
            .h(px(h))
            .overflow_hidden()
            .bg(move || if ink() { color::inverse() } else { color::card() })
            .border_r(stroke::HAIRLINE)
            .border_color(color::foreground)
            .child(view().bind_transform(TransformKind::TranslateY, &roll.interpolate(&[0.0, 19.0], &[0.0, -19.0 * h])).children((0..20).map(move |d| {
                view().h(px(h)).items_center().justify_center().child(text((d % 10).to_string()).font_family(text::READOUT.font).font_weight(FontWeight(text::READOUT.weight)).text_size(px(h * 0.72)).line_height(px(h)).text_color(fig))
            })))
            .child(shade)
    };
    let key = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(0)))
        .on_press(move || {
            count.set(0);
            cx.emit(TapeCounterEvent::Reset);
        })
        .items_center()
        .justify_center()
        .px(space::S2)
        .h(touch_height(size::CONTROL_SMALL))
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(typeset(text(move || word(0)), text::MICRO).text_color(color::foreground));
    view()
        .flex_row()
        .items_center()
        .self_start()
        .gap(space::S2)
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::Image)
                .label(move || SharedString::from(format!("{} {}", props.label.get(), word(1).replace("{value}", &shown()))))
                .flex_row()
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .overflow_hidden()
                .child(dynamic(move || view().flex_row().children((0..WHEELS).map(wheel)).into_element())),
        )
        .child(key)
}
