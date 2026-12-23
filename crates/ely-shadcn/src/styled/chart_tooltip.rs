//! 0230 ChartTooltip: a ruled card of one row's values on a leader line, as a drawing's callout (reference image 6 callout leader, image 7 readout).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    styled::{
        line_chart::{ink, reading},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`ChartTooltip`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChartTooltipVariant {
    /// A card framed in ink.
    #[default]
    Card,
    /// An ink panel with bone text.
    Inverse,
}

/// The props of [`ChartTooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartTooltipProps {
    /// The heading: the row it reads.
    pub title: Prop<SharedString>,
    /// The series names.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// Each series' value.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// The unit after each value.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChartTooltipVariant>,
}

/// A chart tooltip: the card rises in over `BASE`, its rows following one after another; the leader runs down to a square anchor.
#[component]
pub fn ChartTooltip(props: ChartTooltipProps) -> impl IntoElement {
    let rise = animated_value(1.0);
    effect(move || {
        props.title.with(|_| ());
        if !reduce_motion() {
            rise.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
    });
    let inverse = move || props.variant.get() == ChartTooltipVariant::Inverse;
    let ink_text = move || if inverse() { color::inverse_foreground() } else { color::foreground() };
    let muted = move || if inverse() { color::inverse_line() } else { color::muted_foreground() };
    let lines = dynamic(move || {
        view().gap(space::S1).children((0..props.rows.with(Vec::len)).map(|i| {
            let shown = animated_value(1.0);
            if !reduce_motion() {
                shown.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST / 2.0 * (i + 1) as f32).easing(motion::OUT));
            }
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .bind_opacity(&shown)
                .bind_transform(TransformKind::TranslateX, &shown.interpolate(&[0.0, 1.0], &[-space::S2.0, 0.0]))
                .child(view().size(space::S2).rounded(radius::NONE).bg(ink(i)))
                .child(typeset(text(move || props.rows.with(|r| r.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().flex_1().text_color(muted))
                .child(typeset(text(move || reading(props.values.with(|v| v.get(i).copied().unwrap_or(f64::NAN)), &props.unit.get())), text::LABEL).text_color(ink_text))
        }))
    });
    view()
        .role(AccessibilityRole::Summary)
        .label(props.title)
        .items_center()
        .self_start()
        .bind_opacity(&rise)
        .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0]))
        .child(
            view()
                .min_w(space::S9 * 2.5)
                .gap(space::S2)
                .p(space::S2)
                .rounded(radius::NONE)
                .border(stroke::BORDER)
                .border_color(move || if inverse() { color::inverse() } else { color::foreground() })
                .bg(move || if inverse() { color::inverse() } else { color::popover() })
                .child(typeset(text(props.title), text::LABEL).uppercase().pb(space::S1).border_b(stroke::HAIRLINE).border_color(muted).text_color(ink_text))
                .child(lines),
        )
        .child(view().w(stroke::HAIRLINE).h(space::S4).bg(color::foreground))
        .child(view().size(space::S2).rounded(radius::NONE).border(stroke::BORDER).border_color(color::accent).bg(color::card))
}
