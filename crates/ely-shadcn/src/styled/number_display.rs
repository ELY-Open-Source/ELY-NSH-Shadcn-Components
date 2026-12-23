//! 0070 NumberDisplay: a number whose digits roll like an odometer when it changes, with its label and unit; the delta look signs it and colors it by direction (reference image 3 72% readouts, image 7 price ticks).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
        text_field::caption,
    },
    tokens::{TypeStyle, color, motion, space, text},
};

/// The look of a [`NumberDisplay`]; `plain` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NumberDisplayVariant {
    /// The number in ink.
    #[default]
    Plain,
    /// Signed, with an arrow, in the signal color when it rises and the destructive color when it falls (image 7 ticks).
    Delta,
}

/// The props of [`NumberDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberDisplayProps {
    /// The number.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Digits after the point.
    #[prop(default)]
    pub decimals: Prop<u32>,
    /// The caption above it; empty shows none.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The unit after it; empty shows none.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NumberDisplayVariant>,
    /// The type: 28, 20 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The type at `size`.
fn face(size: Size) -> TypeStyle {
    match size {
        Size::Small => text::LEAD,
        Size::Default => text::READOUT,
        Size::Large => text::READOUT_XL,
    }
}

/// A changed digit rolls to its new place over `SLOW`; screen readers hear the whole number and unit.
#[component]
pub fn NumberDisplay(props: NumberDisplayProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let delta = move || variant.get() == NumberDisplayVariant::Delta;
    let shown = computed(move || {
        let (v, d) = (props.value.get(), props.decimals.get() as usize);
        if delta() { format!("{v:+.d$}") } else { format!("{v:.d$}") }
    });
    let tone = move || {
        let v = props.value.get();
        if !delta() || v == 0.0 { color::foreground() } else if v > 0.0 { color::signal() } else { color::destructive() }
    };
    let glyph = move |from_right: usize| shown.with(|s| s.chars().rev().nth(from_right).unwrap_or(' '));
    let digits = dynamic(move || {
        let style = face(size.get());
        let lh = style.line_height;
        let cell = move |slot: ReadSignal<(usize, bool)>, _: ReadSignal<usize>| {
            let (from_right, digit) = slot.get_untracked();
            if !digit {
                return typeset(text(move || SharedString::from(glyph(from_right).to_string())), style).text_color(tone).into_element();
            }
            let place = move || glyph(from_right).to_digit(10).unwrap_or(0) as f32;
            let roll = animated_value(place());
            effect(move || animate(&roll, place(), motion::SLOW, motion::OUT));
            view()
                .h(lh)
                .overflow_hidden()
                .child(
                    view()
                        .bind_transform(TransformKind::TranslateY, &roll.interpolate(&[0.0, 9.0], &[0.0, -9.0 * lh.0]))
                        .children((0..10).map(|d| typeset(text(d.to_string()), style).h(lh).text_color(tone)).collect::<Vec<_>>()),
                )
                .into_element()
        };
        view()
            .flex_row()
            .items_center()
            .accessibility_elements_hidden(true)
            .child(each(move || shown.with(|s| s.chars().rev().enumerate().map(|(i, c)| (i, c.is_ascii_digit())).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>()), |slot: &(usize, bool)| *slot, cell))
    });
    let arrow = dynamic(move || {
        (delta() && props.value.get() != 0.0).then(|| {
            let up = props.value.get() > 0.0;
            icon().glyph(IconGlyph::Play).size(if size.get() == Size::Large { Size::Default } else { Size::Small }).rotate(Radians(if up { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 })).text_color(tone)
        })
    });
    view()
        .gap(space::S1)
        .accessible(true)
        .label(move || SharedString::from(format!("{} {} {}", props.label.get(), shown.get(), props.unit.get()).trim().to_string()))
        .child(dynamic(move || (!props.label.with(|l| l.is_empty())).then(|| caption(text(props.label).number_of_lines(1)))))
        .child(
            view()
                .flex_row()
                .items_end()
                .gap(space::S2)
                .child(view().flex_row().items_center().gap(space::S1).child(arrow).child(digits))
                .child(typeset(text(props.unit), text::LABEL).text_color(color::muted_foreground).pb(space::S1)),
        )
}
