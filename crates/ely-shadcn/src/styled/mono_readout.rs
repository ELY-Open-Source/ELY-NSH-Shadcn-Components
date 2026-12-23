//! 0072 MonoReadout: a live reading in the mono face, right-aligned in a window that keeps its width as the digits roll.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        number_display::{around, figure, rolling},
        text::{measure, resized},
    },
    tokens::{TypeStyle, color, radius, space, stroke, text},
};

/// The look of a [`MonoReadout`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MonoReadoutVariant {
    /// A quiet fill.
    #[default]
    Default,
    /// A border over the page.
    Outline,
}

/// The props of [`MonoReadout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MonoReadoutProps {
    /// What it measures, above the window.
    pub label: Prop<SharedString>,
    /// The reading, as it should show: digits, a sign, a point.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The unit after the reading; empty shows none.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// How many digits the window has room for, points aside; a longer reading widens it.
    #[prop(default = 6)]
    pub places: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MonoReadoutVariant>,
    /// The type of the reading: 18, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The type of the reading at `size`.
fn face(size: Size) -> TypeStyle {
    TypeStyle { font: text::MONO.font, weight: text::MONO.weight, tracking: text::MONO.tracking, ..figure(size) }
}

/// As many digits as the window holds for `value`: its `places` and points, or all of a longer one.
fn window(value: &str, places: usize) -> String {
    let points = value.chars().filter(|c| matches!(c, '.' | ':')).count();
    "0".repeat(places.max(value.chars().count() - points) + points)
}

/// How much wider than its window a reading may be before it shrinks: layout rounds to device pixels.
const ROUNDING: f32 = 0.5;

/// A readout that shrinks its digits where there is less room than the window takes; screen readers hear the label, reading and unit.
#[component]
pub fn MonoReadout(props: MonoReadoutProps) -> impl IntoElement {
    let outline = move || props.variant.get() == MonoReadoutVariant::Outline;
    let style = move || face(props.size.get());
    let held = computed(move || SharedString::from(props.value.with(|v| window(v, props.places.get() as usize))));
    let room = signal(f32::INFINITY);
    let fit = computed(move || {
        let need = held.with(|digits| measure(digits, style()));
        if room.get() + ROUNDING >= need { 1.0 } else { room.get() / need }
    });
    let fitted = move || TypeStyle { size: style().size * fit.get(), line_height: style().line_height * fit.get(), ..style() };
    let digits = view()
        .relative()
        .flex_shrink(1.0)
        .min_w(space::S0)
        .overflow_hidden()
        .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0))
        // Unseen digits at full size keep the window's width.
        .child(resized(text(held), style).whitespace_nowrap().invisible())
        .child(
            view()
                .absolute()
                .top(space::S0)
                .bottom(space::S0)
                .right(space::S0)
                .justify_center()
                .child(rolling(move || props.value.get().to_string(), fitted, |_| color::foreground(), |digit| digit)),
        );
    view()
        .gap(space::S1_5)
        .items_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .accessible(true)
        .label(move || SharedString::from(format!("{} {} {}", props.label.get(), props.value.get(), props.unit.get()).trim().to_string()))
        .child(around(text(props.label).number_of_lines(1)))
        .child(
            view()
                .flex_row()
                .items_baseline()
                .max_w(relative(1.0))
                .gap(space::S1_5)
                .px(space::S3)
                .py(space::S1)
                .rounded(radius::MD)
                .border(stroke::BORDER)
                .border_color(move || if outline() { color::border() } else { AdaptiveColor::TRANSPARENT })
                .bg(move || if outline() { AdaptiveColor::TRANSPARENT } else { color::muted() })
                .accessibility_elements_hidden(true)
                .child(digits)
                .child(dynamic(move || (!props.unit.with(|u| u.is_empty())).then(|| around(text(props.unit).number_of_lines(1)).flex_shrink(0.0)))),
        )
}
