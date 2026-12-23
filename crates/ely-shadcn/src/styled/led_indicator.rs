//! 0085 LedIndicator: a panel LED in a hairline bezel with its legend; it lights with a bloom ring that spreads once (reference image 2 status LEDs, image 4 PWR / CLIP lamps).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The lamp color of a [`LedIndicator`]; `accent` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LedIndicatorVariant {
    /// Vermilion lamp (image 4 CLIP).
    #[default]
    Accent,
    /// Signal-green lamp (image 2 READY).
    Signal,
    /// Ink lamp, for a mark that must not read as an alarm.
    Ink,
}

/// The props of [`LedIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LedIndicatorProps {
    /// The legend under the lamp, shown upper case.
    pub label: Prop<SharedString>,
    /// Lit.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// What screen readers hear after the legend while it is lit.
    #[prop(default)]
    pub on: Prop<SharedString>,
    /// What screen readers hear after the legend while it is dark.
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// The lamp color.
    #[prop(default)]
    pub variant: Prop<LedIndicatorVariant>,
    /// The lamp: 12, 8 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The lamp side at `size`.
fn lamp(size: Size) -> Points {
    match size {
        Size::Small => space::S2,
        Size::Default => space::S3,
        Size::Large => space::S4,
    }
}

/// A lamp that turns on over `FAST`, its bloom ring spreading over `SLOW`.
#[component]
pub fn LedIndicator(props: LedIndicatorProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let glow = animated_value(if props.lit.get_untracked() { 1.0 } else { 0.0 });
    let bloom = animated_value(0.0);
    effect(move || {
        let on = props.lit.get();
        animate(&glow, if on { 1.0 } else { 0.0 }, motion::FAST, motion::OUT);
        if on && !reduce_motion() {
            bloom.set(0.0);
            bloom.timing(1.0, motion::SLOW, motion::OUT);
        }
    });
    let tone = move || match variant.get() {
        LedIndicatorVariant::Accent => color::accent(),
        LedIndicatorVariant::Signal => color::signal(),
        LedIndicatorVariant::Ink => color::foreground(),
    };
    let side = move || lamp(size.get());
    view()
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), if props.lit.get() { props.on.get() } else { props.off.get() })))
        .items_center()
        .gap(space::S1)
        .child(
            view()
                .relative()
                .size(move || side() + space::S1)
                .items_center()
                .justify_center()
                .rounded(radius::PILL)
                .border(stroke::HAIRLINE)
                .border_color(color::foreground)
                .child(view().absolute().size(side).rounded(radius::PILL).border(stroke::BORDER).border_color(tone).bind_transform(TransformKind::Scale, &bloom.interpolate(&[0.0, 1.0], &[1.0, 2.2])).bind_opacity(&bloom.interpolate(&[0.0, 0.1, 1.0], &[0.0, 0.9, 0.0])))
                .child(view().size(side).rounded(radius::PILL).bg(color::led_off).child(view().size_full().rounded(radius::PILL).bg(tone).bind_opacity(&glow))),
        )
        .child(typeset(text(props.label).number_of_lines(1), text::MICRO).uppercase().text_color(color::foreground))
}
