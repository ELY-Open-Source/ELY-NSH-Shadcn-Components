//! 0350 Goniometer: how the two channels of a sound stand to each other, as a cloud of points over a scale from out of phase to mono.

use std::f32::consts::PI;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        knob::paint,
        look::card,
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`Goniometer`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum GoniometerVariant {
    /// In a card.
    #[default]
    Default,
    /// On a quiet fill, without a border.
    Secondary,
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
    /// The names of the left and right axes, the name of the scale, the readout with `{value}`, and the phase warning.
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

/// Below zero the warning takes the place of the scale's name, its dot blinking.
#[component]
pub fn Goniometer(props: GoniometerProps) -> impl IntoElement {
    let side = move || match props.size.get() {
        Size::Small => space::S16.0 * 2.0,
        Size::Default => space::S16.0 * 2.0 + space::S8.0,
        Size::Large => space::S16.0 * 3.0 + space::S8.0,
    };
    let secondary = move || props.variant.get() == GoniometerVariant::Secondary;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let finite = |given: f32, or: f32| if given.is_finite() { given } else { or };
    let corr = move || finite(props.value.get(), 0.0).clamp(-1.0, 1.0);
    let (breath, sway, needle, warn) = (animated_value(1.0), animated_value(0.0), animated_value(0.0), animated_value(0.0));
    effect(move || {
        let (c, level) = (corr(), finite(props.level.get(), 0.8).clamp(0.0, 1.0));
        let at = |k: usize| k as f32 / FRAMES as f32;
        animate(&needle, c, motion::SLOW, motion::OUT);
        if reduce_motion() {
            breath.set(level);
            sway.set(0.0);
            warn.set(1.0);
            return;
        }
        breath.keyframes((0..=FRAMES).map(|k| Keyframe::at(at(k), level * (0.8 + 0.2 * (noise(k % FRAMES, 7) * 0.5 + 0.5)))), KeyframeTiming::new(motion::EMPHASIS * FRAMES as f32 / 2.0).easing(motion::OUT).infinite());
        sway.keyframes((0..=FRAMES).map(|k| Keyframe::at(at(k), (1.0 - c.abs()) * 6.0 * noise(k % FRAMES, 11))), KeyframeTiming::new(motion::EMPHASIS * FRAMES as f32).easing(motion::OUT).infinite());
        needle.keyframes((0..=FRAMES).map(|k| Keyframe::at(at(k), (c + 0.06 * noise(k % FRAMES, 3)).clamp(-1.0, 1.0))), KeyframeTiming::new(motion::EMPHASIS * 2.0).easing(motion::LINEAR).infinite());
        if c < 0.0 {
            warn.keyframes([Keyframe::at(0.0, 1.0), Keyframe::at(0.5, 1.0), Keyframe::at(0.5, opacity::LOW), Keyframe::at(1.0, opacity::LOW)], KeyframeTiming::new(motion::PULSE).easing(motion::LINEAR).infinite());
        } else {
            warn.stop();
        }
    });
    let axes = canvas(move || {
        let s = side();
        let c = s / 2.0;
        let diamond = |p: Painter, r: f32| p.move_to(c, c - r).line_to(c + r, c).line_to(c, c + r).line_to(c - r, c).close_path();
        let p = Painter::new().stroke_color(paint(color::border())).line_width(stroke::BORDER.0).begin_path();
        let p = diamond(diamond(p, c - stroke::BORDER.0), c / 2.0);
        p.move_to(c / 2.0, c / 2.0).line_to(s - c / 2.0, s - c / 2.0).move_to(s - c / 2.0, c / 2.0).line_to(c / 2.0, s - c / 2.0).stroke()
    })
    .absolute()
    .inset(space::S0);
    let cloud = canvas(move || {
        let (mid, c) = (side() / 2.0, corr());
        let other = (1.0 - c * c).max(0.0).sqrt();
        let p = Painter::new().fill_color(paint(color::primary())).begin_path();
        (0..POINTS)
            .fold(p, |p, k| {
                let t = k as f32 / POINTS as f32 * 2.0 * PI * 3.0;
                let l = 0.7 * t.sin() + 0.3 * noise(k, 1);
                let r = c * l + other * (0.7 * (t * 1.7).cos() + 0.3 * noise(k, 2));
                let (m, sd) = ((l + r) / 2.0, (l - r) / 2.0);
                let at = point(px(mid + sd * mid * 0.9) - stroke::BORDER, px(mid - m * mid * 0.9) - stroke::BORDER);
                p.round_rect(bounds(at, size(stroke::LINE, stroke::LINE)), stroke::BORDER)
            })
            .fill()
    })
    .absolute()
    .inset(space::S0)
    .origin_center()
    .bind_transform(TransformKind::Scale, &breath)
    .bind_transform(TransformKind::Rotate, &sway);
    let caption = move |i: usize| typeset(text(move || word(i)), text::CAPTION).text_color(color::muted_foreground);
    let scope = view()
        .relative()
        .size(move || px(side()))
        .child(axes)
        .child(cloud)
        .child(caption(0).absolute().left(space::S0).top(space::S0))
        .child(caption(1).absolute().right(space::S0).top(space::S0));
    let meter = move || {
        let w = side();
        let mark = view().absolute().top(space::S0).bottom(space::S0).left(-stroke::RING / 2.0).w(stroke::RING).rounded(radius::FULL).bg(color::primary);
        view()
            .relative()
            .w(px(w))
            .h(space::S3)
            .justify_center()
            .child(view().h(space::S1).rounded(radius::FULL).bg(move || if secondary() { color::border() } else { color::muted() }))
            .child(view().absolute().top(space::S0).bottom(space::S0).left(px(w / 2.0) - stroke::BORDER / 2.0).w(stroke::BORDER).bg(color::border))
            .child(mark.bind_transform(TransformKind::TranslateX, &needle.interpolate(&[-1.0, 1.0], &[0.0, w])))
            .into_element()
    };
    let readout = move || fill(&word(3), &[("value", &format!("{:+.2}", corr()))]);
    let name = move || {
        let apart = corr() < 0.0;
        let dot = move || view().size(space::S2).rounded(radius::FULL).bg(color::destructive).bind_opacity(&warn);
        view().flex_row().items_center().gap(space::S1_5).child(apart.then(dot)).child(caption(if apart { 4 } else { 2 })).into_element()
    };
    card(view())
        .role(AccessibilityRole::Image)
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), readout())))
        .self_start()
        .gap(space::S4)
        .p(space::S4)
        .style_when(secondary, |s| s.border_color(AdaptiveColor::TRANSPARENT).bg(color::muted).shadow_none())
        .child(scope)
        .child(view().gap(space::S1).child(dynamic(name)).child(typeset(text(readout), text::LABEL).tabular_nums().text_color(color::foreground)).child(dynamic(meter)))
}
