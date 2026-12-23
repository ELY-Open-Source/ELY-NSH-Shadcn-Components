//! 0075 StatusDot: a lamp and a state word; online sends out a sonar ring, busy blinks a square, idle is half lit, offline is an empty ring (reference image 2 status LEDs, image 6 agent states).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The state a [`StatusDot`] shows; `online` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StatusDotVariant {
    /// Signal-green lamp with a ring that spreads and fades.
    #[default]
    Online,
    /// Lamp lit on its lower half.
    Idle,
    /// Vermilion square that blinks.
    Busy,
    /// Hairline ring, nothing lit.
    Offline,
}

/// The props of [`StatusDot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusDotProps {
    /// The state word, shown upper case; screen readers hear it.
    pub label: Prop<SharedString>,
    /// The state.
    #[prop(default)]
    pub variant: Prop<StatusDotVariant>,
    /// The lamp: 8, 6 or 12 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The lamp side at `size`.
fn lamp(size: Size) -> Points {
    match size {
        Size::Small => space::S1 + space::S1 / 2.0,
        Size::Default => space::S2,
        Size::Large => space::S3,
    }
}

/// A status lamp; its loop runs over `PULSE` until motion is reduced.
#[component]
pub fn StatusDot(props: StatusDotProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let beat = animated_value(0.0);
    effect(move || {
        let looping = matches!(variant.get(), StatusDotVariant::Online | StatusDotVariant::Busy);
        if looping && !reduce_motion() {
            beat.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            beat.set(0.0);
        }
    });
    let side = move || lamp(size.get());
    let body = dynamic(move || match variant.get() {
        StatusDotVariant::Online => view()
            .relative()
            .size(side)
            .child(view().absolute().size(side).rounded(radius::PILL).border(stroke::HAIRLINE).border_color(color::signal).bind_transform(TransformKind::Scale, &beat.interpolate(&[0.0, 1.0], &[1.0, 2.6])).bind_opacity(&beat.interpolate(&[0.0, 1.0], &[0.8, 0.0])))
            .child(view().size(side).rounded(radius::PILL).bg(color::signal))
            .into_element(),
        StatusDotVariant::Idle => view()
            .size(side)
            .rounded(radius::PILL)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .overflow_hidden()
            .justify_end()
            .child(view().w_full().h(move || side() / 2.0).bg(color::muted_foreground))
            .into_element(),
        StatusDotVariant::Busy => view().size(side).bg(color::accent).bind_opacity(&beat.interpolate(&[0.0, 0.5, 0.5, 1.0], &[1.0, 1.0, 0.2, 0.2])).into_element(),
        StatusDotVariant::Offline => view().size(side).rounded(radius::PILL).border(stroke::HAIRLINE).border_color(color::muted_foreground).into_element(),
    });
    view()
        .accessible(true)
        .label(props.label)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(body)
        .child(typeset(text(props.label).number_of_lines(1), text::LABEL).text_color(move || if variant.get() == StatusDotVariant::Offline { color::muted_foreground() } else { color::foreground() }))
}
