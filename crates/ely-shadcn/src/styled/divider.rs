//! 0103 Divider: a rule between sections, drawn out from its middle on mount; a label sits in a gap at its center and reads as a section header (reference image 7 panel rules, image 1 dot grid).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::text::typeset,
    tokens::{color, dot, motion, space, stroke, text},
};

/// The look of a [`Divider`]; `rule` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DividerVariant {
    /// A hairline across.
    #[default]
    Rule,
    /// A 2 pt ink rule, a heavy section break.
    Heavy,
    /// A row of dots on the 8 pt pitch (image 1 dot grid).
    Dotted,
    /// A hairline down, between items in a row.
    Vertical,
}

/// The props of [`Divider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DividerProps {
    /// The label in the middle, upper case; empty shows none.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DividerVariant>,
}

/// `e` growing from the divider's middle: a left half from its right end, a right half from its left.
fn from_middle<E: Styled>(e: E, left: bool) -> E {
    if left { e.origin_right() } else { e.origin_left() }
}

/// A rule; each half draws out from the middle over `SLOW` on mount.
#[component]
pub fn Divider(props: DividerProps) -> impl IntoElement {
    let variant = props.variant;
    let draw = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    animate(&draw, 1.0, motion::SLOW, motion::OUT);
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let half = move |left: bool| {
        let width = signal(0.0_f32);
        from_middle(
            canvas(move || {
                let (w, mid) = (width.get(), stroke::BORDER.0);
                match variant.get() {
                    DividerVariant::Dotted => {
                        let mut p = Painter::new().fill_color(paint(color::muted_foreground()));
                        let mut x = if left { w - stroke::BORDER.0 } else { 0.0 };
                        while (0.0..=w).contains(&x) {
                            p = p.fill_rect(x, mid - stroke::HAIRLINE.0, stroke::BORDER.0, stroke::BORDER.0);
                            x += if left { -dot::PITCH.0 } else { dot::PITCH.0 };
                        }
                        p
                    }
                    look => {
                        let (weight, tone) = if look == DividerVariant::Heavy { (stroke::BORDER.0, color::foreground()) } else { (stroke::HAIRLINE.0, color::border()) };
                        Painter::new().line_width(weight).stroke_color(paint(tone)).begin_path().move_to(0.0, mid).line_to(w, mid).stroke()
                    }
                }
            }),
            left,
        )
        .flex_grow(1.0)
        .basis(space::S0)
        .h(stroke::BORDER * 2.0)
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .bind_transform(TransformKind::ScaleX, &draw)
    };
    dynamic(move || {
        if variant.get() == DividerVariant::Vertical {
            view().w(stroke::HAIRLINE).self_stretch().min_h(space::S4).bg(color::border).origin_top().bind_transform(TransformKind::ScaleY, &draw).into_element()
        } else {
            view()
                .accessible(move || !props.label.with(|l| l.is_empty()))
                .role(AccessibilityRole::Header)
                .label(props.label)
                .w_full()
                .flex_row()
                .items_center()
                .gap(move || if props.label.with(|l| l.is_empty()) { space::S0 } else { space::S2 })
                .child(half(true))
                .child(dynamic(move || (!props.label.with(|l| l.is_empty())).then(|| typeset(text(props.label), text::MICRO).uppercase().text_color(color::muted_foreground))))
                .child(half(false))
                .into_element()
        }
    })
}
