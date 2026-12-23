//! 0110 Frame: a drafting frame around content, its tag set into the top edge; corner brackets slide in on mount, the ruler look ticks its top and left edges (reference image 1 frame corners, image 4 panel rulers).

use nsh_core::{PointerEvents, TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`Frame`]; `bracket` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FrameVariant {
    /// Heavy corner brackets around a hairline frame.
    #[default]
    Bracket,
    /// A hairline frame with ruler ticks every 8 pt along its top and left edges.
    Ruler,
}

/// The props of [`Frame`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FrameProps {
    /// The tag set into the top edge, upper case; empty shows none.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FrameVariant>,
    /// What it frames.
    pub children: Prop<Children>,
}

/// `e` on one corner, drawn along its two outer sides.
fn bracket<E: Styled>(e: E, top: bool, left: bool) -> E {
    let e = if top { e.top(-stroke::BORDER).border_t(stroke::BORDER) } else { e.bottom(-stroke::BORDER).border_b(stroke::BORDER) };
    if left { e.left(-stroke::BORDER).border_l(stroke::BORDER) } else { e.right(-stroke::BORDER).border_r(stroke::BORDER) }
}

/// A frame; the brackets slide in from 16 pt out over `EMPHASIS` on mount.
#[component]
pub fn Frame(props: FrameProps) -> impl IntoElement {
    let variant = props.variant;
    let settle = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    animate(&settle, 1.0, motion::EMPHASIS, motion::OUT);
    let corner = move |top: bool, left: bool| {
        let (dx, dy) = (if left { -space::S4.0 } else { space::S4.0 }, if top { -space::S4.0 } else { space::S4.0 });
        bracket(view().absolute().size(space::S4), top, left)
            .border_color(color::foreground)
            .bind_transform(TransformKind::TranslateX, &settle.interpolate(&[0.0, 1.0], &[dx, 0.0]))
            .bind_transform(TransformKind::TranslateY, &settle.interpolate(&[0.0, 1.0], &[dy, 0.0]))
    };
    let area = signal((0.0_f32, 0.0_f32));
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let ruler = move || {
        canvas(move || {
            let (w, h) = area.get();
            let (pitch, mut p) = (space::S2.0, Painter::new().line_width(stroke::HAIRLINE.0).stroke_color(paint(color::muted_foreground())).begin_path());
            let mut at = 0.0;
            let mut i = 0;
            while at <= w.max(h) {
                let long = if i % 4 == 0 { space::S2.0 } else { space::S1.0 };
                p = p.move_to(at, 0.0).line_to(at, long).move_to(0.0, at).line_to(long, at);
                at += pitch;
                i += 1;
            }
            p.stroke()
        })
        .absolute()
        .inset(space::S0)
        .pointer_events(PointerEvents::None)
    };
    view()
        .relative()
        .w_full()
        .p(space::S4)
        .border(stroke::HAIRLINE)
        .border_color(color::border)
        .on_layout(move |b: &Bounds<Points>| area.set((b.size.width.0, b.size.height.0)))
        .child(dynamic(move || {
            if variant.get() == FrameVariant::Ruler {
                ruler().into_element()
            } else {
                view().absolute().inset(space::S0).pointer_events(PointerEvents::None).child(corner(true, true)).child(corner(true, false)).child(corner(false, true)).child(corner(false, false)).into_element()
            }
        }))
        .child(dynamic(move || {
            (!props.tag.with(|t| t.is_empty())).then(|| {
                typeset(text(props.tag), text::MICRO)
                    .uppercase()
                    .absolute()
                    .top(-text::MICRO.line_height / 2.0)
                    .left(space::S4)
                    .px(space::S1)
                    .bg(color::background)
                    .text_color(color::foreground)
                    .bind_opacity(&settle)
            })
        }))
        .child(props.children)
}
