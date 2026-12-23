//! 0076 Spinner: work under way as eight blocks lit in turn around a square, four bars rising in turn, or a scanning row of dots (reference image 2 HOLDBUTTON PROGRESSIVE SEGMENTS, image 1 dot grid).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    tokens::{color, dot, motion, radius, space, stroke},
};

/// The look of a [`Spinner`]; `blocks` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpinnerVariant {
    /// Eight blocks around a square, lit one after another clockwise.
    #[default]
    Blocks,
    /// Four bars rising one after another, a level meter.
    Bars,
    /// Five dots scanning left to right (image 1 dot grid).
    Dots,
}

/// The props of [`Spinner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpinnerProps {
    /// What screen readers hear while it runs.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SpinnerVariant>,
    /// The side: 16, 12 or 24 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The block side at `size`; three blocks and two gaps make the spinner.
fn cell(size: Size) -> Points {
    match size {
        Size::Small => space::S1,
        Size::Default => space::S1 + stroke::BORDER / 2.0,
        Size::Large => space::S2,
    }
}

/// Grid slots of the eight blocks, clockwise from the top left.
const RING: [(usize, usize); 8] = [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2), (2, 1), (2, 0), (1, 0)];

/// A spinner; each part runs `PULSE` long, started `PULSE / n` after the one before; reduced motion holds them half lit.
#[component]
pub fn Spinner(props: SpinnerProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let beat = move |i: usize, n: usize, low: f32| {
        let v = animated_value(if reduce_motion() { 0.5 } else { low });
        if !reduce_motion() {
            v.keyframes([Keyframe::new(1.0), Keyframe::new(low), Keyframe::new(low)], KeyframeTiming::new(motion::PULSE).delay(motion::PULSE * i as f32 / n as f32).infinite());
        }
        v
    };
    let body = dynamic(move || {
        let side = cell(size.get());
        match variant.get() {
            SpinnerVariant::Blocks => {
                let lit: Vec<_> = (0..RING.len()).map(|i| beat(i, RING.len(), 0.15)).collect();
                view()
                    .gap(stroke::HAIRLINE)
                    .children((0..3).map(|r| {
                        view().flex_row().gap(stroke::HAIRLINE).children((0..3).map(|c| {
                            let block = view().size(side);
                            match RING.iter().position(|&slot| slot == (r, c)) {
                                Some(i) => block.bg(color::foreground).bind_opacity(&lit[i]),
                                None => block,
                            }
                        }).collect::<Vec<_>>())
                    }).collect::<Vec<_>>())
                    .into_element()
            }
            SpinnerVariant::Bars => view()
                .flex_row()
                .items_end()
                .gap(stroke::HAIRLINE)
                .h(side * 3.0 + stroke::HAIRLINE * 2.0)
                .children((0..4).map(|i| view().w(side / 2.0 + stroke::HAIRLINE).h_full().bg(color::accent).origin_bottom().bind_transform(TransformKind::ScaleY, &beat(i, 4, 0.25))).collect::<Vec<_>>())
                .into_element(),
            SpinnerVariant::Dots => view()
                .flex_row()
                .items_center()
                .gap(dot::DIAMETER / 2.0)
                .children((0..5).map(|i| view().size(dot::DIAMETER).rounded(radius::PILL).bg(color::foreground).bind_opacity(&beat(i, 5, 0.2))).collect::<Vec<_>>())
                .into_element(),
        }
    });
    view().accessible(true).role(AccessibilityRole::Progressbar).label(props.label).child(body)
}
