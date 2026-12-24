//! 0078 ProgressRing: how far a task is, on a ring around its value.

use std::f32::consts::{FRAC_PI_2, TAU};

use nsh_core::{canvas::LineCap, prelude::*};

use crate::{
    Size,
    motion::spring,
    styled::{
        look::says,
        number_display::around,
        progress_bar::{held, percent},
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, space, text},
};

/// The look of a [`ProgressRing`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ProgressRingVariant {
    /// A ring filled up to the value, clockwise from the top.
    #[default]
    Default,
    /// The ring cut into twelve steps, for a share of an allowance.
    Segments,
}

/// The props of [`ProgressRing`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ProgressRingProps {
    /// What fills, under the ring; screen readers name it by this.
    pub label: Prop<SharedString>,
    /// How far it is, 0 to 100.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The readout inside the ring: `{value}` is the whole percent; empty shows none.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ProgressRingVariant>,
    /// The ring: 48, 64 or 96 pt across.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The ring's side and weight and the type of its readout at `size`.
fn metrics(size: Size) -> (Points, Points, TypeStyle) {
    match size {
        Size::Small => (space::S12, space::S1, TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }),
        Size::Default => (space::S16, space::S1_5, text::LABEL),
        Size::Large => (space::S16 + space::S8, space::S2, text::H2),
    }
}

/// The steps of the segments look.
const STEPS: usize = 12;

/// The angle between two steps.
const GAP: f32 = 0.12;

/// The angle the ring starts at: the top.
const TOP: f32 = -FRAC_PI_2;

/// The share under which the ring is empty: a round end alone would read as a value.
const EMPTY: f32 = 0.002;

/// A ring; the fill springs to each new value.
#[component]
pub fn ProgressRing(props: ProgressRingProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let share = move || (held(props.value.get()) / 100.0) as f32;
    let fill = animated_value(untracked(share));
    effect(move || spring(&fill, share(), motion::GENTLE));
    let end = fill.interpolate(&[0.0, 1.0], &[TOP, TOP + TAU]);
    let begun = fill.interpolate(&[0.0, EMPTY], &[0.0, 1.0]);
    let steps: Vec<_> = (0..STEPS)
        .map(|i| {
            let (from, to) = (TOP + i as f32 * TAU / STEPS as f32 + GAP / 2.0, TOP + (i + 1) as f32 * TAU / STEPS as f32 - GAP / 2.0);
            (from, to, fill.interpolate(&[i as f32 / STEPS as f32, (i + 1) as f32 / STEPS as f32], &[from, to]))
        })
        .collect();
    let ring = canvas(move || {
        let (side, weight, _) = metrics(size.get());
        let (middle, radius) = (side.0 / 2.0, (side.0 - weight.0) / 2.0);
        let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
        let arc = |p: Painter, c: AdaptiveColor| p.stroke_color(paint(c)).begin_path();
        let p = Painter::new().line_width(weight.0);
        match variant.get() {
            ProgressRingVariant::Default => arc(arc(p, color::muted()).arc(middle, middle, radius, 0.0, TAU).stroke().line_cap(LineCap::Round).global_alpha(&begun), color::primary())
                .arc(middle, middle, radius, TOP, &end)
                .stroke(),
            ProgressRingVariant::Segments => steps.iter().fold(p, |p, (from, to, filled)| {
                arc(arc(p, color::muted()).arc(middle, middle, radius, *from, *to).stroke(), color::primary()).arc(middle, middle, radius, *from, filled).stroke()
            }),
        }
    })
    .size(move || metrics(size.get()).0);
    let readout = move || SharedString::from(props.format.with(|f| f.replace("{value}", &percent(props.value.get()).to_string())));
    nsh_base::progress()
        .value(move || percent(props.value.get()) as f32)
        .accessibility_label(move || Some(props.label.get()))
        .track_style(|s| s.hidden())
        .items_center()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .child(
            view()
                .items_center()
                .justify_center()
                .child(ring)
                .child(view().absolute().child(dynamic(move || {
                    props.format.with(|f| says(f)).then(|| typeset(text(readout).number_of_lines(1), metrics(size.get()).2).tabular_nums().text_color(color::foreground))
                }))),
        )
        .child(around(text(props.label).number_of_lines(1)).max_w(relative(1.0)))
}
