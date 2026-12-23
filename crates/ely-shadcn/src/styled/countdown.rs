//! 0210 Countdown: days, hours, minutes and seconds left to a moment, each in a keycap (reference image 7 14:32:00, image 2 KEYCAP).

use std::time::Duration;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::text::typeset,
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of a [`Countdown`]; `segments` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CountdownVariant {
    /// Four keycaps with blinking colons.
    #[default]
    Segments,
    /// One line of numbers and units.
    Inline,
}

/// The props of [`Countdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CountdownProps {
    /// The caption above it.
    pub label: Prop<SharedString>,
    /// The moment it counts to, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub target: Prop<f64>,
    /// The four unit names: days, hours, minutes, seconds.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Shown once the moment has come.
    #[prop(default)]
    pub done: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CountdownVariant>,
    /// The numbers' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Seconds in each unit, days first.
const UNITS: [i64; 4] = [86_400, 3600, 60, 1];

/// The numbers' type at `size`.
fn numbers(size: Size) -> TypeStyle {
    match size {
        Size::Small => text::TITLE,
        Size::Default => text::READOUT,
        Size::Large => text::READOUT_XL,
    }
}

/// A countdown: a changed number rolls down into its key; the colons blink each second; the last minute lights the seconds vermilion.
#[component]
pub fn Countdown(props: CountdownProps) -> impl IntoElement {
    let now = signal(nsh_core::time::unix_ms());
    set_interval(Duration::from_millis(motion::TICK as u64), move || now.set(nsh_core::time::unix_ms()));
    let left = computed(move || ((props.target.get() - now.get()) / 1000.0).ceil().max(0.0) as i64);
    let over = computed(move || left.get() == 0 && props.target.get() > 0.0);
    let part = move |i: usize| computed(move || if i == 0 { left.get() / UNITS[0] } else { left.get() % UNITS[i - 1] / UNITS[i] });
    let unit = move |i: usize| props.units.with(|u| u.get(i).cloned().unwrap_or_default());
    let hot = move || left.get() < 60;
    let blink = animated_value(1.0);
    if !reduce_motion() {
        blink.keyframes([Keyframe::new(1.0), Keyframe::new(1.0), Keyframe::new(0.2)], KeyframeTiming::new(motion::TICK).infinite());
    }
    let number = move |i: usize, style: TypeStyle| {
        let value = part(i);
        let roll = animated_value(0.0);
        effect(move || {
            value.with(|_| ());
            if !reduce_motion() {
                roll.keyframes([Keyframe::new(-space::S3.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
        });
        typeset(text(move || format!("{:02}", value.get())), style)
            .bind_transform(TransformKind::TranslateY, &roll)
            .bind_opacity(&roll.interpolate(&[-space::S3.0, 0.0], &[0.0, 1.0]))
            .text_color(move || if i == 3 && hot() { color::accent() } else { color::foreground() })
    };
    let stamp = animated_value(1.0);
    effect(move || {
        if over.get() && !reduce_motion() {
            stamp.keyframes([Keyframe::new(1.6), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
    });
    let body = dynamic(move || {
        let style = numbers(props.size.get());
        if over.get() {
            return typeset(text(props.done), text::TITLE).uppercase().self_start().px(space::S2).rounded(radius::KEY).border(stroke::BORDER).border_color(color::accent).text_color(color::accent).bind_transform(TransformKind::Scale, &stamp).into_element();
        }
        if props.variant.get() == CountdownVariant::Inline {
            return view()
                .flex_row()
                .items_end()
                .gap(space::S2)
                .children((0..4).map(|i| view().flex_row().items_end().gap(space::S1).child(number(i, style)).child(typeset(text(move || unit(i)), text::MICRO).uppercase().pb(space::S1).text_color(color::muted_foreground))))
                .into_element();
        }
        view()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .children((0..4).map(|i| {
                let key = view()
                    .items_center()
                    .gap(space::S1)
                    .px(space::S2)
                    .py(space::S1)
                    .overflow_hidden()
                    .rounded(radius::KEY)
                    .border(stroke::BORDER)
                    .border_color(move || if i == 3 && hot() { color::accent() } else { color::foreground() })
                    .bg(color::card)
                    .child(number(i, style))
                    .child(typeset(text(move || unit(i)), text::MICRO).uppercase().text_color(color::muted_foreground));
                let colon = (i < 3).then(|| typeset(text(":"), style).text_color(color::muted_foreground).bind_opacity(&blink));
                view().flex_row().items_center().gap(space::S1).child(key).children(colon)
            }))
            .into_element()
    });
    view()
        .role(AccessibilityRole::Timer)
        .label(props.label)
        .gap(space::S2)
        .child(typeset(text(props.label), text::LABEL).uppercase().text_color(color::muted_foreground))
        .child(body)
}
