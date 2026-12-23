//! 0115 MenuItem: one row of a menu, its name with a shortcut key at the right and a note under it; the row under the pointer slides in a vermilion tick, the keyboard's lights it, a destructive one reads red (reference image 2 patch lists, image 6 key legends).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`MenuItem`]; `plain` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MenuItemVariant {
    /// Ink words.
    #[default]
    Default,
    /// Destructive-color words, for an action that erases.
    Destructive,
}

/// The props of [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuItemProps {
    /// The words, upper case; screen readers hear a menu item.
    pub label: Prop<SharedString>,
    /// The shortcut shown at the right; empty shows none.
    #[prop(default)]
    pub shortcut: Prop<SharedString>,
    /// The note under the words; empty shows none. Screen readers read it after the name.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// No choosing; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MenuItemVariant>,
}

/// What a [`MenuItem`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuItemEvent {
    /// It was chosen.
    Select,
}

/// A press, Return or Space chooses it; hover slides the tick in over `FAST`.
#[component]
pub fn MenuItem(props: MenuItemProps, cx: Scope<MenuItemEvent>) -> impl IntoElement {
    let disabled = props.disabled;
    let hot = signal(false);
    let tick = animated_value(0.0);
    effect(move || animate(&tick, if hot.get() && !disabled.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let ink = move || {
        if disabled.get() {
            color::muted_foreground()
        } else if props.variant.get() == MenuItemVariant::Destructive {
            color::destructive()
        } else {
            color::foreground()
        }
    };
    state_transition(nsh_base::menu_item())
        .disabled(disabled)
        .destructive(move || props.variant.get() == MenuItemVariant::Destructive)
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_description(move || props.description.with(|d| (!d.is_empty()).then(|| d.clone())))
        .on_mouse_enter(move |_: &MouseEvent| hot.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hot.set(false))
        .on_select(move || cx.emit(MenuItemEvent::Select))
        .group()
        .relative()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .min_h(move || touch_height(size::CONTROL))
        .px(space::S3)
        .py(space::S1)
        .overflow_hidden()
        .text_color(ink)
        .hover(|s| s.bg(color::muted))
        .focus(|s| s.bg(color::muted))
        .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::BORDER).bg(color::primary).opacity(0.0).group_hover(|s| s.opacity(1.0)).group_focus_visible(|s| s.opacity(1.0)).bind_transform(TransformKind::TranslateX, &tick.interpolate(&[0.0, 1.0], &[-stroke::BORDER.0, 0.0])))
        .child(
            view()
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .gap(space::S1)
                .bind_transform(TransformKind::TranslateX, &tick.interpolate(&[0.0, 1.0], &[0.0, space::S1.0]))
                .child(typeset(text(props.label).number_of_lines(1), text::LABEL))
                .child(dynamic(move || {
                    (!props.description.with(|d| d.is_empty())).then(|| typeset(text(props.description), text::BODY).text_color(color::muted_foreground))
                })),
        )
        .child(dynamic(move || {
            (!props.shortcut.with(|k| k.is_empty())).then(|| {
                typeset(text(props.shortcut), text::BODY)
                    .px(space::S1)
                    .border(stroke::BORDER)
                    .border_color(color::border)
                    .text_color(color::muted_foreground)
            })
        }))
}
