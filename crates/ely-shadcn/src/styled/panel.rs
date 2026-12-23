//! 0108 Panel: a titled instrument panel, a header strip with a bezelled status LED, the title, vent slots and a meta readout over its body (reference image 7 chart panels, image 2 module headers).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Panel`]; `ruled` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PanelVariant {
    /// Card face in a hairline frame, a rule under the header.
    #[default]
    Ruled,
    /// An ink header strip with bone type over a card body.
    Ink,
    /// Muted face, no frame, for panels inside panels.
    Inset,
}

/// The props of [`Panel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PanelProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// The readout at the header's right; empty shows none.
    #[prop(default)]
    pub meta: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PanelVariant>,
    /// The body.
    pub children: Prop<Children>,
}

/// Vent slots cut into the header beside the title.
const VENTS: usize = 3;

/// A panel; the header rule draws across over `SLOW` and the LED breathes over `PULSE`.
#[component]
pub fn Panel(props: PanelProps) -> impl IntoElement {
    let variant = props.variant;
    let ink = move || variant.get() == PanelVariant::Ink;
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let (rule, led) = (animated_value(if reduce_motion() { 1.0 } else { 0.0 }), animated_value(1.0));
    animate(&rule, 1.0, motion::SLOW, motion::OUT);
    if !reduce_motion() {
        led.keyframes([Keyframe::new(1.0), Keyframe::new(0.35), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
    }
    let tone = move || if ink() { color::inverse_foreground() } else { color::foreground() };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .rounded(radius::MICRO)
        .border(move || if variant.get() == PanelVariant::Inset { space::S0 } else { stroke::HAIRLINE })
        .border_color(color::foreground)
        .bg(move || if variant.get() == PanelVariant::Inset { color::muted() } else { color::card() })
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .h(size::PANEL_HEADER)
                .px(space::S3)
                .bg(move || if ink() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
                .child(
                    view()
                        .size(space::S3)
                        .items_center()
                        .justify_center()
                        .rounded(radius::PILL)
                        .border(stroke::HAIRLINE)
                        .border_color(tone)
                        .child(view().size(space::S2 - stroke::BORDER).rounded(radius::PILL).bg(move || if ink() { color::inverse_accent() } else { color::accent() }).bind_opacity(&led)),
                )
                .child(typeset(text(props.title).number_of_lines(1), text::LABEL).uppercase().flex_grow(1.0).text_color(tone))
                .child(
                    canvas(move || {
                        let mut p = Painter::new().fill_color(paint(color::muted_foreground()));
                        for i in 0..VENTS {
                            p = p.fill_rect(i as f32 * (stroke::HAIRLINE.0 + stroke::BORDER.0), 0.0, stroke::HAIRLINE.0, space::S3.0);
                        }
                        p
                    })
                    .w(px(VENTS as f32 * (stroke::HAIRLINE.0 + stroke::BORDER.0)))
                    .h(space::S3),
                )
                .child(dynamic(move || (!props.meta.with(|m| m.is_empty())).then(|| typeset(text(props.meta), text::MICRO).text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() })))),
        )
        .child(view().w_full().h(stroke::HAIRLINE).bg(color::foreground).origin_left().bind_transform(TransformKind::ScaleX, &rule))
        .child(view().p(space::S3).gap(space::S2).child(props.children))
}
