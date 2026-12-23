//! 0189 FullscreenModal: a task that takes the whole screen until it is saved or closed, its bar holding close, title and the one action (reference image 4 transport bar, image 2 panels).

use nsh_core::prelude::*;

use crate::{
    ButtonVariant, IconButtonVariant, Size, button, icon_button,
    adaptive::touch_height,
    styled::{icon::IconGlyph, text::typeset},
    tokens::{color, size, space, stroke, text},
};

/// The look of a [`FullscreenModal`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FullscreenModalVariant {
    /// A card bar ruled in ink.
    #[default]
    Card,
    /// An ink bar with bone type.
    Ink,
}

/// The props of [`FullscreenModal`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FullscreenModalProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The bar's title.
    pub title: Prop<SharedString>,
    /// What screen readers hear on the close key.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// The action key; empty shows none.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FullscreenModalVariant>,
    /// The task.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What a [`FullscreenModal`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FullscreenModalEvent {
    /// The action key was pressed.
    Action,
    /// The close key, Escape or the back button asked it to close.
    Close,
}

/// A full-screen modal: it slides up from the bottom edge, or appears at once when motion is reduced.
#[component]
pub fn FullscreenModal(props: FullscreenModalProps, cx: Scope<FullscreenModalEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == FullscreenModalVariant::Ink;
    when(
        move || props.open.get(),
        move || {
            let bar = view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .min_h(touch_height(size::PANEL_HEADER))
                .px(space::S2)
                .bg(move || if ink() { color::foreground() } else { color::card() })
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .child(icon_button().glyph(IconGlyph::Close).label(props.close).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(FullscreenModalEvent::Close)))
                .child(view().w(stroke::FOCUS).h(space::S4).bg(color::accent))
                .child(typeset(text(props.title), text::TITLE).uppercase().flex_1().number_of_lines(1).role(AccessibilityRole::Header).text_color(move || if ink() { color::background() } else { color::foreground() }))
                .child(view().style_when(move || props.action.with(|a| a.is_empty()), |s| s.hidden()).child(button().label(props.action).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(FullscreenModalEvent::Action))));
            nsh_base::dialog()
                .label(props.title)
                .presentation(ModalPresentation::FullScreen)
                .animation(move || if reduce_motion() { ModalAnimation::None } else { ModalAnimation::Slide })
                .on_cancel(move || cx.emit(FullscreenModalEvent::Close))
                .child(view().flex_1().bg(color::background).child(bar).child(scroll().flex_1().child(view().w_full().max_w(space::S9 * 12.0).self_center().p(space::S5).gap(space::S4).child(props.children))))
        },
    )
}
