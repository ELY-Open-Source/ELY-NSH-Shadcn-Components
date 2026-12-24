//! 0189 FullscreenModal: a task that takes the whole screen until it is finished or closed, under a bar with its title and its action.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        button::button,
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{named, says},
        text::typeset,
    },
    tokens::{color, size, space, stroke, text},
};

/// The look of a [`FullscreenModal`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FullscreenModalVariant {
    /// The content in a column of a readable width, for a form or a guide.
    #[default]
    Default,
    /// The content across the screen, for an editor, a table or a log.
    Wide,
}

/// The props of [`FullscreenModal`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FullscreenModalProps {
    /// Shown while true; the app sets it to false on `close`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title in the bar.
    pub title: Prop<SharedString>,
    /// What screen readers call the close button.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// The label of the button that finishes the task; empty shows no button.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FullscreenModalVariant>,
    /// The task; it scrolls under the bar.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What a [`FullscreenModal`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FullscreenModalEvent {
    /// The action button was pressed.
    Action,
    /// The close button, Escape or the back button asked it to close.
    Close,
}

/// The widest the content of the `default` look gets.
const COLUMN: f32 = 10.0 * space::S16.0;

/// A modal that slides up from the bottom edge and leaves by it.
#[component]
pub fn FullscreenModal(props: FullscreenModalProps, cx: Scope<FullscreenModalEvent>) -> impl IntoElement {
    let wide = move || props.variant.get() == FullscreenModalVariant::Wide;
    when(
        move || props.open.get(),
        move || {
            let bar = view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .min_h(size::HEADER + space::S2)
                .px(space::S4)
                .border_b(stroke::BORDER)
                .border_color(color::border)
                // The glyph, not its button, stands as far from the edge as the action.
                .child(named(
                    move || props.close.get(),
                    move || icon_button().glyph(IconGlyph::Close).label(props.close).variant(IconButtonVariant::Ghost).size(Size::Small).ml(-space::S2).on_press(move || cx.emit(FullscreenModalEvent::Close)),
                ))
                .child(typeset(text(props.title).number_of_lines(1), text::TITLE).flex_1().role(AccessibilityRole::Header).text_color(color::foreground))
                .child(dynamic(move || props.action.with(|a| says(a)).then(|| view().max_w(relative(0.5)).child(button().label(props.action).size(Size::Small).on_press(move || cx.emit(FullscreenModalEvent::Action))))));
            let content = view()
                .w_full()
                .style_when(move || !wide(), |s| s.max_w(px(COLUMN)).self_center())
                .gap(space::S6)
                .px(space::S6)
                .pt(space::S8)
                .pb_safe_area_plus(space::S8)
                .child(props.children);
            nsh_base::dialog()
                .label(props.title)
                .presentation(ModalPresentation::FullScreen)
                .animation(move || if reduce_motion() { ModalAnimation::None } else { ModalAnimation::Slide })
                .on_cancel(move || cx.emit(FullscreenModalEvent::Close))
                .child(view().flex_1().bg(color::background).pt_safe_area().px_safe_area().child(bar).child(scroll().flex_1().child(content)))
        },
    )
}
