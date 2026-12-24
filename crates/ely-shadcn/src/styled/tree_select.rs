//! 0037 TreeSelect: one leaf of a tree, dropped below a box like a select's; folders fold open.

use nsh_base::{SelectValue, TreeApi, TreeEntry, TreeItem};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{duration, state_transition},
    styled::{
        combobox::chevron,
        icon::{IconGlyph, IconVariant, icon},
        look::{dimmed, popup, popup_away, raised, ringed, row, row_states, says},
        search_field::inset,
        text::typeset,
        text_field::{caption, entry_type, field_height},
    },
    tokens::{color, motion, radius, shadow, size, space, stroke},
};

/// The props of [`TreeSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeSelectProps {
    /// The label above the box; screen readers name the box and its tree by it.
    pub label: Prop<SharedString>,
    /// The tree: items with the items under them.
    #[prop(default)]
    pub items: Prop<Vec<TreeItem>>,
    /// The chosen leaf's id; the box keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TreeSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeSelectEvent {
    /// Another leaf was chosen: its id.
    Change(String),
}

/// Rows a list shows before it scrolls; the last one is cut, so that the list is seen to go on.
pub(crate) const ROWS: f32 = 8.5;
/// A folder chevron's turn by its row's state.
const FOLD: &str = "group-aria-expanded:rotate-90";

/// The item of `id` in `items`, at any depth.
pub(crate) fn find(items: &[TreeItem], id: &str) -> Option<TreeItem> {
    items.iter().find_map(|i| if i.id == id { Some(i.clone()) } else { find(&i.children, id) })
}

/// The `items` with a name, at any depth; a branch left without any is still one.
pub(crate) fn worded(items: &[TreeItem]) -> Vec<TreeItem> {
    let item = |i: &TreeItem| {
        let mut kept = i.clone().expandable(branch(i));
        kept.children = worded(&i.children);
        kept
    };
    items.iter().filter(|i| says(&i.label)).map(item).collect()
}

/// Whether `item` holds others, or may.
pub(crate) fn branch(item: &TreeItem) -> bool {
    !item.children.is_empty() || item.expandable
}

/// The height of a list's row at `size`: 28, 32 or 36 pt; `touch_height` grows it on touch screens.
pub(crate) fn row_height(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL_SMALL - space::S1,
        Size::Default => size::CONTROL_SMALL,
        Size::Large => size::CONTROL,
    }
}

