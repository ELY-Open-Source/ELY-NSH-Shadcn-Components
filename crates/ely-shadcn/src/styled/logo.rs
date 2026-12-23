//! 0091 Logo: a registration mark beside a dot-matrix wordmark; on mount the mark's frame plots in side by side and its vermilion center lands last (reference image 1 dot-matrix headings, image 7 crosshair marks).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::text::typeset,
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of a [`Logo`]; `lockup` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LogoVariant {
    /// Mark, wordmark and tagline.
    #[default]
    Lockup,
    /// The mark alone.
    Mark,
    /// Mark and wordmark on an ink plate, bone type.
    Stamp,
}

/// The props of [`Logo`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LogoProps {
    /// The wordmark.
    #[prop(default)]
    pub mark: Prop<SharedString>,
    /// The line under the wordmark; the lockup look shows it.
    #[prop(default)]
    pub tagline: Prop<SharedString>,
    /// What screen readers hear.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LogoVariant>,
    /// The wordmark: 18, 12 or 32 pt high dots.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The wordmark type at `size`: the dot face at a heading's size.
fn face(size: Size) -> TypeStyle {
    let at = match size {
        Size::Small => text::LABEL,
        Size::Default => text::TITLE,
        Size::Large => text::H1,
    };
    TypeStyle { size: at.size, line_height: at.line_height, ..text::DISPLAY }
}

/// `e` laid along one side of the mark's frame, growing clockwise from its start.
fn side_of<E: Styled>(e: E, horizontal: bool, origin_start: bool) -> E {
    let e = if horizontal { e.left(space::S0).right(space::S0).h(stroke::BORDER) } else { e.top(space::S0).bottom(space::S0).w(stroke::BORDER) };
    match (horizontal, origin_start) {
        (true, true) => e.top(space::S0).origin_left(),
        (true, false) => e.bottom(space::S0).origin_right(),
        (false, true) => e.right(space::S0).origin_top(),
        (false, false) => e.left(space::S0).origin_bottom(),
    }
}

/// A logo, its words wrapping where the width runs short; each frame side plots over `SLOW`, `FAST` after the one before, then the center lands.
#[component]
pub fn Logo(props: LogoProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let stamp = move || variant.get() == LogoVariant::Stamp;
    let sides: Vec<AnimatedValue> = (0..5).map(|_| animated_value(if reduce_motion() { 1.0 } else { 0.0 })).collect();
    if !reduce_motion() {
        for (i, side) in sides.iter().enumerate() {
            side.timing_with(1.0, Timing { delay_ms: motion::FAST * i as f32, ..Timing::new(motion::SLOW, motion::OUT) });
        }
    }
    let ink = move || if stamp() { color::inverse_foreground() } else { color::foreground() };
    let mark = dynamic(move || {
        let side = face(size.get()).line_height * 1.5;
        let bar = |horizontal: bool, origin_start: bool, v: &AnimatedValue| {
            side_of(view().absolute().bg(ink), horizontal, origin_start).bind_transform(if horizontal { TransformKind::ScaleX } else { TransformKind::ScaleY }, v)
        };
        view()
            .relative()
            .size(side)
            .items_center()
            .justify_center()
            .child(bar(true, true, &sides[0]))
            .child(bar(false, true, &sides[1]))
            .child(bar(true, false, &sides[2]))
            .child(bar(false, false, &sides[3]))
            .child(view().absolute().w(side / 2.0).h(stroke::HAIRLINE).bg(ink))
            .child(view().absolute().h(side / 2.0).w(stroke::HAIRLINE).bg(ink))
            .child(view().size(side / 4.0).rounded(radius::PILL).bg(move || if stamp() { color::inverse_accent() } else { color::accent() }).bind_transform(TransformKind::Scale, &sides[4]))
    });
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .self_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .flex_row()
        .items_center()
        .gap(space::S3)
        .p(move || if stamp() { space::S3 } else { space::S0 })
        .rounded(radius::MICRO)
        .bg(move || if stamp() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
        .child(mark)
        .child(dynamic(move || {
            (variant.get() != LogoVariant::Mark).then(|| {
                view()
                    .flex_shrink(1.0)
                    .min_w(space::S0)
                    .gap(space::S1)
                    .child(typeset(text(props.mark), face(size.get())).text_color(ink))
                    .child(dynamic(move || (variant.get() == LogoVariant::Lockup && !props.tagline.with(|t| t.is_empty())).then(|| typeset(text(props.tagline), text::MICRO).uppercase().text_color(color::muted_foreground))))
            })
        }))
}
