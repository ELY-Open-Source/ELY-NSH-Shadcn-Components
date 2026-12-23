//! 0350 Goniometer: a mid/side scope on a diamond of L and R axes; the stereo cloud for the set correlation breathes and sways on the render thread, the correlation needle trembles about its value, and a phase warning blinks below zero (reference image 5 graticule, image 9 level bars).

use std::f32::consts::PI;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Goniometer`]; `inverse` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum GoniometerVariant {
    /// Signal cloud on an ink screen.
    #[default]
    Inverse,
    /// Ink cloud on a bone screen.
    Outline,
}

/// The props of [`Goniometer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GoniometerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The correlation, from -1 (out of phase) through 0 (wide) to 1 (mono).
    #[prop(default)]
    pub value: Prop<f32>,
    /// The level, 0 to 1.
    #[prop(default = 0.8)]
    pub level: Prop<f32>,
    /// The L and R axis legends, the correlation legend, the readout with `{value}`, and the phase warning.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<GoniometerVariant>,
    /// The scope side: 128, 160 or 224 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Points in the cloud.
const POINTS: usize = 240;
/// Frames of the breathing and swaying loop.
const FRAMES: usize = 6;

/// A repeatable -1..1 value for sample `k` of stream `s`.
fn noise(k: usize, s: u32) -> f32 {
    let n = (k as u32).wrapping_mul(2654435761) ^ s.wrapping_mul(2246822519);
    (n.wrapping_mul(3266489917) >> 16 & 0xffff) as f32 / 32767.5 - 1.0
}

