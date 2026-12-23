//! 0072 MonoReadout: a live reading in the mono face, right-aligned in a window that keeps its width as the digits roll.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        number_display::{around, figure, fitted, rolling, unit_after},
        text::resized,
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
    /// How many digits the window keeps room for, points aside, at most 20; a longer reading widens it.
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

/// The most digits a window keeps room for.
const PLACES: u32 = 20;

/// A readout that shrinks where there is less room than its window takes; screen readers hear the label, reading and unit.
#[component]
pub fn MonoReadout(props: MonoReadoutProps) -> impl IntoElement {
    let outline = move || props.variant.get() == MonoReadoutVariant::Outline;
    let style = move || face(props.size.get());
    let points = move || props.value.with(|v| v.chars().filter(|c| matches!(c, '.' | ':')).count());
    let held = computed(move || props.places.get().min(PLACES) as usize + points());
    let digits = view()
        .items_end()
        .child(rolling(move || props.value.get().to_string(), style, |_| color::foreground(), |digit| digit))
        // Unseen zeros, each as wide as a digit, keep the window's width.
        .child(dynamic(move || view().flex_row().h(space::S0).invisible().children((0..held.get()).map(|_| resized(text("0"), style)).collect::<Vec<_>>())));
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
                .child(fitted(digits))
                .child(unit_after(props.unit)),
        )
}
