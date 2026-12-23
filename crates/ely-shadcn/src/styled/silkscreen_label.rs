//! 0358 SilkscreenLabel: a panel legend printed with a rule, a group bracket, a signal arrow or a box; on mount the lines print in from the left like a squeegee pass and the legend follows (reference image 2 module headers, image 4 control legends).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::duration,
    styled::text::typeset,
    tokens::{color, motion, space, stroke, text},
};

/// The print of a [`SilkscreenLabel`]; `rule` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SilkscreenLabelVariant {
    /// The legend over a hairline rule.
    #[default]
    Rule,
    /// The legend in the gap of a bracket over a group of controls.
    Bracket,
    /// The legend followed by a signal-flow arrow.
    Arrow,
    /// The legend inside a printed box.
    Boxed,
}

/// The props of [`SilkscreenLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SilkscreenLabelProps {
    /// The legend.
    pub text: Prop<SharedString>,
    /// The print.
    #[prop(default)]
    pub variant: Prop<SilkscreenLabelVariant>,
    /// The type: micro, label or title.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// A printed legend; screen readers read it as text.
#[component]
pub fn SilkscreenLabel(props: SilkscreenLabelProps) -> impl IntoElement {
    let print = animated_value(0.0);
    let ink = animated_value(0.0);
    effect(move || {
        let _ = props.text.get();
        print.set(0.0);
        ink.set(0.0);
        print.timing(1.0, duration(motion::SLOW)(), motion::OUT);
        ink.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(duration(motion::BASE)()).delay(duration(motion::FAST)()).easing(motion::OUT));
    });
    let style = move || match props.size.get() {
        Size::Small => text::MICRO,
        Size::Default => text::LABEL,
        Size::Large => text::TITLE,
    };
    let (wide, tall, legend_w) = (signal(0.0f32), signal(0.0f32), signal(0.0f32));
    let lines = canvas(move || {
        let (w, h, tw) = (wide.get(), tall.get(), legend_w.get());
        let p = Painter::new().stroke_color(nsh_core::prelude::color(color::foreground())).line_width(stroke::HAIRLINE.0).begin_path();
        let (tick, gap) = (space::S2.0, space::S2.0);
        match props.variant.get() {
            SilkscreenLabelVariant::Rule => p.move_to(0.0, h - stroke::HAIRLINE.0).line_to(w, h - stroke::HAIRLINE.0).stroke(),
            SilkscreenLabelVariant::Bracket => {
                let (l, r) = ((w - tw) / 2.0 - gap, (w + tw) / 2.0 + gap);
                p.move_to(0.0, h).line_to(0.0, h / 2.0).line_to(l.max(0.0), h / 2.0).move_to(r.min(w), h / 2.0).line_to(w, h / 2.0).line_to(w, h).stroke()
            }
            SilkscreenLabelVariant::Arrow => p.move_to(tw + gap, h / 2.0).line_to(w, h / 2.0).move_to(w - tick, h / 2.0 - tick / 2.0).line_to(w, h / 2.0).line_to(w - tick, h / 2.0 + tick / 2.0).stroke(),
            SilkscreenLabelVariant::Boxed => p.stroke_rect(bounds(point(px(0.0), px(0.0)), size(px(w - stroke::HAIRLINE.0), px(h - stroke::HAIRLINE.0)))),
        }
    })
    .absolute()
    .inset(space::S0)
    .origin_left()
    .bind_transform(TransformKind::ScaleX, &print);
    let pad = move || match props.variant.get() {
        SilkscreenLabelVariant::Rule => (space::S0, space::S0, space::S1),
        SilkscreenLabelVariant::Bracket => (space::S5, space::S5, space::S2),
        SilkscreenLabelVariant::Arrow => (space::S0, space::S8, space::S0),
        SilkscreenLabelVariant::Boxed => (space::S2, space::S2, space::S1),
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Text)
        .label(props.text)
        .relative()
        .flex_row()
        .self_start()
        .pl(move || pad().0)
        .pr(move || pad().1)
        .pt(move || if props.variant.get() == SilkscreenLabelVariant::Bracket { space::S0 } else { pad().2 })
        .pb(move || pad().2)
        .on_layout(move |b: &Bounds<Points>| {
            wide.set(b.size.width.0);
            tall.set(b.size.height.0);
        })
        .child(lines)
        .child(typeset(text(props.text), style()).text_color(color::foreground).bind_opacity(&ink).on_layout(move |b: &Bounds<Points>| legend_w.set(b.size.width.0)))
}
