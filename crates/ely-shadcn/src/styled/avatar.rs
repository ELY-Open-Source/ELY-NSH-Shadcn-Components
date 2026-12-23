//! 0088 Avatar: a person as a photo or their initials in a ruled square, with a vermilion registration notch on its corner (reference image 6 agent marks, image 2 keycaps).

use nsh_core::{ResizeMode, prelude::*};

use crate::{
    Size,
    styled::text::typeset,
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of an [`Avatar`]; `square` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AvatarVariant {
    /// Ruled square with a corner notch.
    #[default]
    Round,
    /// Ruled circle.
    Square,
    /// Ink square, bone initials.
    Solid,
}

/// The props of [`Avatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// The person's name; screen readers hear it and the initials come from it.
    pub name: Prop<SharedString>,
    /// Their photo; empty or failing shows the initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AvatarVariant>,
    /// The side: 32, 24 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The side and initials type at `size`.
pub(crate) fn metrics(size: Size) -> (Points, TypeStyle) {
    match size {
        Size::Small => (space::S6, text::CAPTION),
        Size::Default => (space::S8, text::LABEL),
        Size::Large => (space::S12, text::TITLE),
    }
}

/// The first letters of the first two words of `name`, upper case.
fn initials(name: &str) -> String {
    name.split_whitespace().take(2).filter_map(|w| w.chars().next()).flat_map(char::to_uppercase).collect()
}

/// An avatar; a photo fades in over `SLOW` over the initials.
#[component]
pub fn Avatar(props: AvatarProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let failed = signal(false);
    effect(move || {
        props.src.with(|_| ());
        failed.set(false);
    });
    let ink = move || variant.get() == AvatarVariant::Solid;
    let side = move || metrics(size.get()).0;
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.name)
        .relative()
        .size(side)
        .items_center()
        .justify_center()
        .rounded(move || if variant.get() == AvatarVariant::Square { radius::FULL } else { radius::SM })
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::foreground() } else { color::card() })
        .overflow_hidden()
        .child(dynamic(move || typeset(text(move || SharedString::from(initials(&props.name.get()))), metrics(size.get()).1).text_color(move || if ink() { color::background() } else { color::foreground() })))
        .child(dynamic(move || {
            (!props.src.with(|s| s.is_empty()) && !failed.get()).then(|| {
                nsh_core::element::image(move || nsh_core::element::ImageSrc::from(props.src.get()))
                    .absolute()
                    .inset(space::S0)
                    .object_fit(ResizeMode::Cover)
                    .fade_duration(motion::SLOW)
                    .on_error(move |message: &str| {
                        log::error!("avatar {} failed: {message}", props.src.get_untracked());
                        failed.set(true);
                    })
            })
        }))
        .child(dynamic(move || (variant.get() == AvatarVariant::Round).then(|| view().absolute().top(space::S0).right(space::S0).size(space::S1).bg(color::primary))))
}
