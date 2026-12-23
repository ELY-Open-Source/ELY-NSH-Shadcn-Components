//! 0102 Spacer: empty room that pushes its neighbours apart; the dimension look draws it as a drafting dimension line with end ticks (reference image 1 dimension callouts, image 4 front panel rulers).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    tokens::{color, motion, space, stroke},
};

/// The look of a [`Spacer`]; `blank` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SpacerVariant {
    /// Nothing drawn.
    #[default]
    Blank,
    /// A hairline dimension line with end ticks across the room it takes.
    Dimension,
}

/// The props of [`Spacer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SpacerProps {
    /// The look.
    #[prop(default)]
    pub variant: Prop<SpacerVariant>,
    /// The least room it keeps: 8 pt, 4 pt small, 16 pt large; it grows to fill the rest.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The least room at `size`.
fn least(size: Size) -> Points {
    match size {
        Size::Small => space::S1,
        Size::Default => space::S2,
        Size::Large => space::S4,
    }
}

/// Room that grows to fill its row or column; the dimension line draws out from its middle over `SLOW` on mount.
#[component]
pub fn Spacer(props: SpacerProps) -> impl IntoElement {
    let draw = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    animate(&draw, 1.0, motion::SLOW, motion::OUT);
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    view()
        .flex_grow(1.0)
        .self_stretch()
        .min_w(move || least(props.size.get()))
        .min_h(move || least(props.size.get()))
        .justify_center()
        .child(dynamic(move || {
            (props.variant.get() == SpacerVariant::Dimension).then(|| {
                let width = signal(0.0_f32);
                canvas(move || {
                    let (w, h) = (width.get(), space::S2.0);
                    Painter::new()
                        .line_width(stroke::HAIRLINE.0)
                        .stroke_color(paint(color::muted_foreground()))
                        .begin_path()
                        .move_to(0.0, 0.0)
                        .line_to(0.0, h)
                        .move_to(0.0, h / 2.0)
                        .line_to(w, h / 2.0)
                        .move_to(w, 0.0)
                        .line_to(w, h)
                        .stroke()
                })
                .w_full()
                .h(space::S2)
                .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
                .bind_transform(TransformKind::ScaleX, &draw)
            })
        }))
}
