//! 0328 SignalBars: stepped bars beside an antenna mark; gained bars rise one after another, lost bars drop together, and a blinking caption reports no lock (reference image 2 status lamps, image 1 rails).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SignalBars`]; `signal` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SignalBarsVariant {
    /// Signal bars on outline slots.
    #[default]
    Signal,
    /// Ink bars on outline slots.
    Ink,
}

/// The props of [`SignalBars`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SignalBarsProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// How many bars are lit.
    #[prop(default)]
    pub value: Prop<u32>,
    /// How many bars there are, 3 to 8.
    #[prop(default = 5)]
    pub total: Prop<u32>,
    /// The no-lock caption and the spoken readout with `{bars}` and `{total}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SignalBarsVariant>,
    /// The tallest bar: 16, 24 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Signal bars; screen readers hear the label and the spoken readout.
#[component]
pub fn SignalBars(props: SignalBarsProps) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S4.0,
        Size::Default => space::S5.0 + space::S1.0,
        Size::Large => space::S6.0 + space::S2.0,
    };
    let ink = move || props.variant.get() == SignalBarsVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let total = move || props.total.get().clamp(3, 8);
    let bars = move || props.value.get().min(total());
    let blink = animated_value(1.0);
    effect(move || {
        if bars() == 0 && !reduce_motion() {
            blink.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, 0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::steps(2)).infinite());
        } else {
            blink.stop();
            blink.set(1.0);
        }
    });
    let spoken = move || word(1).replace("{bars}", &bars().to_string()).replace("{total}", &total().to_string());
    let mast = canvas(move || {
        let h = tall();
        let line = if ink() { color::foreground() } else { color::signal() };
        Painter::new()
            .stroke_color(nsh_core::prelude::color(if bars() == 0 { color::led_off() } else { line }))
            .line_width(stroke::ICON.0)
            .begin_path()
            .move_to(h * 0.25, h)
            .line_to(h * 0.25, h * 0.3)
            .move_to(0.0, 0.0)
            .line_to(h * 0.25, h * 0.3)
            .line_to(h * 0.5, 0.0)
            .stroke()
    })
    .w(move || px(tall() * 0.5))
    .h(move || px(tall()));
    let row = move || {
        let (n, h) = (total(), tall());
        view()
            .flex_row()
            .items_end()
            .gap(stroke::BORDER)
            .children((0..n).map(move |i| {
                let on = move || i < bars();
                let rise = animated_value(if untracked(on) { 0.0 } else { 1.0 });
                effect(move || {
                    let lit = on();
                    let ms = if reduce_motion() { motion::INSTANT } else { motion::BASE };
                    rise.keyframes([Keyframe::new(if lit { 0.0 } else { 1.0 })], KeyframeTiming::new(ms).easing(motion::OUT).delay(if lit && !reduce_motion() { i as f32 * motion::FAST } else { 0.0 }));
                });
                let bar_h = h * (i + 1) as f32 / n as f32;
                view()
                    .relative()
                    .w(space::S1)
                    .h(px(bar_h))
                    .overflow_hidden()
                    .rounded(radius::NONE)
                    .border(stroke::HAIRLINE)
                    .border_color(color::muted_foreground)
                    .child(view().absolute().inset(space::S0).bg(move || if ink() { color::foreground() } else { color::signal() }).bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[0.0, bar_h])))
            }))
            .into_element()
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), spoken())))
        .flex_row()
        .items_end()
        .self_start()
        .gap(space::S2)
        .child(mast)
        .child(dynamic(row))
        .child(dynamic(move || (bars() == 0).then(|| typeset(text(move || word(0)), text::MICRO).text_color(color::destructive).bind_opacity(&blink))))
}
