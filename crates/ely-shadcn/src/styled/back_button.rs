//! 0117 BackButton: the way to the previous screen, a button or the bare name of that screen beside a chevron.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::control_transition,
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
    },
    tokens::{size, space},
};

/// The look of a [`BackButton`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BackButtonVariant {
    /// A border over the page: an arrow and the label.
    #[default]
    Outline,
    /// No fill until a pointer is on it: a chevron and the previous screen's name, as in a navigation bar.
    Ghost,
}

/// The props of [`BackButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BackButtonProps {
    /// The label.
    pub label: Prop<SharedString>,
    /// What screen readers say.
    pub announce: Prop<SharedString>,
    /// The previous screen's name, shown by the ghost look.
    #[prop(default)]
    pub parent: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BackButtonVariant>,
    /// The height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`BackButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BackButtonEvent {
    /// It was pressed; the app goes back.
    Press,
}

/// A press, Return or Space reports; the arrow leans back under a pointer.
#[component]
pub fn BackButton(props: BackButtonProps, cx: Scope<BackButtonEvent>) -> impl IntoElement {
    let ghost = move || props.variant.get() == BackButtonVariant::Ghost;
    let high = move || height(props.size.get());
    let button = nsh_base::button()
        .accessibility_label(move || Some(props.announce.get()))
        .on_press(move || cx.emit(BackButtonEvent::Press))
        .hit_slop(move || touch_slop(nsh_core::Size::new(size::TOUCH_MIN, high())))
        .min_w(touch_min())
        .group()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(move || if ghost() { space::S1 } else { space::S2 })
        .h(high)
        .pl(move || if ghost() { space::S1_5 } else { space::S3 })
        .pr(move || if ghost() { space::S2_5 } else { space::S4 });
    face(button, move || if ghost() { ButtonVariant::Ghost } else { ButtonVariant::Outline })
        .child(
            control_transition(view())
                .group_hover(|s| s.translate_x(-space::S0_5))
                .child(icon().glyph(move || if ghost() { IconGlyph::ChevronLeft } else { IconGlyph::ArrowLeft }).size(Size::Small)),
        )
        .child(text(move || if ghost() { props.parent.get() } else { props.label.get() }).number_of_lines(1))
}
