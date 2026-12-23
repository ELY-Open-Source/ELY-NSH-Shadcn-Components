//! 0168 MenuBar: an app's menus in a strip, each dropping its actions with their shortcuts (reference image 1 title block strip, image 3 DROPDOWN).

use nsh_core::{KeyEvent, prelude::*};

use crate::{
    menu_item,
    adaptive::touch_height,
    motion::state_transition,
    styled::{select::{popup, popup_away}, text::typeset},
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`MenuBar`]; `strip` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MenuBarVariant {
    /// A card strip ruled in ink below; the open menu's name fills ink.
    #[default]
    Strip,
    /// An ink strip; the open menu's name fills vermilion.
    Ink,
}

/// The props of [`MenuBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuBarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The menu names.
    #[prop(default)]
    pub menus: Prop<Vec<SharedString>>,
    /// The actions of each menu.
    #[prop(default)]
    pub items: Prop<Vec<Vec<SharedString>>>,
    /// The shortcut of each action, in the shape of `items`.
    #[prop(default)]
    pub shortcuts: Prop<Vec<Vec<SharedString>>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MenuBarVariant>,
}

/// What a [`MenuBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuBarEvent {
    /// An action was chosen: its menu and its index in the menu.
    #[args(menu, item)]
    Select(u32, u32),
}

/// A menu strip: with one menu open, the pointer over another name or Left and Right move the open menu across.
#[component]
pub fn MenuBar(props: MenuBarProps, cx: Scope<MenuBarEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == MenuBarVariant::Ink;
    let open = signal(None::<usize>);
    let count = move || props.menus.with(Vec::len);
    let step = move |e: &KeyEvent| {
        let (Some(at), n) = (open.get_untracked(), count()) else { return };
        match e.key.as_ref() {
            "ArrowRight" if n > 0 => open.set(Some((at + 1) % n)),
            "ArrowLeft" if n > 0 => open.set(Some((at + n - 1) % n)),
            _ => {}
        }
    };
    let menu = move |m: usize| {
        let on = move || open.get() == Some(m);
        let name = move || props.menus.with(|t| t.get(m).cloned().unwrap_or_default());
        let size = props.items.with(|t| t.get(m).map_or(0, Vec::len));
        let trigger = state_transition(nsh_base::button())
            .accessibility_label(move || Some(name()))
            .on_mouse_enter(move |_: &MouseEvent| {
                if open.get_untracked().is_some_and(|at| at != m) {
                    open.set(Some(m));
                }
            })
            .h(touch_height(size::CONTROL))
            .justify_center()
            .px(space::S3)
            .rounded(radius::KEY)
            .bg(move || match (on(), ink()) {
                (true, true) => color::accent(),
                (true, false) => color::foreground(),
                _ => AdaptiveColor::TRANSPARENT,
            })
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(name), text::LABEL).uppercase().text_color(move || match (on(), ink()) {
                (true, true) => color::accent_foreground(),
                (true, false) | (false, true) => color::background(),
                (false, false) => color::foreground(),
            }));
        nsh_base::menu()
            .open(move || Some(on()))
            .on_open_change(move |e: &nsh_base::MenuEvent| {
                if let nsh_base::MenuEvent::OpenChange(next, _) = e {
                    if *next {
                        open.set(Some(m));
                    } else if on() {
                        open.set(None);
                    }
                }
            })
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(space::S1)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .trigger(trigger)
            .child(view().min_w(space::S9 * 4.0).py(space::S1).on_key_down(step).children((0..size).map(move |i| {
                menu_item()
                    .label(move || props.items.with(|t| t.get(m).and_then(|row| row.get(i)).cloned().unwrap_or_default()))
                    .shortcut(move || props.shortcuts.with(|t| t.get(m).and_then(|row| row.get(i)).map(|s| SharedString::from(s.trim().to_string())).unwrap_or_default()))
                    .on_select(move || cx.emit(MenuBarEvent::Select(m as u32, i as u32)))
            })))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Menubar)
        .label(props.label)
        .w_full()
        .flex_row()
        .items_center()
        .gap(space::S1)
        .px(space::S2)
        .py(space::S1)
        .bg(move || if ink() { color::foreground() } else { color::card() })
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .child(dynamic(move || view().flex_row().flex_wrap().gap(space::S1).children((0..count()).map(menu))))
}
