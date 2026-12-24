//! 0328 SignalBars: the strength of a link in stepped bars, in words while there is none.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::spring,
    styled::{
        look::says,
        text::{fill, typeset},
    },
    tokens::{color, motion, radius, space, text},
};

/// The look of a [`SignalBars`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SignalBarsVariant {
    /// Bars in the primary color.
    #[default]
    Default,
    /// Bars colored by strength: the error color up to a quarter, the warning color up to a half, green above.
    Status,
}

/// The props of [`SignalBars`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SignalBarsProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// How many bars are lit.
    #[prop(default)]
    pub value: Prop<u32>,
    /// How many bars it has, 3 to 8.
    #[prop(default = 5)]
    pub total: Prop<u32>,
    /// The words beside the bars while none is lit, then what screen readers say after the label: `{bars}` of `{total}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SignalBarsVariant>,
    /// The tallest bar: 16, 24 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The shares of the bars up to which a link is weak, and fair.
const WEAK: f32 = 0.25;
const FAIR: f32 = 0.5;

/// The height of the tallest bar at `size`, the width of a bar and the gap between two.
fn shape(size: Size) -> (Points, Points, Points) {
    match size {
        Size::Small => (space::S4, space::S0_5 + space::S0_5 / 2.0, space::S0_5),
        Size::Default => (space::S6, space::S1, space::S0_5 + space::S0_5 / 2.0),
        Size::Large => (space::S8, space::S1_5, space::S1),
    }
}

/// Bars grow in as they are gained and shrink as they are lost; screen readers hear the label and the number of bars.
#[component]
pub fn SignalBars(props: SignalBarsProps) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let total = move || props.total.get().clamp(3, 8);
    let lit = move || props.value.get().min(total());
    let tone = move || match (props.variant.get(), lit() as f32 / total() as f32) {
        (SignalBarsVariant::Default, _) => color::primary(),
        (_, share) if share <= WEAK => color::destructive(),
        (_, share) if share <= FAIR => color::warning(),
        _ => color::success(),
    };
    let row = dynamic(move || {
        let (count, (tall, wide, gap)) = (total(), shape(props.size.get()));
        let bar = move |i: u32| {
            let on = move || if i < lit() { 1.0 } else { 0.0 };
            let grown = animated_value(untracked(on));
            effect(move || spring(&grown, on(), motion::SNAP));
            view()
                .w(wide)
                .h(tall * ((i + 1) as f32 / count as f32))
                .rounded(radius::FULL)
                .overflow_hidden()
                .bg(color::input)
                .child(view().size_full().rounded(radius::FULL).bg(tone).origin_bottom().bind_transform(TransformKind::ScaleY, &grown))
        };
        view().flex_row().flex_shrink_0().items_end().h(tall).gap(gap).children((0..count).map(bar))
    });
    let spoken = move || fill(&word(1), &[("bars", &lit().to_string()), ("total", &total().to_string())]);
    let none = dynamic(move || (lit() == 0 && !word(0).is_empty()).then(|| typeset(text(move || word(0)).number_of_lines(1), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground)));
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), spoken()).trim().to_string()))
        .flex_row()
        .items_center()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .gap(space::S2)
        .child(row)
        .child(none)
}
