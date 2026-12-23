//! 0085 LedIndicator: a lamp over its legend for the front of a device, with a soft glow while it is on.

use nsh_core::prelude::*;

use crate::{
    Size,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The color of a [`LedIndicator`] while it is on; `success` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LedIndicatorVariant {
    /// Green, for what runs as it should.
    #[default]
    Success,
    /// The primary color, for what is neither good nor bad.
    Primary,
    /// Red, for a fault.
    Destructive,
}

/// The props of [`LedIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LedIndicatorProps {
    /// The legend under the lamp.
    pub label: Prop<SharedString>,
    /// The lamp is on.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// What screen readers say after the legend while it is on.
    #[prop(default)]
    pub on: Prop<SharedString>,
    /// What screen readers say after the legend while it is off.
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// The color while it is on.
    #[prop(default)]
    pub variant: Prop<LedIndicatorVariant>,
    /// The lamp: 8, 12 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The lamp's side at `size`.
fn lamp(size: Size) -> Points {
    match size {
        Size::Small => space::S2,
        Size::Default => space::S3,
        Size::Large => space::S4,
    }
}

/// Where the glow has faded out: the circle its corners round off.
const FADED: f32 = 0.7;

/// A lamp, hollow while off, that lights up over `FAST`; its legend is brighter while it is on.
#[component]
pub fn LedIndicator(props: LedIndicatorProps) -> impl IntoElement {
    let lit = props.lit;
    let light = animated_value(if lit.get_untracked() { 1.0 } else { 0.0 });
    effect(move || animate(&light, if lit.get() { 1.0 } else { 0.0 }, motion::FAST, motion::STANDARD));
    let tone = move || match props.variant.get() {
        LedIndicatorVariant::Success => color::success(),
        LedIndicatorVariant::Primary => color::primary(),
        LedIndicatorVariant::Destructive => color::destructive(),
    };
    let side = move || lamp(props.size.get());
    let glow = view()
        .absolute()
        .inset(move || -side() / 2.0)
        .rounded(radius::FULL)
        .bg_radial()
        .gradient_from(move || tone().opacity(opacity::RING))
        .gradient_to(move || tone().opacity(0.0))
        .gradient_to_position(percentage(FADED))
        .bind_opacity(&light);
    let body = view()
        .size(side)
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(color::input)
        .bg(color::muted)
        .child(view().absolute().inset(-stroke::BORDER).rounded(radius::FULL).bg(tone).bind_opacity(&light));
    let legend = typeset(text(props.label).number_of_lines(1), text::CAPTION).max_w(relative(1.0)).text_color(move || if lit.get() { color::foreground() } else { color::muted_foreground() });
    view()
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), if lit.get() { props.on.get() } else { props.off.get() }).trim().to_string()))
        .items_center()
        .gap(space::S2)
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .child(view().relative().child(glow).child(body))
        .child(state_transition(legend))
}
