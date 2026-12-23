//! 0010 LoadingButton: a button that takes no presses while its work runs, a spinner turning before its label.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
    },
    tokens::{size, space},
};

/// The look of a [`LoadingButton`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LoadingButtonVariant {
    /// Filled in the primary color.
    #[default]
    Default,
    /// A border over the page.
    Outline,
}

/// The props of [`LoadingButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LoadingButtonProps {
    /// The label.
    pub label: Prop<SharedString>,
    /// An icon before the label; the spinner takes its place.
    pub icon: Prop<Option<IconGlyph>>,
    /// Its work runs: no presses, the spinner turns, screen readers hear it busy.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LoadingButtonVariant>,
    /// The height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`LoadingButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoadingButtonEvent {
    /// It was pressed while not loading.
    Press,
}

/// A press target that, while `loading`, turns a spinner where its icon stands (still under reduce motion).
#[component]
pub fn LoadingButton(props: LoadingButtonProps, cx: Scope<LoadingButtonEvent>) -> impl IntoElement {
    let (loading, size) = (props.loading, props.size);
    let button = nsh_base::button()
        .disabled(loading)
        .busy(loading)
        .accessibility_label(move || Some(props.label.get()))
        .hit_slop(move || touch_slop(nsh_core::Size::new(size::TOUCH_MIN, height(size.get()))))
        .min_w(touch_min())
        .on_press(move || cx.emit(LoadingButtonEvent::Press))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .h(move || height(size.get()))
        .px(move || match size.get() {
            Size::Small => space::S3,
            Size::Default => space::S4,
            Size::Large => space::S6,
        });
    face(button, move || match props.variant.get() {
        LoadingButtonVariant::Default => ButtonVariant::Default,
        LoadingButtonVariant::Outline => ButtonVariant::Outline,
    })
    .child(dynamic(move || {
        let glyph = if loading.get() { Some(IconGlyph::Loader) } else { props.icon.get() };
        glyph.map(|glyph| view().style_when(move || loading.get() && !reduce_motion(), |s| s.animate_spin()).child(icon().glyph(glyph).size(Size::Small)))
    }))
    .child(text(props.label).number_of_lines(1))
}
