//! 0167 Menu: grouped actions that drop from a key, each with its shortcut; held or right-clicked on an area it is the context menu (reference image 3 DROPDOWN, image 2 module labels).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    MenuItemVariant, Size, menu_item,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon::{IconGlyph, icon}, select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Menu`]; `button` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MenuVariant {
    /// Drops from a framed key named `trigger`.
    #[default]
    Button,
    /// Alias 0169 ContextMenu: opens on a right click, a held finger or the menu key over a dashed area that shows `trigger`.
    Context,
}

/// The props of [`Menu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The key's name, or the hint on the context area.
    #[prop(default)]
    pub trigger: Prop<SharedString>,
    /// The group headings; an empty heading draws a rule only.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The actions of each group.
    #[prop(default)]
    pub items: Prop<Vec<Vec<SharedString>>>,
    /// The shortcut of each action, in the shape of `items`.
    #[prop(default)]
    pub shortcuts: Prop<Vec<Vec<SharedString>>>,
    /// The actions shown but not available, by name.
    #[prop(default)]
    pub disabled: Prop<Vec<SharedString>>,
    /// The actions that destroy, by name, drawn red.
    #[prop(default)]
    pub danger: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MenuVariant>,
}

/// What a [`Menu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuEvent {
    /// An action was chosen: its group and its index in the group.
    #[args(group, item)]
    Select(u32, u32),
}

/// A menu: the key's chevron turns as the panel drops, each row slides its vermilion tick in under the pointer.
#[component]
pub fn Menu(props: MenuProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let open = signal(false);
    let turn = animated_value(0.0);
    effect(move || animate(&turn, if open.get() { std::f32::consts::PI } else { 0.0 }, motion::BASE, motion::OUT));
    let context = move || props.variant.get() == MenuVariant::Context;
    let rows = move || {
        view().min_w(space::S9 * 4.0).py(space::S1).children((0..props.groups.with(Vec::len)).map(move |g| {
            let heading = move || props.groups.with(|t| t.get(g).cloned().unwrap_or_default());
            let count = props.items.with(|t| t.get(g).map_or(0, Vec::len));
            view()
                .accessible(true)
                .role(AccessibilityRole::Group)
                .label(heading)
                .border_t(if g > 0 { stroke::HAIRLINE } else { space::S0 })
                .border_color(color::border)
                .child(typeset(text(heading), text::MICRO).uppercase().px(space::S3).pt(space::S2).pb(space::S1).text_color(color::muted_foreground).style_when(move || heading().is_empty(), |s| s.hidden()))
                .children((0..count).map(move |i| {
                    let name = move || props.items.with(|t| t.get(g).and_then(|row| row.get(i)).cloned().unwrap_or_default());
                    menu_item()
                        .label(name)
                        .shortcut(move || props.shortcuts.with(|t| t.get(g).and_then(|row| row.get(i)).map(|s| SharedString::from(s.trim().to_string())).unwrap_or_default()))
                        .disabled(move || props.disabled.with(|d| d.contains(&name())))
                        .variant(move || if props.danger.with(|d| d.contains(&name())) { MenuItemVariant::Destructive } else { MenuItemVariant::Plain })
                        .on_select(move || cx.emit(MenuEvent::Select(g as u32, i as u32)))
                }))
        }))
    };
    let follow = move |e: &nsh_base::MenuEvent| {
        if let nsh_base::MenuEvent::OpenChange(next, _) = e {
            open.set(*next);
        }
    };
    let key = move || {
        state_transition(nsh_base::button())
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .gap(space::S2)
        .self_start()
        .h(touch_height(size::CONTROL))
        .px(space::S3)
        .rounded(radius::KEY)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if open.get() { color::muted() } else { color::card() })
        .hover(|s| s.bg(color::muted))
        .focus_visible(|s| s.border_color(color::ring))
        .child(typeset(text(props.trigger), text::LABEL).uppercase().text_color(color::foreground))
        .child(view().bind_transform(TransformKind::Rotate, &turn).child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small)))
    };
    let area = move || {
        view()
        .accessible(true)
        .focusable(true)
        .role(AccessibilityRole::Button)
        .label(props.label)
        .min_h(size::CONTROL * 3.0)
        .p(space::S4)
        .justify_center()
        .items_center()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_dashed()
        .border_color(move || if open.get() { color::accent() } else { color::foreground() })
        .bg(color::muted)
        .focus_visible(|s| s.border_color(color::ring))
        .child(typeset(text(props.trigger), text::BODY).text_center().px(space::S2).bg(color::card).text_color(color::foreground))
    };
    view().w_full().child(dynamic(move || {
        if context() {
            nsh_base::context_menu()
                .offset(space::S1)
                .popup_style(popup)
                .popup_starting_style(popup_away)
                .popup_ending_style(popup_away)
                .on_open_change(move |e: &nsh_base::ContextMenuEvents| {
                    if let nsh_base::ContextMenuEvents::OpenChange(next, _) = e {
                        open.set(*next);
                    }
                })
                .trigger(area())
                .child(rows())
                .into_element()
        } else {
            nsh_base::menu()
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(space::S1)
                .popup_style(popup)
                .popup_starting_style(popup_away)
                .popup_ending_style(popup_away)
                .on_open_change(follow)
                .trigger(key())
                .child(rows())
                .into_element()
        }
    }))
}
