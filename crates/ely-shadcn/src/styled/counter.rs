//! 0086 Counter: a tally of a fixed number of digits that roll as it goes up, in a row or on tiles.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::number_display::{around, figure, fitted, rolling},
    tokens::{color, opacity, radius, space},
};

/// The look of a [`Counter`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CounterVariant {
    /// The digits in a row.
    #[default]
    Default,
    /// Each digit on a quiet tile.
    Cells,
}

/// The props of [`Counter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CounterProps {
    /// What it counts, above the digits; screen readers hear it with the count.
    pub label: Prop<SharedString>,
    /// The count; one with more digits than `places` shows all nines and a plus.
    #[prop(default)]
    pub value: Prop<u32>,
    /// How many digits it shows, 1 to 9; faint zeros stand before a shorter count.
    #[prop(default = 4)]
    pub places: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CounterVariant>,
    /// The type of the digits: 18, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The most digits of a counter: every count of that many fits its type.
const PLACES: u32 = 9;

/// A tally that shrinks to the width it is given; screen readers hear the label and the whole count.
#[component]
pub fn Counter(props: CounterProps) -> impl IntoElement {
    let tiles = move || props.variant.get() == CounterVariant::Cells;
    let places = move || props.places.get().clamp(1, PLACES);
    let shown = move || {
        let (value, most) = (props.value.get(), 10_u32.pow(places()) - 1);
        let plus = if value > most { "+" } else { "" };
        format!("{:0width$}{plus}", value.min(most), width = places() as usize)
    };
    let counted = move || props.value.get().max(1).ilog10() as i32 + 1;
    let tone = move |place: i32| if place > counted() { color::muted_foreground().opacity(opacity::DISABLED) } else { color::foreground() };
    let tile = move |digit: View| digit.style_when(tiles, |s| s.px(space::S1_5).py(space::S0_5).rounded(radius::MD).bg(color::muted));
    view()
        .gap(space::S1)
        .items_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), props.value.get())))
        .child(around(text(props.label).number_of_lines(1)))
        .child(fitted(rolling(shown, move || figure(props.size.get()), tone, tile).items_center().gap(move || if tiles() { space::S1 } else { space::S0 })))
}
