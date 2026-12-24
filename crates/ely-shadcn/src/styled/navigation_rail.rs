//! 0173 NavigationRail: the main destinations of an app in a narrow column at its side, its main action on top.

use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    styled::{
        button::button,
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{named, says, told},
        nav_item::{NavItemVariant, nav_item},
        side_bar::{faded_in, folder},
        tooltip::bubble,
    },
    tokens::{color, space, stroke},
};

/// The look of a [`NavigationRail`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NavigationRailVariant {
    /// Narrow at first: the names under their icons.
    #[default]
    Default,
    /// Wide at first: the names beside their icons.
    Expanded,
}

/// The props of [`NavigationRail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavigationRailProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The destinations.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The icon of each destination.
    #[prop(default)]
    pub glyphs: Prop<Vec<IconGlyph>>,
    /// The index of the destination the user is at.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The label of the main action's button, a plus alone while the rail is narrow; empty shows none.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// What screen readers call the button that widens and narrows the rail; empty shows none.
    #[prop(default)]
    pub menu: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NavigationRailVariant>,
}

/// What a [`NavigationRail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavigationRailEvent {
    /// A destination was chosen: its index.
    #[args(index)]
    Change(u32),
    /// The main action was pressed.
    Action,
}

/// The width of the rail with the names under the icons, and beside them: 80 and 224 pt.
const WIDTHS: (f32, f32) = (space::S16.0 * 1.25, space::S16.0 * 3.5);

/// A column of links that scrolls where it is short of room; screen readers hear which one is the current page.
#[component]
pub fn NavigationRail(props: NavigationRailProps, cx: Scope<NavigationRailEvent>) -> impl IntoElement {
    let wide = linked_signal(move || props.variant.get() == NavigationRailVariant::Expanded);
    let current = linked_signal(move || props.current.get());
    let item = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        nav_item()
            .label(move || props.items.with(|t| t.get(i).cloned().unwrap_or_default()))
            .glyph(move || props.glyphs.with(|g| g.get(i).copied()))
            .current(move || current.get() as usize == i)
            .variant(move || if wide.get() { NavItemVariant::Rail } else { NavItemVariant::Bar })
            .on_press(move || {
                current.set(i as u32);
                cx.emit(NavigationRailEvent::Change(i as u32));
            })
    };
    let places = told(props.items);
    let act = move || cx.emit(NavigationRailEvent::Action);
    let action = move || {
        dynamic(move || {
            if wide.get() {
                button().icon(IconGlyph::Plus).label(props.action).on_press(act).into_element()
            } else {
                icon_button().glyph(IconGlyph::Plus).label(props.action).variant(IconButtonVariant::Primary).tooltip(bubble(props.action, || false).placement(Placement::Right)).self_center().on_press(act).into_element()
            }
        })
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .h_full()
        .w(move || px(if wide.get() { WIDTHS.1 } else { WIDTHS.0 }))
        .flex_shrink(0.0)
        .overflow_hidden()
        .gap(space::S3)
        .p(space::S2)
        .bg(color::background)
        .border_r(stroke::BORDER)
        .border_color(color::border)
        .child(named(
            move || props.menu.get(),
            move || folder(move || props.menu.get(), move || wide.get(), move || wide.update(|w| *w = !*w)).self_start().style_when(move || !wide.get(), |s| s.self_center()),
        ))
        .child(when(move || props.action.with(|a| says(a)), action))
        .child(scroll().flex_1().child(dynamic(move || {
            wide.get();
            faded_in(view()).gap(space::S1).child(each(move || places.get(), |i: &usize| *i, item))
        })))
}
