//! 0079 Skeleton: quiet shapes that keep the place of content while it loads.

use nsh_core::prelude::*;

use crate::tokens::{color, motion, opacity, radius, space};

/// The shape of a [`Skeleton`]; `lines` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SkeletonVariant {
    /// Lines of text, the last one short.
    #[default]
    Lines,
    /// An image over two lines.
    Card,
    /// A round picture beside two lines.
    Row,
}

/// The props of [`Skeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonProps {
    /// What screen readers say while it stands in: what is loading.
    pub label: Prop<SharedString>,
    /// How many lines the lines shape has, 1 to 100.
    #[prop(default = 3)]
    pub lines: Prop<u32>,
    /// The shape.
    #[prop(default)]
    pub variant: Prop<SkeletonVariant>,
}

/// The most lines of the lines shape: more than a screen has.
const LINES: u32 = 100;

/// A bar of text, `share` of the width long.
fn line(share: f32) -> View {
    view().w(relative(share)).h(space::S4).rounded(radius::MD).bg(color::accent)
}

/// A placeholder as wide as its parent; all of it pulses together over `PULSE`, and not while motion is reduced.
#[component]
pub fn Skeleton(props: SkeletonProps) -> impl IntoElement {
    let pulse = animated_value(1.0);
    effect(move || {
        if reduce_motion() {
            pulse.set(1.0);
        } else {
            pulse.keyframes([Keyframe::new(1.0), Keyframe::new(opacity::DISABLED), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        }
    });
    let shape = dynamic(move || match props.variant.get() {
        SkeletonVariant::Lines => {
            let count = props.lines.get().clamp(1, LINES);
            view().gap(space::S2).children((1..=count).map(|n| line(if n == count && n > 1 { 0.6 } else { 1.0 })).collect::<Vec<_>>())
        }
        SkeletonVariant::Card => view()
            .gap(space::S3)
            .child(view().h(space::S16 * 2.0).rounded(radius::XL).bg(color::accent))
            .child(view().gap(space::S2).child(line(0.8)).child(line(0.5))),
        SkeletonVariant::Row => view()
            .flex_row()
            .items_center()
            .gap(space::S4)
            .child(view().size(space::S12).flex_shrink(0.0).rounded(radius::FULL).bg(color::accent))
            .child(view().flex_1().gap(space::S2).child(line(0.7)).child(line(0.5))),
    });
    view()
        .accessible(true)
        .accessibility_state(AccessibilityState { busy: true, ..AccessibilityState::default() })
        .label(props.label)
        .w_full()
        .bind_opacity(&pulse)
        .child(shape)
}
