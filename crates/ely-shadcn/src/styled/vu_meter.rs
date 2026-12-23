//! 0320 VuMeter: one needle window per channel on a -20 to +3 VU arc; the needle swings with VU ballistics and a small overshoot, and a lamp lights in the red zone (reference image 5 graticules, image 1 accent zones).

use std::f32::consts::PI;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`VuMeter`]; `window` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VuMeterVariant {
    /// Bone windows with ink scales.
    #[default]
    Window,
    /// Ink windows with accent needles.
    Ink,
}

/// The props of [`VuMeter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VuMeterProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// Each channel's name, under its window.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// Each channel's level in VU, -20 to +3.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The readout of the loudest channel, with `{value}`.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<VuMeterVariant>,
    /// The window width: 96, 128 or 192 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The scale's low and high ends in VU.
const LOW: f32 = -20.0;
const HIGH: f32 = 3.0;
/// Half the needle's swing in degrees.
const SWING: f32 = 48.0;
/// The scale's marks in VU.
const MARKS: [f32; 11] = [-20.0, -10.0, -7.0, -5.0, -3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0];

/// The needle angle in degrees from upright, by a nonlinear VU law that spreads the top of the scale.
fn angle(vu: f32) -> f32 {
    let volts = |v: f32| 10f32.powf(v / 20.0);
    let t = (volts(vu.clamp(LOW, HIGH)) - volts(LOW)) / (volts(HIGH) - volts(LOW));
    (t * 2.0 - 1.0) * SWING
}

/// A VU meter, its dials wrapping onto rows where they do not fit side by side; screen readers hear the label and the loudest level.
#[component]
pub fn VuMeter(props: VuMeterProps) -> impl IntoElement {
    let wide = move || match props.size.get() {
        Size::Small => space::S9.0 * 2.0,
        Size::Default => space::S9.0 * 2.0 + space::S7.0,
        Size::Large => space::S9.0 * 4.0,
    };
    let ink = move || props.variant.get() == VuMeterVariant::Ink;
    let level = move |i: usize| props.values.with(|v| v.get(i).copied().unwrap_or(LOW));
    let loudest = move || props.values.with(|v| v.iter().copied().fold(LOW, f32::max));
    let meter = move |i: usize| {
        let (needle, last) = (animated_value(angle(level(i))), signal(angle(level(i))));
        effect(move || {
            let to = angle(level(i));
            let from = last.get_untracked();
            last.set(to);
            if to == from {
                return;
            }
            if reduce_motion() {
                needle.set(to);
                return;
            }
            let over = to + (to - from).signum() * 1.5;
            needle.keyframes([Keyframe::at(0.8, over), Keyframe::new(to)], KeyframeTiming::new(motion::SLOW + motion::FAST).easing(motion::OUT));
        });
        let hot = move || level(i) > 0.0;
        let scale = canvas(move || {
            let w = wide();
            let (cx, cy, r) = (w / 2.0, w * 0.75, w * 0.62);
            let line = if ink() { color::inverse_foreground() } else { color::foreground() };
            let rad = |deg: f32| (deg - 90.0) * PI / 180.0;
            let mut p = Painter::new().stroke_color(nsh_core::prelude::color(line)).line_width(stroke::HAIRLINE.0).begin_path().arc(cx, cy, r, rad(-SWING), rad(angle(0.0))).stroke();
            p = p.stroke_color(nsh_core::prelude::color(color::destructive())).line_width(stroke::BORDER.0 * 2.0).begin_path().arc(cx, cy, r, rad(angle(0.0)), rad(SWING)).stroke();
            for mark in MARKS {
                let a = rad(angle(mark));
                let long = if mark == 0.0 || mark == LOW { space::S3.0 } else { space::S2.0 };
                p = p.stroke_color(nsh_core::prelude::color(if mark > 0.0 { color::destructive() } else { line })).line_width(stroke::HAIRLINE.0).begin_path().move_to(cx + r * a.cos(), cy + r * a.sin()).line_to(cx + (r + long) * a.cos(), cy + (r + long) * a.sin()).stroke();
            }
            p
        })
        .absolute()
        .inset(space::S0);
        let arm = move || wide() * 0.68;
        view()
            .items_center()
            .gap(space::S1)
            .child(
                view()
                    .relative()
                    .w(move || px(wide()))
                    .h(move || px(wide() * 0.6))
                    .rounded(radius::MICRO)
                    .border(stroke::BORDER)
                    .border_color(color::foreground)
                    .bg(move || if ink() { color::inverse() } else { color::card() })
                    .overflow_hidden()
                    .child(scale)
                    .child(
                        view()
                            .absolute()
                            .left(move || px(wide() / 2.0 - stroke::BORDER.0))
                            .top(move || px(wide() * 0.75 - arm()))
                            .w(stroke::BORDER)
                            .h(move || px(arm() * 2.0))
                            .bind_transform(TransformKind::Rotate, &needle)
                            .child(view().w_full().h(move || px(arm())).bg(move || if ink() { color::inverse_accent() } else { color::foreground() })),
                    )
                    .child(view().absolute().right(space::S2).top(space::S2).size(space::S2).rounded(radius::PILL).bg(move || if hot() { color::destructive() } else { color::led_off() })),
            )
            .child(typeset(text(move || props.channels.with(|c| c.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), props.readout.get().replace("{value}", &format!("{:+.1}", loudest())))))
        .gap(space::S2)
        .self_start()
        .child(dynamic(move || view().flex_row().flex_wrap().gap(space::S3).children((0..props.values.with(Vec::len).max(props.channels.with(Vec::len))).map(meter)).into_element()))
        .child(typeset(text(move || props.readout.get().replace("{value}", &format!("{:+.1}", loudest()))), text::LABEL).text_color(color::foreground))
}
