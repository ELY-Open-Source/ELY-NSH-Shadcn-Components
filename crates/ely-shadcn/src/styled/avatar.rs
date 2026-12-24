//! 0088 Avatar: a person's photo, or their initials on a muted circle.

use nsh_core::{ResizeMode, prelude::*};

use crate::{
    Size,
    motion::duration,
    styled::{
        icon::{IconGlyph, icon},
        look::says,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, space, text},
};

/// The look of an [`Avatar`]; `round` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AvatarVariant {
    /// A muted circle, for a person.
    #[default]
    Round,
    /// A muted square with rounded corners, for a team or a project.
    Square,
    /// A circle in the primary color, for the one person that stands out.
    Solid,
}

/// The props of [`Avatar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AvatarProps {
    /// The person's name; screen readers hear it and the initials come from its first two words.
    pub name: Prop<SharedString>,
    /// Their photo; the initials show while it is empty, loads or fails.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AvatarVariant>,
    /// The side: 24 (one initial), 32 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The side and the type of the initials at `size`.
pub(crate) fn metrics(size: Size) -> (Points, TypeStyle) {
    let caption = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    match size {
        Size::Small => (space::S6, caption),
        Size::Default => (space::S8, caption),
        Size::Large => (space::S12, TypeStyle { weight: text::LABEL.weight, ..text::TITLE }),
    }
}

/// The first letters of the first words of `name`, in capitals: two, or one where there is no room for more.
fn initials(name: &str, size: Size) -> String {
    name.split_whitespace().take(if size == Size::Small { 1 } else { 2 }).filter_map(|w| w.chars().next()).flat_map(char::to_uppercase).collect()
}

/// An avatar; a photo fades in over the initials, and a name without letters shows a figure.
#[component]
pub fn Avatar(props: AvatarProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let failed = signal(false);
    effect(move || {
        props.src.with(|_| ());
        failed.set(false);
    });
    let letters = computed(move || props.name.with(|n| initials(n, size.get())));
    let solid = move || variant.get() == AvatarVariant::Solid;
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.name)
        .relative()
        .size(move || metrics(size.get()).0)
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(move || match (variant.get(), size.get()) {
            (AvatarVariant::Square, Size::Large) => radius::LG,
            (AvatarVariant::Square, _) => radius::MD,
            _ => radius::FULL,
        })
        .bg(move || if solid() { color::primary() } else { color::muted() })
        .text_color(move || if solid() { color::primary_foreground() } else { color::foreground() })
        .overflow_hidden()
        .child(dynamic(move || {
            if letters.with(|l| l.is_empty()) {
                icon().glyph(IconGlyph::User).size(Size::Small).into_element()
            } else {
                typeset(text(move || SharedString::from(letters.get())).number_of_lines(1), metrics(size.get()).1).into_element()
            }
        }))
        .child(when(
            move || !failed.get() && props.src.with(|s| says(s)),
            move || {
                nsh_core::element::image(move || nsh_core::element::ImageSrc::from(props.src.get()))
                    .absolute()
                    .inset(space::S0)
                    .object_fit(ResizeMode::Cover)
                    .fade_duration(duration(motion::BASE))
                    .on_error(move |message: &str| {
                        log::error!("avatar {} failed: {message}", props.src.get_untracked());
                        failed.set(true);
                    })
            },
        ))
}
