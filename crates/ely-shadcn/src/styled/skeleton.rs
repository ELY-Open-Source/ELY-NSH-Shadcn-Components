//! 0079 Skeleton: hatched placeholder blocks that breathe one after another while content loads (reference image 7 SECTORHEATMAP SEMI hatch, image 1 dot grid).

use nsh_core::prelude::*;

use crate::{
    tokens::{color, motion, radius, space, stroke},
};

/// The shape of a [`Skeleton`]; `lines` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SkeletonVariant {
    /// Lines of text, the last one short.
    #[default]
    Lines,
    /// A media block over two lines, a card.
    Card,
    /// A round avatar beside two lines, a list row.
    Row,
}

/// The props of [`Skeleton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SkeletonProps {
    /// What screen readers hear while it stands in.
    pub label: Prop<SharedString>,
    /// How many lines the lines shape has.
    #[prop(default = 3)]
    pub lines: Prop<u32>,
    /// The shape.
    #[prop(default)]
    pub variant: Prop<SkeletonVariant>,
}

/// A placeholder; each block breathes over `PULSE`, started `PULSE / 8` after the one before.
#[component]
pub fn Skeleton(props: SkeletonProps) -> impl IntoElement {
    let block = move |order: usize, w: Option<f32>, h: Points, round: bool| {
        let breath = animated_value(0.6);
        if !reduce_motion() {
            breath.keyframes([Keyframe::new(1.0), Keyframe::new(0.45), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).delay(motion::PULSE * order as f32 / 8.0).infinite());
        }
        let b = view().h(h).rounded(if round { radius::PILL } else { radius::KEY }).bg(color::muted).border(stroke::HAIRLINE).border_color(color::border).bind_opacity(&breath);
        match w {
            Some(share) => b.w(relative(share)),
            None => b.w(h),
        }
    };
    let line = space::S3;
    let body = dynamic(move || match props.variant.get() {
        SkeletonVariant::Lines => {
            let n = props.lines.get().max(1) as usize;
            view().gap(space::S2).children((0..n).map(|i| block(i, Some(if i + 1 == n && n > 1 { 0.6 } else { 1.0 }), line, false)).collect::<Vec<_>>()).into_element()
        }
        SkeletonVariant::Card => view()
            .gap(space::S2)
            .child(block(0, Some(1.0), space::S9 * 2.0, false))
            .child(block(1, Some(0.8), line, false))
            .child(block(2, Some(0.5), line, false))
            .into_element(),
        SkeletonVariant::Row => view()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .child(block(0, None, space::S7, true))
            .child(view().flex_grow(1.0).gap(space::S2).child(block(1, Some(0.7), line, false)).child(block(2, Some(0.4), line, false)))
            .into_element(),
    });
    view().accessible(true).label(props.label).w_full().child(body)
}
