//! 0037 TreeSelect: a field box that drops a tree; folders fold open, a leaf is the value (reference image 3 DROPDOWN, image 6 signal tree).

use nsh_base::{SelectValue, TreeEntry, TreeItem};
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::{duration, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        select::{ROW, glyph_size, turn, popup, popup_away, row},
        text_field::{caption, entry_type, field_height},
    },
    tokens::{color, motion, radius, space, stroke},
};

/// The props of [`TreeSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeSelectProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The tree: items with the items under them.
    #[prop(default)]
    pub items: Prop<Vec<TreeItem>>,
    /// The chosen leaf's id; the field keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The box and row height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TreeSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeSelectEvent {
    /// Another leaf was chosen: its id.
    Change(String),
}

/// Rows shown before the tree scrolls.
const ROWS: f32 = 6.0;
/// A folder chevron's turn by its row's state.
const FOLD: &str = "group-aria-expanded:rotate-90";
/// Theme colors of a tree row by state.
const TREE_ROW: &str = "group";

/// The label of the item `id` in `items`, at any depth.
pub(crate) fn find(items: &[TreeItem], id: &str) -> Option<TreeItem> {
    items.iter().find_map(|i| if i.id == id { Some(i.clone()) } else { find(&i.children, id) })
}

/// The ids of the items above the item of `id`, outermost first; empty when no item has it.
fn above(items: &[TreeItem], id: &str) -> Vec<SharedString> {
    items
        .iter()
        .find_map(|i| {
            if i.children.iter().any(|c| c.id == id) {
                return Some(vec![i.id.clone()]);
            }
            let mut up = above(&i.children, id);
            (!up.is_empty()).then(|| {
                up.insert(0, i.id.clone());
                up
            })
        })
        .unwrap_or_default()
}

/// The field box look on a press target at `size`: the ring while `open`, gray and hairline while `disabled`.
pub(crate) fn picker<E: Styled>(element: E, size: Size, open: Signal<bool>, disabled: Prop<bool>) -> E {
    state_transition(element)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(touch_height(field_height(size)))
        .px(if size == Size::Small { space::S2 } else { space::S3 })
        .rounded(radius::MD)
        .border(move || if disabled.get() { stroke::BORDER } else { stroke::BORDER })
        .border_color(move || if disabled.get() { color::muted_foreground() } else if open.get() { color::ring() } else { color::input() })
        .bg(move || if disabled.get() { color::background() } else { color::card() })
}

/// Entry type at `size` filling the box row: muted while `empty`, gray while `disabled`.
pub(crate) fn shown<E: Styled>(element: E, size: Size, empty: impl Fn() -> bool + 'static, disabled: Prop<bool>) -> E {
    let entry = entry_type(size);
    element
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .font_family(entry.font)
        .text_size(entry.size)
        .text_color(move || if disabled.get() { color::muted_foreground() } else if empty() { color::muted_foreground() } else { color::card_foreground() })
}

/// A drop-down tree: arrows walk and fold it without choosing; Return or a press on a leaf chooses it and closes the list.
#[component]
pub fn TreeSelect(props: TreeSelectProps, cx: Scope<TreeSelectEvent>) -> impl IntoElement {
    let size = props.size;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let open = signal(false);
    let title = computed(move || chosen.get().and_then(|id| props.items.with(|items| find(items, &id))).map(|i| i.label));
    let choose = move |id: &SharedString| {
        let leaf = props.items.with_untracked(|items| find(items, id)).is_some_and(|i| i.children.is_empty() && !i.expandable);
        if leaf {
            chosen.set(Some(id.clone()));
            open.set(false);
            cx.emit(TreeSelectEvent::Change(id.to_string()));
        }
    };
    let list = dynamic(move || {
        let at = size.get();
        let line = touch_height(field_height(at));
        let trigger = picker(nsh_base::button(), at, open, props.disabled)
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .focus(|s| s.border_color(color::ring))
            .child(shown(text(move || title.get().unwrap_or_else(|| props.placeholder.get())).number_of_lines(1), at, move || title.with(Option::is_none), props.disabled))
            .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(move || glyph_size(size.get()))));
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
                nsh_base::tree()
                    .items(props.items)
                    .selected(move || SelectValue::Controlled(chosen.get()))
                    .default_expanded(move || chosen.get().map(|id| props.items.with(|items| above(items, &id))).unwrap_or_default())
                    .reveal(true)
                    .accessibility_label(move || Some(props.label.get()))
                    .w(line * ROWS)
                    .h(line * ROWS)
                    .item_class(Some(SharedString::from(format!("{TREE_ROW} {ROW}"))))
                    .item_style(move |s| row(s, at))
                    .render_item(move |e: &TreeEntry| {
                        let id = e.id.clone();
                        let content = view()
                            .flex_row()
                            .items_center()
                            .gap(space::S1)
                            .pl(space::S4 * e.depth as f32)
                            .child(if e.folder {
                                view()
                                    .app_class(Some(SharedString::from(FOLD)))
                                    .transition_transform()
                                    .duration(duration(motion::FAST))
                                    .child(icon().glyph(IconGlyph::ArrowRight).variant(IconVariant::Muted).size(Size::Small))
                                    .into_element()
                            } else {
                                view().w(space::S4).into_element()
                            })
                            .child(text(e.label.clone()).number_of_lines(1));
                        if e.folder { content } else { content.on_press(move |_: &PressEvent| choose(&id)) }
                    })
                    .on_action(move |id: &SharedString| choose(id)),
            )
    });
    view().gap(space::S1).child(caption(text(props.label).number_of_lines(1))).child(list)
}
