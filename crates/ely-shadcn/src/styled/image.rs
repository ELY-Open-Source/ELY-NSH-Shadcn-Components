//! 0087 Image: a picture at a fixed ratio that fades in over a muted ground; an icon and a few words take its place when it fails.

use nsh_core::{ResizeMode, prelude::*};

use crate::{
    motion::duration,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, space, text},
};

/// The look of an [`Image`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageVariant {
    /// Rounded corners, the picture cropped to fill them.
    #[default]
    Default,
    /// The whole picture on a muted ground, nothing cropped.
    Contain,
    /// Square corners, for a container that rounds its own.
    Bleed,
}

/// The props of [`Image`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageProps {
    /// A URL, a file path or an `asset:/` URI; empty loads nothing and shows the fallback.
    pub src: Prop<SharedString>,
    /// What screen readers say for the picture; empty hides it from them.
    #[prop(default)]
    pub alt: Prop<SharedString>,
    /// The line under the picture; empty shows none.
    #[prop(default)]
    pub caption: Prop<SharedString>,
    /// The words in place of a picture that fails to load, or when `src` is empty.
    #[prop(default)]
    pub fallback: Prop<SharedString>,
    /// Width over height; 1.5 where it is no number over 0.
    #[prop(default = RATIO)]
    pub ratio: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ImageVariant>,
}

/// The ratio of a picture that names none.
const RATIO: f32 = 1.5;

/// The narrowest and the widest shape a box takes.
const SHAPES: (f32, f32) = (0.05, 20.0);

/// `ratio` held to what a box can have, `or` where it is no number over 0.
pub(crate) fn shape(ratio: f32, or: f32) -> f32 {
    if ratio.is_finite() && ratio > 0.0 { ratio.clamp(SHAPES.0, SHAPES.1) } else { or }
}

/// A picture as wide as its container; it fades in over `SLOW` once loaded.
#[component]
pub fn Image(props: ImageProps) -> impl IntoElement {
    let variant = props.variant;
    let failed = signal(false);
    effect(move || {
        props.src.with(|_| ());
        failed.set(false);
    });
    let shown = move || !failed.get() && props.src.with(|s| !s.is_empty());
    let named = move || props.alt.with(|a| !a.is_empty());
    let bitmap = move || {
        nsh_core::element::image(move || nsh_core::element::ImageSrc::from(props.src.get()))
            .absolute()
            .inset(space::S0)
            .object_fit(move || if variant.get() == ImageVariant::Contain { ResizeMode::Contain } else { ResizeMode::Cover })
            .fade_duration(duration(motion::SLOW))
            .on_error(move |message: &str| {
                log::error!("image {} failed: {message}", props.src.get_untracked());
                failed.set(true);
            })
    };
    let fallback = move || {
        view()
            .absolute()
            .inset(space::S0)
            .items_center()
            .justify_center()
            .gap(space::S2)
            .p(space::S2)
            .child(icon().glyph(IconGlyph::Image).variant(IconVariant::Muted))
            .child(when(
                move || props.fallback.with(|f| !f.is_empty()),
                move || typeset(text(props.fallback).number_of_lines(1), text::BODY).max_w(relative(1.0)).text_color(color::muted_foreground),
            ))
    };
    let picture = view()
        .accessible(named)
        .role(move || if named() { AccessibilityRole::Image } else { AccessibilityRole::None })
        .label(props.alt)
        .relative()
        .w_full()
        .aspect_ratio(move || shape(props.ratio.get(), RATIO))
        .overflow_hidden()
        .rounded(move || if variant.get() == ImageVariant::Bleed { radius::NONE } else { radius::LG })
        .bg(color::muted)
        .child(when(shown, bitmap).otherwise(fallback));
    view().w_full().gap(space::S2).child(picture).child(when(
        move || props.caption.with(|c| !c.is_empty()),
        move || typeset(text(props.caption), text::BODY).text_color(color::muted_foreground),
    ))
}