/// A row of a tree at `size`, its content as wide as the row.
pub(crate) fn tree_row(style: StyleRefinement, size: Size) -> StyleRefinement {
    row(style, size).flex_col().items_stretch().justify_center()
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

/// The look of a select's box on a button at `size`: its border in the ring color while `open`, faded while `disabled`.
pub(crate) fn picker<E: ComponentBuilder + Styled>(element: E, size: Size, open: Signal<bool>, disabled: Prop<bool>) -> E {
    state_transition(element)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(touch_height(field_height(size)))
        .px(inset(size))
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(move || if open.get() { color::ring() } else { color::input() })
        .bg(raised)
        .shadow(shadow::XS)
        .focus_visible(ringed)
        .style_when(move || disabled.get(), dimmed)
}

/// A labeled box that drops something to choose from.
#[derive(Clone, Copy)]
pub(crate) struct Dropper {
    /// The label above the box; screen readers name the box by it.
    pub(crate) label: Prop<SharedString>,
    /// Shown while nothing is chosen.
    pub(crate) placeholder: Prop<SharedString>,
    /// The height of the box.
    pub(crate) size: Prop<Size>,
    /// Whether the popup shows.
    pub(crate) open: Signal<bool>,
    /// No opening.
    pub(crate) disabled: Prop<bool>,
}

impl Dropper {
    /// The box showing `words`, and `content` in a popup below it, given the box's width.
    pub(crate) fn present(self, words: impl Fn() -> Option<SharedString> + Copy + 'static, content: impl Fn(Signal<Points>) -> AnyElement + Clone + 'static) -> View {
        let Self { label, placeholder, size, open, disabled } = self;
        effect(move || {
            if disabled.get() {
                open.set(false);
            }
        });
        let width = signal(px(0.0));
        let shown = move || words().unwrap_or_else(|| placeholder.get());
        let list = dynamic(move || {
            let at = size.get();
            let trigger = picker(nsh_base::button(), at, open, disabled)
                .disabled(disabled)
                .accessibility_label(move || Some(label.get()))
                .accessibility_hint(move || Some(shown()))
                .on_layout(move |b: &Bounds<Points>| width.set(b.size.width))
                .child(typeset(text(shown).number_of_lines(1), entry_type(at)).flex_1().text_color(move || if words().is_some() { color::foreground() } else { color::muted_foreground() }))
                .child(chevron(open));
            let content = content.clone();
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
                .popup_style(|s| popup(s).p(space::S0))
                .popup_starting_style(popup_away)
                .popup_ending_style(popup_away)
                .trigger(trigger)
                .child(dynamic(move || content(width)))
        });
        view().gap(space::S2).child(caption(text(label).number_of_lines(1))).child(list)
    }
}

/// Arrows walk the tree and fold it without choosing; Return or a press on a leaf chooses it and closes the popup.
#[component]
pub fn TreeSelect(props: TreeSelectProps, cx: Scope<TreeSelectEvent>) -> impl IntoElement {
    let (size, open) = (props.size, signal(false));
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let items = computed(move || props.items.with(|items| worded(items)));
    let choose = move |id: &SharedString| {
        if !items.with_untracked(|items| find(items, id)).is_some_and(|i| !branch(&i) && !i.disabled) {
            return;
        }
        open.set(false);
        if chosen.get_untracked().as_ref() != Some(id) {
            chosen.set(Some(id.clone()));
            cx.emit(TreeSelectEvent::Change(id.to_string()));
        }
    };
    let title = move || chosen.get().and_then(|id| items.with(|items| find(items, &id))).map(|i| i.label);
    let content = move |width: Signal<Points>| {
        let at = size.get_untracked();
        let start = chosen.get_untracked();
        // The row the keys are on, which is not yet a choice.
        let cursor = signal(start.clone());
        let tree = component_ref::<nsh_base::Tree>();
        request_animation_frame(move |_| {
            if let Some(api) = tree.api::<TreeApi>() {
                if let Some(id) = &start {
                    api.reveal_item(id.to_string());
                }
                if is_desktop() {
                    api.focus();
                }
            }
        });
        nsh_base::tree()
            .component_ref(&tree)
            .items(Prop::bind(move || items.get()))
            .selected(move || SelectValue::Controlled(cursor.get()))
            .on_selected_change(move |id: &SharedString| cursor.set(Some(id.clone())))
            .default_expanded(items.with_untracked(|items| cursor.get_untracked().map(|id| above(items, &id)).unwrap_or_default()))
            .reveal(true)
            .accessibility_label(move || Some(props.label.get()))
            .w(move || width.get() - stroke::BORDER * 2.0)
            .max_h(touch_height(row_height(at)) * ROWS + space::S1 * 2.0)
            .list_style(|s| s.p(space::S1))
            .item_class(Some(SharedString::from(format!("group hover:bg-accent {}", row_states()))))
            .item_style(move |s| tree_row(s, at).px(space::S0))
            .render_item(move |e: &TreeEntry| {
                let id = e.id.clone();
                let on = {
                    let id = id.clone();
                    move || chosen.with(|c| c.as_ref() == Some(&id))
                };
                let fold = view().w(space::S4).flex_shrink_0();
                let fold = if e.folder {
                    fold.app_class(Some(SharedString::from(FOLD))).transition_transform().duration(duration(motion::FAST)).child(icon().glyph(IconGlyph::ChevronRight).variant(IconVariant::Muted).size(Size::Small))
                } else {
                    fold
                };
                let content = view()
                    .h(touch_height(row_height(at)))
                    .flex_row()
                    .items_center()
                    .gap(space::S1_5)
                    .pl(space::S2 + space::S4 * e.depth as f32)
                    .pr(space::S2)
                    .child(fold)
                    .child(text(e.label.clone()).number_of_lines(1).flex_1())
                    .child(dynamic(move || on().then(|| icon().glyph(IconGlyph::Check).size(Size::Small))));
                if e.folder || e.disabled { content } else { content.focusable(false).on_press(move |_: &PressEvent| choose(&id)) }
            })
            .on_action(move |id: &SharedString| choose(id))
            .into_element()
    };
    Dropper { label: props.label, placeholder: props.placeholder, size, open, disabled: props.disabled }.present(title, content)
}
