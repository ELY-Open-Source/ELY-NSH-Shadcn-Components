//! 0167 Menu: grouped actions that drop from a button, each with its shortcut; over an area it is the context menu of a right click or a held finger.

use nsh_core::{element::StyleRefinement, platform::Idiom, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::state_transition,
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, IconVariant, icon},
        look::{heading, popup, popup_away, raised, ringed, row, says, scrim_style, turn},
        menu_item::{MenuItemVariant, menu_item},
        text::typeset,
    },
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`Menu`]; `button` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MenuVariant {
    /// Drops from a button named `trigger`.
    #[default]
    Button,
    /// Alias 0169 ContextMenu: opens on a right click, a held finger or the menu key over an area that shows `trigger`.
    Context,
}

/// The props of [`Menu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The button's label, or the hint in the context area.
    #[prop(default)]
    pub trigger: Prop<SharedString>,
    /// The headings of the groups; a group with an empty one or none is only set apart by a line.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The actions of each group.
    #[prop(default)]
    pub items: Prop<Vec<Vec<SharedString>>>,
    /// The shortcut of each action, in the shape of `items`; an empty one shows none.
    #[prop(default)]
    pub shortcuts: Prop<Vec<Vec<SharedString>>>,
    /// The names of the actions that cannot be chosen now.
    #[prop(default)]
    pub disabled: Prop<Vec<SharedString>>,
    /// The names of the actions that delete, in the destructive color.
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

/// The least width of a menu: 224 pt.
const WIDTH: f32 = space::S16.0 * 3.5;

/// The least height of a context area: 144 pt.
const AREA: f32 = space::S12.0 * 3.0;

/// The gap between a button and what drops from it.
pub(crate) const DROP: Points = space::S1;

/// Whether menus are sheets at the bottom of the screen, as NSH decides: on phones, and on tablets in a narrow window.
fn docked() -> bool {
    !is_desktop() && !(idiom() == Idiom::Pad && horizontal_size_class() == SizeClass::Regular)
}

/// The surface of a menu, without a padding: a popup at its button, or a sheet flush with the bottom of the screen.
pub(crate) fn surface(style: StyleRefinement) -> StyleRefinement {
    popup(style).p(space::S0).style_when(docked, |s| s.border_x(space::S0).border_b(space::S0).rounded_b(radius::NONE).rounded_t(radius::LG))
}

/// How far the rows of a menu stand from its edges.
fn inset() -> Points {
    if docked() { space::S2 } else { space::S1 }
}

/// What stands in the [`surface`] of a menu: its rows, clear of the home bar in a sheet.
pub(crate) fn rows() -> View {
    view().min_w(px(WIDTH)).p(inset).style_when(docked, |s| s.pb_safe_area_plus(space::S2))
}

/// A line between two groups of a menu, from edge to edge.
pub(crate) fn divider() -> impl IntoElement {
    nsh_base::menu_separator().h(stroke::BORDER).mx(|| -inset()).my(space::S1).bg(color::border)
}

/// `element` as wide as its content in a column, without leaving the middle of a row.
pub(crate) fn hugged(element: impl IntoElement) -> View {
    view().items_start().flex_shrink(1.0).min_h(auto()).child(element)
}

/// The look of a button that opens a popup: [`face`], shaded while the popup shows.
pub(crate) fn opener(button: nsh_base::ButtonElement, look: impl Fn() -> ButtonVariant + Copy + 'static) -> nsh_base::ButtonElement {
    Styled::expanded(face(button.min_w(touch_min()).flex_row().items_center().gap(space::S2), look), |s| s.bg(color::accent))
}

/// The chevron of an [`opener`], turned while `open`.
pub(crate) fn chevron(open: Signal<bool>) -> View {
    turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small))
}

/// A row of a menu that picks one of several: `name`, with a check at its end while `on`.
pub(crate) fn choice(name: impl Fn() -> SharedString + Copy + 'static, on: impl Fn() -> bool + Copy + 'static, choose: impl Fn() + 'static) -> nsh_base::MenuItemElement {
    let item = nsh_base::menu_item()
        .role(AccessibilityRole::MenuItemRadio)
        .checked(move || Some(on()))
        .accessibility_label(move || Some(name()))
        .on_select(choose)
        .style_with(|s| row(s, Size::Default))
        .text_color(color::popover_foreground)
        .hover(|s| s.bg(color::accent))
        .focus(|s| s.bg(color::accent))
        .child(text(name).number_of_lines(1).flex_1())
        .child(dynamic(move || on().then(|| icon().glyph(IconGlyph::Check).size(Size::Small))));
    state_transition(item)
}

