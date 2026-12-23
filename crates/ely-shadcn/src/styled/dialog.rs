//! 0181 Dialog: a titled panel growing in over a scrim, in a native layer above everything.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::{appear, scrim},
        text::typeset,
    },
    tokens::{color, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`Dialog`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DialogVariant {
    /// The title alone.
    #[default]
    Default,
    /// A warning mark before the title, for what cannot be undone.
    Destructive,
}

/// The props of [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title.
    pub title: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DialogVariant>,
    /// The widest the panel gets: 384, 512 or 640 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The body.
    #[prop(lazy)]
    pub children: Prop<Children>,
    /// What screen readers call the button in the corner that closes it; empty shows none.
    #[prop(default)]
    pub close: Prop<SharedString>,
}

/// What a [`Dialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Escape, the back button, the button in its corner or a press on the scrim asked it to close.
    Close,
}

fn width(size: Size) -> f32 {
    match size {
        Size::Small => 6.0 * space::S16.0,
        Size::Default => 8.0 * space::S16.0,
        Size::Large => 10.0 * space::S16.0,
    }
}

/// A modal panel: the scrim, a title and the body; the panel grows in unless motion is reduced.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    when(
        move || props.open.get(),
        move || {
            let mark = dynamic(move || {
                (props.variant.get() == DialogVariant::Destructive).then(|| {
                    view()
                        .size(size::CONTROL_LARGE)
                        .items_center()
                        .justify_center()
                        .rounded(radius::FULL)
                        .bg(|| color::destructive().opacity(opacity::TINT))
                        .child(icon().glyph(IconGlyph::Warning).variant(IconVariant::Destructive))
                })
            });
            let heading = typeset(text(props.title), text::H3).line_height(text::H3.size).flex_1().text_color(color::popover_foreground).role(AccessibilityRole::Header)
                // Its lines end before the close button.
                .mr(move || if props.close.with(|c| c.is_empty()) { space::S0 } else { space::S6 });
            let panel = view()
                .w_full()
                .max_w(move || px(width(props.size.get())))
                .gap(space::S4)
                .p(space::S6)
                .relative()
                .rounded(radius::LG)
                .border(stroke::BORDER)
                .border_color(color::border)
                .bg(color::popover)
                .shadow(shadow::LG)
                // Swallows presses so they do not reach the scrim; neither a Tab stop nor an element screen readers meet.
                .focusable(false)
                .accessible(false)
                .on_press(|| {})
                .child(view().flex_row().items_center().gap(space::S4).child(mark).child(heading))
                .child(view().gap(space::S4).child(props.children))
                .child(when(
                    move || props.close.with(|c| !c.is_empty()),
                    move || view().absolute().top(space::S2).right(space::S2).child(icon_button().label(props.close).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || cx.emit(DialogEvent::Close))),
                ));
            let layer = view()
                .flex_1()
                .items_center()
                .justify_center()
                .p(space::S4)
                .child(scrim().on_press(move || cx.emit(DialogEvent::Close)))
                .child(appear(view().w_full().items_center()).child(panel));
            nsh_base::dialog()
                .label(props.title)
                .animation(move || if reduce_motion() { ModalAnimation::None } else { ModalAnimation::Fade })
                .on_cancel(move || cx.emit(DialogEvent::Close))
                .child(layer)
        },
    )
}
