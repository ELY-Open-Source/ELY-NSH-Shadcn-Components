//! 0168 MenuBar: an app's menus side by side, each dropping its actions with their shortcuts.

use std::collections::HashMap;

use nsh_core::{KeyEvent, prelude::*};

use crate::{
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        look::{popup_away, ringed, says, scrim_style, told},
        menu::{DROP, hugged, rows, surface},
        menu_item::menu_item,
        text::typeset,
    },
    tokens::{color, radius, shadow, size, space, stroke, text},
};

/// The look of a [`MenuBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MenuBarVariant {
    /// A bordered bar around the names.
    #[default]
    Default,
    /// The names alone, for a title bar or a header.
    Ghost,
}

/// The props of [`MenuBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuBarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the menus.
    #[prop(default)]
    pub menus: Prop<Vec<SharedString>>,
    /// The actions of each menu.
    #[prop(default)]
    pub items: Prop<Vec<Vec<SharedString>>>,
    /// The shortcut of each action, in the shape of `items`; an empty one shows none.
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

/// How far the names stand from the bar's edges.
const INSET: Points = space::S1;

/// A bar whose names scroll sideways where they do not fit; with one menu open, the pointer over another name or Left and Right open that one.
#[component]
pub fn MenuBar(props: MenuBarProps, cx: Scope<MenuBarEvent>) -> impl IntoElement {
    let ghost = move || props.variant.get() == MenuBarVariant::Ghost;
    let open = signal(None::<usize>);
    // The names, and the menu the arrow keys opened: the focus follows to its name.
    let (names, keyed) = (stored(HashMap::<usize, ElementRef>::new()), stored(None::<usize>));
    let acts = move |m: usize| props.items.with(|t| t.get(m).map_or_else(Vec::new, |row| (0..row.len()).filter(|i| says(&row[*i])).collect::<Vec<_>>()));
    let named = told(props.menus);
    let menus = computed(move || named.get().into_iter().filter(|m| !acts(*m).is_empty()).collect::<Vec<_>>());
    effect(move || {
        if open.get().is_some_and(|m| !menus.with(|t| t.contains(&m))) {
            open.set(None);
        }
    });
    // The menu `e` leads to from menu `at`, around the ends.
    let beside = move |at: usize, e: &KeyEvent| {
        let all = menus.get_untracked();
        let place = all.iter().position(|m| *m == at)?;
        match e.key.as_ref() {
            "ArrowRight" => Some(all[(place + 1) % all.len()]),
            "ArrowLeft" => Some(all[(place + all.len() - 1) % all.len()]),
            _ => None,
        }
    };
    let menu = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let m = index.get_untracked();
        let on = move || open.get() == Some(m);
        let name = move || props.menus.with(|t| t.get(m).cloned().unwrap_or_default());
        let node = element_ref();
        names.with(|n| n.insert(m, node));
        let button = nsh_base::button()
            .element_ref(&node)
            .accessibility_label(move || Some(name()))
            .on_mouse_enter(move |_: &MouseEvent| {
                if open.get_untracked().is_some_and(|at| at != m) {
                    open.set(Some(m));
                }
            })
            .h(touch_height(size::CONTROL_SMALL - INSET))
            .min_w(touch_min())
            .items_center()
            .justify_center()
            .px(space::S2)
            .rounded(radius::SM)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .text_color(color::foreground)
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .child(typeset(text(name).number_of_lines(1), text::LABEL));
        let action = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
            let i = index.get_untracked();
            let of = move |list: Prop<Vec<Vec<SharedString>>>| list.with(|t| t.get(m).and_then(|row| row.get(i)).cloned().unwrap_or_default());
            menu_item().label(move || of(props.items)).shortcut(move || of(props.shortcuts)).on_select(move || cx.emit(MenuBarEvent::Select(m as u32, i as u32)))
        };
        let actions = move || each(move || acts(m), |i: &usize| *i, action);
        let drop = nsh_base::menu()
            .open(move || Some(on()))
            .on_open_change(move |e: &nsh_base::MenuEvent| {
                if let nsh_base::MenuEvent::OpenChange(next, _) = e {
                    if *next {
                        open.set(Some(m));
                    } else if open.get_untracked() == Some(m) {
                        open.set(None);
                    }
                }
            })
            .on_open(move || {
                if keyed.replace(None) == Some(m) {
                    node.focus();
                }
            })
            .offset(DROP + INSET)
            .margin(space::S2)
            .popup_style(surface)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .backdrop_style(scrim_style)
            .trigger(state_transition(Styled::expanded(button, |s| s.bg(color::accent))))
            .child(
                rows()
                    .on_key_down(move |e: &KeyEvent| {
                        if let Some(next) = beside(m, e) {
                            keyed.replace(Some(next));
                            open.set(Some(next));
                        }
                    })
                    .child(actions()),
            );
        view()
            .on_key_down(move |e: &KeyEvent| {
                if open.get_untracked().is_none() && let Some(node) = beside(m, e).and_then(|next| names.with(|n| n.get(&next).copied())) {
                    node.focus();
                }
            })
            .child(drop)
    };
    let bar = view()
        .max_w(relative(1.0))
        .rounded(radius::MD)
        .style_when(move || !ghost(), |s| s.p(INSET - stroke::BORDER).border(stroke::BORDER).border_color(color::border).bg(color::background).shadow(shadow::XS))
        .child(scroll().horizontal().child(view().flex_row().items_center().gap(space::S1).child(each(move || menus.get(), |m: &usize| *m, menu))));
    hugged(bar).role(AccessibilityRole::Menubar).label(props.label).style_when(move || menus.with(Vec::is_empty), |s| s.hidden())
}