/// A menu the arrow keys and typed letters move through; on phones a sheet that a swipe down closes.
#[component]
pub fn Menu(props: MenuProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let open = signal(false);
    let actions = move |g: usize| props.items.with(|t| t.get(g).map_or_else(Vec::new, |row| (0..row.len()).filter(|i| says(&row[*i])).collect::<Vec<_>>()));
    let filled = computed(move || (0..props.items.with(Vec::len)).filter(|g| !actions(*g).is_empty()).collect::<Vec<_>>());
    // Without an action there is nothing to open.
    effect(move || {
        if filled.with(Vec::is_empty) {
            open.set(false);
        }
    });
    let group = move |index: ReadSignal<usize>, place: ReadSignal<usize>| {
        let g = index.get_untracked();
        let title = move || props.groups.with(|t| t.get(g).cloned().unwrap_or_default());
        let action = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
            let i = index.get_untracked();
            let name = move || props.items.with(|t| t.get(g).and_then(|row| row.get(i)).cloned().unwrap_or_default());
            menu_item()
                .label(name)
                .shortcut(move || props.shortcuts.with(|t| t.get(g).and_then(|row| row.get(i)).cloned().unwrap_or_default()))
                .disabled(move || props.disabled.with(|d| d.contains(&name())))
                .variant(move || if props.danger.with(|d| d.contains(&name())) { MenuItemVariant::Destructive } else { MenuItemVariant::Default })
                .on_select(move || cx.emit(MenuEvent::Select(g as u32, i as u32)))
        };
        view()
            .role(AccessibilityRole::Group)
            .label(title)
            .child(dynamic(move || (place.get() > 0).then(divider)))
            .child(dynamic(move || says(&title()).then(|| text(title).number_of_lines(1).style_with(heading))))
            .child(each(move || actions(g), |i: &usize| *i, action))
    };
    let list = move || rows().child(each(move || filled.get(), |g: &usize| *g, group));
    let hinted = move || props.trigger.with(|t| says(t));
    let button = move || {
        opener(nsh_base::button(), || ButtonVariant::Outline)
            .accessibility_label(move || Some(props.label.get()))
            .hit_slop(touch_slop(nsh_core::Size::new(size::TOUCH_MIN, size::CONTROL)))
            .h(size::CONTROL)
            .pl(space::S4)
            .pr(space::S3)
            .max_w(relative(1.0))
            .child(when(hinted, move || text(props.trigger).number_of_lines(1).flex_shrink(1.0)))
            .child(chevron(open))
    };
    let area = move || {
        state_transition(view())
            .accessible(true)
            .focusable(true)
            .role(AccessibilityRole::Button)
            .label(props.label)
            .min_h(px(AREA))
            .p(space::S6)
            .items_center()
            .justify_center()
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(move || if open.get() { color::ring() } else { color::border() })
            .bg(raised)
            .focus_visible(ringed)
            .child(when(hinted, move || typeset(text(props.trigger), text::BODY).text_center().text_color(color::muted_foreground)))
    };
    when(move || !filled.with(Vec::is_empty), move || dynamic(move || {
        if props.variant.get() == MenuVariant::Context {
            nsh_base::context_menu()
                .offset(DROP)
                .margin(space::S2)
                .popup_style(surface)
                .popup_starting_style(popup_away)
                .popup_ending_style(popup_away)
                .backdrop_style(scrim_style)
                .on_open_change(move |e: &nsh_base::ContextMenuEvents| {
                    if let nsh_base::ContextMenuEvents::OpenChange(next, _) = e {
                        open.set(*next);
                    }
                })
                .trigger(area())
                .child(list())
                .into_element()
        } else {
            let menu = nsh_base::menu()
                .max_w(relative(1.0))
                .offset(DROP)
                .margin(space::S2)
                .popup_style(surface)
                .popup_starting_style(popup_away)
                .popup_ending_style(popup_away)
                .backdrop_style(scrim_style)
                .on_open_change(move |e: &nsh_base::MenuEvent| {
                    if let nsh_base::MenuEvent::OpenChange(next, _) = e {
                        open.set(*next);
                    }
                })
                .trigger(button())
                .child(list());
            hugged(menu).into_element()
        }
    }))
}
