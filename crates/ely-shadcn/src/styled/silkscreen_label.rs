//! 0358 SilkscreenLabel: the name of a group of controls with fine lines: a rule, a bracket over them, an arrow or a box.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{knob::paint, text::resized},
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The lines of a [`SilkscreenLabel`]; `rule` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SilkscreenLabelVariant {
    /// The words over a rule.
    #[default]
    Rule,
    /// The words in the gap of a bracket over a group of controls.
    Bracket,
    /// An arrow after the words, the way a signal goes.
    Arrow,
    /// The words in a box.
    Boxed,
}

/// The props of [`SilkscreenLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SilkscreenLabelProps {
    /// The words.
    pub text: Prop<SharedString>,
    /// The lines.
    #[prop(default)]
    pub variant: Prop<SilkscreenLabelVariant>,
    /// The type: 12, 14 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The lines draw in from the left; screen readers read the words as text.
#[component]
pub fn SilkscreenLabel(props: SilkscreenLabelProps) -> impl IntoElement {
    let (drawn, shown) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let _ = props.text.get();
        drawn.set(0.0);
        shown.set(0.0);
        animate(&drawn, 1.0, motion::SLOW, motion::OUT);
        animate(&shown, 1.0, motion::BASE, motion::OUT);
    });
    let style = move || match props.size.get() {
        Size::Small => TypeStyle { weight: text::LABEL.weight, ..text::CAPTION },
        Size::Default => text::LABEL,
        Size::Large => TypeStyle { weight: text::LABEL.weight, ..text::TITLE },
    };
    let variant = move || props.variant.get();
    let spans = move || matches!(variant(), SilkscreenLabelVariant::Rule | SilkscreenLabelVariant::Bracket);
    let (wide, tall, words) = (signal(0.0f32), signal(0.0f32), signal(0.0f32));
    let lines = canvas(move || {
        let half = stroke::BORDER.0 / 2.0;
        let (w, h, tw) = (wide.get(), tall.get(), words.get());
        let (right, bottom, middle, gap) = (w - half, h - half, (h / 2.0).floor() + half, space::S3.0);
        let p = Painter::new().stroke_color(paint(if variant() == SilkscreenLabelVariant::Arrow { color::muted_foreground() } else { color::input() })).line_width(stroke::BORDER.0).begin_path();
        match variant() {
            SilkscreenLabelVariant::Rule => p.move_to(0.0, bottom).line_to(w, bottom).stroke(),
            SilkscreenLabelVariant::Bracket => {
                let (l, r) = ((w - tw) / 2.0 - gap, (w + tw) / 2.0 + gap);
                let corner = |x: f32, y: f32| point(px(x), px(y));
                p.move_to(half, h)
                    .arc_to(corner(half, middle), corner(l, middle), radius::SM)
                    .line_to(l, middle)
                    .move_to(r, middle)
                    .arc_to(corner(right, middle), corner(right, h), radius::SM)
                    .line_to(right, h)
                    .stroke()
            }
            SilkscreenLabelVariant::Arrow => {
                let tip = space::S1.0;
                p.move_to(tw + space::S2.0, middle).line_to(right, middle).move_to(right - tip, middle - tip).line_to(right, middle).line_to(right - tip, middle + tip).stroke()
            }
            SilkscreenLabelVariant::Boxed => p.round_rect(Bounds::new(point(px(half), px(half)), size(px(w) - stroke::BORDER, px(h) - stroke::BORDER)), radius::SM).stroke(),
        }
    })
    .absolute()
    .inset(space::S0)
    .origin_left()
    .bind_transform(TransformKind::ScaleX, &drawn);
    view()
        .accessible(true)
        .role(AccessibilityRole::Text)
        .label(props.text)
        .relative()
        .flex_row()
        .style_when(move || !spans(), |s| s.self_start())
        .style_when(move || variant() == SilkscreenLabelVariant::Rule, |s| s.pb(space::S2))
        .style_when(move || variant() == SilkscreenLabelVariant::Bracket, |s| s.justify_center().px(space::S8))
        .style_when(move || variant() == SilkscreenLabelVariant::Arrow, |s| s.pr(space::S10))
        .style_when(move || variant() == SilkscreenLabelVariant::Boxed, |s| s.px(space::S2_5).py(space::S1))
        .on_layout(move |b: &Bounds<Points>| {
            wide.set(b.size.width.0);
            tall.set(b.size.height.0);
        })
        .child(lines)
        .child(resized(text(props.text), style).text_color(color::muted_foreground).bind_opacity(&shown).on_layout(move |b: &Bounds<Points>| words.set(b.size.width.0)))
}
