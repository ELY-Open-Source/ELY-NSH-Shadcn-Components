//! 0134 SortMenu: a key that names the sort and its direction and drops the sort keys and the two directions (reference image 3 DROPDOWN, image 2 keys).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        select::{popup, popup_away},
        text::typeset,
        tree_select::picker,
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`SortMenu`]; `field` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SortMenuVariant {
    /// A field box naming the key.
    #[default]
    Field,
    /// A bare label key for toolbars.
    Bare,
}

/// Which way a [`SortMenu`] sorts; `ascending` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SortDirection {
    /// Smallest first.
    #[default]
    Ascending,
    /// Largest first.
    Descending,
}

/// The props of [`SortMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SortMenuProps {
    /// The label before the key's name, upper case.
    pub label: Prop<SharedString>,
    /// The sort keys.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// The chosen key's index; the menu keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The direction; kept like `value`.
    #[prop(default)]
    pub direction: Prop<SortDirection>,
    /// The ascending row's name.
    pub ascending: Prop<SharedString>,
    /// The descending row's name.
    pub descending: Prop<SharedString>,
    /// What screen readers hear on the key; `{name}` is the key, `{field}` the direction.
    pub trigger: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SortMenuVariant>,
}

/// What a [`SortMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SortMenuEvent {
    /// A key or a direction was chosen: the key's index and whether largest comes first.
    #[args(key, descending)]
    Change(u32, bool),
}

/// A row of the drop-down list.
#[derive(Clone, Copy)]
enum Pick {
    Key(u32),
    Up,
    Down,
}

/// A sort key; its arrow turns over `BASE` when the direction flips, the list drops one step in.
#[component]
pub fn SortMenu(props: SortMenuProps, cx: Scope<SortMenuEvent>) -> impl IntoElement {
    let bare = move || props.variant.get() == SortMenuVariant::Bare;
    let (key, down, open) = (signal(props.value.get_untracked()), signal(props.direction.get_untracked() == SortDirection::Descending), signal(false));
    effect(move || key.set(props.value.get()));
    effect(move || down.set(props.direction.get() == SortDirection::Descending));
    let angle = animated_value(if down.get_untracked() { 90.0 } else { -90.0 });
    effect(move || animate(&angle, if down.get() { 90.0 } else { -90.0 }, motion::BASE, motion::OUT));
    let name = move || props.keys.with(|k| k.get(key.get() as usize).cloned().unwrap_or_default());
    let way = move || if down.get() { props.descending.get() } else { props.ascending.get() };
    let choose = move |k: u32, d: bool| {
        key.set(k);
        down.set(d);
        open.set(false);
        cx.emit(SortMenuEvent::Change(k, d));
    };
    let on = move |pick: Pick| match pick {
        Pick::Key(k) => key.get() == k,
        Pick::Up => !down.get(),
        Pick::Down => down.get(),
    };
    let named = move |pick: Pick| match pick {
        Pick::Key(k) => props.keys.with(|keys| keys.get(k as usize).cloned().unwrap_or_default()),
        Pick::Up => props.ascending.get(),
        Pick::Down => props.descending.get(),
    };
    let row = move |pick: Pick| {
        state_transition(nsh_base::button())
            .selected(move || on(pick))
            .accessibility_label(move || Some(named(pick)))
            .on_press(move || match pick {
                Pick::Key(k) => choose(k, down.get_untracked()),
                Pick::Up => choose(key.get_untracked(), false),
                Pick::Down => choose(key.get_untracked(), true),
            })
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(touch_height(size::CONTROL))
            .px(space::S3)
            .text_color(color::card_foreground)
            .hover(|s| s.bg(color::muted))
            .focus(|s| s.bg(color::muted))
            .child(view().size(space::S2).bg(move || if on(pick) { color::accent() } else { AdaptiveColor::TRANSPARENT }))
            .child(typeset(text(move || named(pick)), text::LABEL))
    };
    let trigger = picker(nsh_base::button(), Size::Small, open, Prop::from(false))
        .accessibility_label(move || Some(SharedString::from(props.trigger.with(|t| t.replace("{name}", &name()).replace("{field}", &way())))))
        .style_when(bare, |s| s.border(space::S0).bg(AdaptiveColor::TRANSPARENT))
        .child(typeset(text(props.label), text::MICRO).uppercase().text_color(color::muted_foreground))
        .child(typeset(text(name).number_of_lines(1), text::LABEL).flex_shrink(1.0))
        .child(view().bind_transform(TransformKind::Rotate, &angle).child(icon().glyph(IconGlyph::ArrowRight).variant(IconVariant::Accent).size(Size::Small)));
    nsh_base::popover()
        .open(move || Some(open.get()))
        .on_open_change(move |e: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                open.set(*next);
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(space::S1)
        .popup_style(popup)
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .trigger(trigger)
        .child(
            view()
                .role(AccessibilityRole::Menu)
                .min_w(space::S9 * 3.0)
                .py(space::S1)
                .child(each(props.keys, SharedString::clone, move |_: ReadSignal<SharedString>, i: ReadSignal<usize>| row(Pick::Key(i.get_untracked() as u32))))
                .child(view().h(stroke::HAIRLINE).my(space::S1).bg(color::border))
                .child(row(Pick::Up))
                .child(row(Pick::Down)),
        )
}
