//! 0003 ToggleButton: `nsh_base::Toggle`'s on/off behavior in Button's look, filled while on (reference image 2 ON / OFF).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    styled::button::{ButtonVariant, face, height},
    tokens::{space, stroke},
};

/// The look of a [`ToggleButton`] while on; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToggleButtonVariant {
    /// Ink fill while on.
    #[default]
    Default,
    /// Accent fill while on (image 2 ON).
    Outline,
}

/// The props of [`ToggleButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleButtonProps {
    /// The label, shown upper case.
    pub label: Prop<SharedString>,
    /// On or off; the app owns it and sets it from `onChange`.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// The look while on.
    #[prop(default)]
    pub variant: Prop<ToggleButtonVariant>,
    /// The height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ToggleButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleButtonEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// A press target that stays filled while on; screen readers hear it pressed or not.
#[component]
pub fn ToggleButton(props: ToggleButtonProps, cx: Scope<ToggleButtonEvent>) -> impl IntoElement {
    let (on, variant) = (props.pressed, props.variant);
    let look = move || match (on.get(), variant.get()) {
        (false, _) => ButtonVariant::Outline,
        (true, ToggleButtonVariant::Default) => ButtonVariant::Default,
        (true, ToggleButtonVariant::Outline) => ButtonVariant::Default,
    };
    let width = signal(px(0.0));
    let toggle = nsh_base::toggle()
        .pressed(on)
        .disabled(props.disabled)
        .hit_slop(move || touch_slop(nsh_core::Size::new(width.get(), height(props.size.get()))))
        .on_change(move |next: &bool| cx.emit(ToggleButtonEvent::Change(*next)))
        .flex_row()
        .items_center()
        .justify_center()
        .h(move || height(props.size.get()));
    face(toggle, look).child(
        view()
            .h_full()
            .justify_center()
            .px(move || if props.size.get() == Size::Small { space::S3 } else { space::S4 })
            .on_layout(move |bounds: &Bounds<Points>| width.set(bounds.size.width + stroke::BORDER + stroke::BORDER))
            .child(text(props.label).number_of_lines(1)),
    )
}