/// A phase scope with a correlation meter.
#[component]
pub fn Goniometer(props: GoniometerProps) -> impl IntoElement {
    let side = move || match props.size.get() {
        Size::Small => space::S9.0 * 2.0,
        Size::Default => space::S9.0 * 2.0 + space::S6.0,
        Size::Large => space::S9.0 * 3.0 + space::S6.0,
    };
    let inverse = move || props.variant.get() == GoniometerVariant::Inverse;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let corr = move || props.value.get().clamp(-1.0, 1.0);
    let (breath, sway, needle, warn) = (animated_value(1.0), animated_value(0.0), animated_value(0.0), animated_value(0.0));
    effect(move || {
        let (c, level) = (corr(), props.level.get().clamp(0.0, 1.0));
        let at = |k: usize| k as f32 / FRAMES as f32;
        animate(&needle, c, motion::SLOW, motion::OUT);
        if reduce_motion() {
            breath.set(level);
            sway.set(0.0);
            warn.set(if c < 0.0 { 1.0 } else { 0.0 });
            return;
        }
        breath.keyframes((0..=FRAMES).map(|k| Keyframe::at(at(k), level * (0.8 + 0.2 * (noise(k % FRAMES, 7) * 0.5 + 0.5)))), KeyframeTiming::new(motion::EMPHASIS * FRAMES as f32 / 2.0).easing(motion::OUT).infinite());
        sway.keyframes((0..=FRAMES).map(|k| Keyframe::at(at(k), (1.0 - c.abs()) * 6.0 * noise(k % FRAMES, 11))), KeyframeTiming::new(motion::EMPHASIS * FRAMES as f32).easing(motion::OUT).infinite());
        needle.keyframes((0..=FRAMES).map(|k| Keyframe::at(at(k), (c + 0.06 * noise(k % FRAMES, 3)).clamp(-1.0, 1.0))), KeyframeTiming::new(motion::EMPHASIS * 2.0).easing(motion::LINEAR).infinite());
        if c < 0.0 {
            warn.keyframes([Keyframe::at(0.0, 1.0), Keyframe::at(0.5, 1.0), Keyframe::at(0.5, 0.2), Keyframe::at(1.0, 0.2)], KeyframeTiming::new(motion::PULSE).easing(motion::LINEAR).infinite());
        } else {
            warn.stop();
            animate(&warn, 0.0, motion::BASE, motion::OUT);
        }
    });
    let dots = move || if inverse() { color::signal() } else { color::foreground() };
    let axes = canvas(move || {
        let s = side();
        let tone = if inverse() { color::inverse_line() } else { color::border() };
        let c = s / 2.0;
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(tone)).line_width(stroke::HAIRLINE.0).begin_path().move_to(c, 0.0).line_to(s, c).line_to(c, s).line_to(0.0, c).close_path().stroke().begin_path().move_to(0.0, 0.0).line_to(s, s).move_to(s, 0.0).line_to(0.0, s).stroke().line_dash(&[space::S1, space::S1]).begin_path().move_to(c, 0.0).line_to(c, s).move_to(0.0, c).line_to(s, c).stroke().line_dash(&[]);
        for ring in [0.25f32, 0.5, 0.75] {
            p = p.begin_path().arc(c, c, c * ring, 0.0, 2.0 * PI).stroke();
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let cloud = canvas(move || {
        let (s, c) = (side(), corr());
        let mid = s / 2.0;
        let other = (1.0 - c * c).max(0.0).sqrt();
        let mut p = Painter::new().fill_color(nsh_core::prelude::color(dots()));
        for k in 0..POINTS {
            let t = k as f32 / POINTS as f32 * 2.0 * PI * 3.0;
            let l = 0.7 * t.sin() + 0.3 * noise(k, 1);
            let r = c * l + other * (0.7 * (t * 1.7).cos() + 0.3 * noise(k, 2));
            let (m, sd) = ((l + r) / 2.0, (l - r) / 2.0);
            p = p.fill_rect(mid + sd * mid * 0.9 - stroke::HAIRLINE.0, mid - m * mid * 0.9 - stroke::HAIRLINE.0, stroke::BORDER.0, stroke::BORDER.0);
        }
        p
    })
    .absolute()
    .inset(space::S0)
    .origin_center()
    .bind_transform(TransformKind::Scale, &breath)
    .bind_transform(TransformKind::Rotate, &sway);
    let legend = move |i: usize| typeset(text(move || word(i)), text::MICRO).text_color(move || if inverse() { color::inverse_foreground() } else { color::muted_foreground() });
    let scope = view()
        .relative()
        .size(move || px(side()))
        .overflow_hidden()
        .child(axes)
        .child(cloud)
        .child(legend(0).absolute().left(space::S1).top(space::S1))
        .child(legend(1).absolute().right(space::S1).top(space::S1));
    let meter = move || {
        let w = side();
        let tone = if inverse() { color::inverse_line() } else { color::border() };
        view()
            .relative()
            .w(px(w))
            .h(space::S3)
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(tone)
            .child(view().absolute().top(space::S0).bottom(space::S0).left(px(w / 2.0)).w(stroke::HAIRLINE).bg(tone))
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(px(w / 2.0)).bg(color::hatch))
            .child(view().absolute().top(px(-stroke::BORDER.0)).bottom(px(-stroke::BORDER.0)).left(px(-stroke::BORDER.0 / 2.0)).w(stroke::BORDER).bg(move || if inverse() { color::inverse_accent() } else { color::accent() }).bind_transform(TransformKind::TranslateX, &needle.interpolate(&[-1.0, 1.0], &[0.0, w])))
            .into_element()
    };
    let readout = move || SharedString::from(word(3).replace("{value}", &format!("{:+.2}", corr())));
    view()
        .role(AccessibilityRole::Image)
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), readout())))
        .self_start()
        .gap(space::S2)
        .p(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if inverse() { color::inverse() } else { color::card() })
        .child(scope)
        .child(view().flex_row().justify_between().items_center().child(legend(2)).child(typeset(text(readout), text::LABEL).text_color(move || if inverse() { color::inverse_foreground() } else { color::foreground() })))
        .child(dynamic(meter))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .bind_opacity(&warn)
                .child(view().size(space::S2).rounded(radius::PILL).bg(color::destructive))
                .child(typeset(text(move || word(4)), text::MICRO).text_color(move || if inverse() { color::inverse_foreground() } else { color::foreground() })),
        )
}
