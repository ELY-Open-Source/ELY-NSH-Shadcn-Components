//! 0086 Counter: a tally in boxed digit cells; a changed digit rolls in its cell and the cell frame flashes vermilion (reference image 4 LCD counters, image 7 order book cells).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{text::typeset, text_field::caption},
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of a [`Counter`]; `cells` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CounterVariant {
    /// Card cells framed in hairline ink.
    #[default]
    Cells,
    /// Ink cells with bone digits, an LCD.
    Ink,
}

/// The props of [`Counter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CounterProps {
    /// What it counts, above the cells; screen readers hear it with the count.
    pub label: Prop<SharedString>,
    /// The count; above what the cells hold it shows all nines.
    #[prop(default)]
    pub value: Prop<u32>,
    /// How many digit cells.
    #[prop(default = 4)]
    pub places: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CounterVariant>,
    /// The digit type: 28, 20 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The digit type at `size`.
fn face(size: Size) -> TypeStyle {
    match size {
        Size::Small => TypeStyle { upper: false, ..text::LEAD },
        Size::Default => text::READOUT,
        Size::Large => TypeStyle { font: text::READOUT.font, ..text::READOUT_XL },
    }
}

/// A counter; a changed digit rolls over `SLOW` and its frame flashes over `EMPHASIS`.
#[component]
pub fn Counter(props: CounterProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let ink = move || variant.get() == CounterVariant::Ink;
    let shown = computed(move || {
        let places = props.places.get().clamp(1, 9);
        let cap = 10u32.pow(places) - 1;
        format!("{:0w$}", props.value.get().min(cap), w = places as usize)
    });
    let cells = dynamic(move || {
        let style = face(size.get());
        let lh = style.line_height;
        let places = props.places.get().clamp(1, 9) as usize;
        view().flex_row().gap(space::S1).children(
            (0..places)
                .map(|i| {
                    let digit = move || shown.with(|s| s.chars().nth(i).and_then(|c| c.to_digit(10)).unwrap_or(0)) as f32;
                    let (roll, flash, last) = (animated_value(digit()), animated_value(0.0), signal(digit()));
                    effect(move || {
                        let d = digit();
                        if last.get_untracked() != d {
                            last.set(d);
                            animate(&roll, d, motion::SLOW, motion::OUT);
                            flash.set(1.0);
                            animate(&flash, 0.0, motion::EMPHASIS, motion::OUT);
                        }
                    });
                    view()
                        .relative()
                        .h(lh)
                        .px(space::S1)
                        .rounded(radius::KEY)
                        .border(stroke::HAIRLINE)
                        .border_color(move || if ink() { color::inverse_line() } else { color::foreground() })
                        .bg(move || if ink() { color::inverse() } else { color::card() })
                        .overflow_hidden()
                        .child(view().bind_transform(TransformKind::TranslateY, &roll.interpolate(&[0.0, 9.0], &[0.0, -9.0 * lh.0])).children((0..10).map(|d| typeset(text(d.to_string()), style).h(lh).text_color(move || if ink() { color::inverse_accent() } else { color::foreground() })).collect::<Vec<_>>()))
                        .child(view().absolute().left(space::S0).right(space::S0).top(space::S0).bottom(space::S0).rounded(radius::KEY).border(stroke::BORDER).border_color(color::accent).bind_opacity(&flash))
                })
                .collect::<Vec<_>>(),
        )
    });
    view()
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), props.value.get())))
        .gap(space::S1)
        .items_start()
        .child(caption(text(props.label).number_of_lines(1)))
        .child(cells)
}
