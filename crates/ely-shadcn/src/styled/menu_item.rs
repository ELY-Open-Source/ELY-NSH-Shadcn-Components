//! 0115 MenuItem: one row of a menu, an icon and its name with a note under it, its shortcut at the end.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{dimmed, says},
        text::typeset,
    },
    tokens::{color, opacity, radius, size, space, text},
};

/// The look of a [`MenuItem`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MenuItemVariant {
    /// The text color of the menu.
    #[default]
    Default,
    /// The destructive color, for an action that deletes.
    Destructive,
}

/// The props of [`MenuItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuItemProps {
    /// The name; screen readers hear a menu item.
    pub label: Prop<SharedString>,
    /// An icon before the name.
    pub icon: Prop<Option<IconGlyph>>,
    /// The shortcut at the end; empty shows none.
    #[prop(default)]
    pub shortcut: Prop<SharedString>,
    /// The note under the name; empty shows none. Screen readers read it after the name.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// No choosing.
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

/// A press, Return or Space chooses it; the row under the pointer or the keyboard is shaded.
#[component]
pub fn MenuItem(props: MenuItemProps, cx: Scope<MenuItemEvent>) -> impl IntoElement {
    let destructive = move || props.variant.get() == MenuItemVariant::Destructive;
    let shade = move || if destructive() { color::destructive().opacity(opacity::TINT) } else { color::accent() };
    let line = text::BODY.line_height;
    let glyph = dynamic(move || {
        props.icon.get().map(|glyph| {
            let tone = move || if destructive() { IconVariant::Current } else { IconVariant::Muted };
            view().h(line).justify_center().child(icon().glyph(glyph).variant(tone).size(Size::Small))
        })
    });
    let words = view().flex_1().gap(space::S0_5).child(typeset(text(props.label).number_of_lines(1), text::BODY)).child(dynamic(move || {
        props.description.with(|d| says(d)).then(|| typeset(text(props.description), text::CAPTION).text_color(color::muted_foreground))
    }));
    let shortcut = dynamic(move || {
        props.shortcut.with(|k| says(k)).then(|| typeset(text(props.shortcut).number_of_lines(1), text::CAPTION).max_w(relative(0.5)).line_height(line).text_color(color::muted_foreground))
    });
    let row = nsh_base::menu_item()
        .disabled(props.disabled)
        .destructive(destructive)
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_description(move || props.description.with(|d| says(d).then(|| d.clone())))
        .on_select(move || cx.emit(MenuItemEvent::Select))
        .justify_center()
        .min_h(touch_height(size::CONTROL_SMALL))
        .px(space::S2)
        .py(space::S1_5)
        .rounded(radius::SM)
        .text_color(move || if destructive() { color::destructive() } else { color::popover_foreground() })
        .hover(move |s| s.bg(shade))
        .focus(move |s| s.bg(shade))
        .disabled_style(dimmed)
        .child(view().flex_row().items_start().gap(space::S2).child(glyph).child(words).child(shortcut));
    state_transition(row)
}
