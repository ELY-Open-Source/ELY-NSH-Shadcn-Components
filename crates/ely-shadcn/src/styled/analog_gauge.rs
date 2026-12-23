//! 0324 AnalogGauge: a moving-coil panel gauge with a mirror band under its scale; the needle swings past the new reading and settles back (reference image 5 graticule, image 1 hatch and rails).

use std::f32::consts::PI;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`AnalogGauge`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AnalogGaugeVariant {
    /// A bone face with an ink needle.
    #[default]
    Panel,
    /// An ink face with an accent needle.
    Ink,
}

/// The props of [`AnalogGauge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AnalogGaugeProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The reading.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The scale's low end.
    #[prop(default)]
    pub min: Prop<f32>,
    /// The scale's high end.
    #[prop(default = 100.0)]
    pub max: Prop<f32>,
    /// The unit, the low end caption and the high end caption.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AnalogGaugeVariant>,
    /// The face width: 128, 192 or 256 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Half the needle's swing in degrees.
const SWING: f32 = 50.0;
/// Major divisions on the scale.
const MAJOR: usize = 5;

/// A panel gauge; screen readers hear the label, the reading and the unit.
#[component]
pub fn AnalogGauge(props: AnalogGaugeProps) -> impl IntoElement {
    let wide = move || match props.size.get() {
        Size::Small => space::S9.0 * 2.0,
        Size::Default => space::S9.0 * 3.0,
        Size::Large => space::S9.0 * 4.0,
    };
    let ink = move || props.variant.get() == AnalogGaugeVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let angle = move || {
        let (lo, hi) = (props.min.get(), props.max.get());
        let t = if hi > lo { ((props.value.get() - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 0.0 };
        (t * 2.0 - 1.0) * SWING
    };
    let (needle, last) = (animated_value(untracked(angle)), signal(untracked(angle)));
    effect(move || {
        let to = angle();
        let from = last.get_untracked();
        last.set(to);
        if to == from {
            return;
        }
        if reduce_motion() {
            needle.set(to);
            return;
        }
        let over = to + (to - from) * 0.08;
        needle.keyframes([Keyframe::at(0.6, over), Keyframe::at(0.85, to - (to - from) * 0.02), Keyframe::new(to)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
    });
    let line = move || if ink() { color::inverse_foreground() } else { color::foreground() };
    let face = canvas(move || {
        let w = wide();
        let (cx, cy, r) = (w / 2.0, w * 0.8, w * 0.62);
        let rad = |deg: f32| (deg - 90.0) * PI / 180.0;
        let mut p = Painter::new()
            .stroke_color(nsh_core::prelude::color(color::hatch()))
            .line_width(space::S2.0)
            .begin_path()
            .arc(cx, cy, r - space::S3.0, rad(-SWING), rad(SWING))
            .stroke()
            .stroke_color(nsh_core::prelude::color(line()))
            .line_width(stroke::HAIRLINE.0)
            .begin_path()
            .arc(cx, cy, r, rad(-SWING), rad(SWING))
            .stroke();
        for k in 0..=MAJOR * 5 {
            let a = rad(-SWING + 2.0 * SWING * k as f32 / (MAJOR * 5) as f32);
            let long = if k % 5 == 0 { space::S3.0 } else { space::S2.0 / 2.0 + stroke::HAIRLINE.0 };
            p = p.begin_path().move_to(cx + r * a.cos(), cy + r * a.sin()).line_to(cx + (r + long) * a.cos(), cy + (r + long) * a.sin()).stroke();
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let arm = move || wide() * 0.72;
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(format!("{} {:.1} {}", props.label.get(), props.value.get(), word(0))))
        .self_start()
        .gap(space::S1)
        .child(
            view()
                .relative()
                .w(move || px(wide()))
                .h(move || px(wide() * 0.62))
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(move || if ink() { color::inverse() } else { color::card() })
                .overflow_hidden()
                .child(face)
                .child(
                    view()
                        .absolute()
                        .left(move || px(wide() / 2.0 - stroke::HAIRLINE.0))
                        .top(move || px(wide() * 0.8 - arm()))
                        .w(stroke::BORDER)
                        .h(move || px(arm() * 2.0))
                        .bind_transform(TransformKind::Rotate, &needle)
                        .child(view().w_full().h(move || px(arm())).bg(move || if ink() { color::inverse_accent() } else { color::foreground() })),
                )
                .child(view().absolute().left(move || px(wide() / 2.0 - space::S2.0)).top(move || px(wide() * 0.8 - space::S2.0)).size(space::S4).rounded(radius::PILL).bg(line))
                .child(typeset(text(move || word(0)), text::MICRO).absolute().left(space::S0).right(space::S0).top(move || px(wide() * 0.34)).text_center().text_color(line)),
        )
        .child(
            view()
                .flex_row()
                .justify_between()
                .child(typeset(text(move || word(1)), text::MICRO).text_color(color::muted_foreground))
                .child(typeset(text(move || format!("{:.1}", props.value.get())), text::LABEL).text_color(color::foreground))
                .child(typeset(text(move || word(2)), text::MICRO).text_color(color::muted_foreground)),
        )
}
