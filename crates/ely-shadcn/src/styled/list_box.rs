//! 0035 ListBox: a list of options that stays open, under group headings, the chosen row checked.

use nsh_base::{SelectItem, SelectValue, TreeEntry, TreeItem};
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        icon::{IconGlyph, icon},
        look::{dimmed, raised},
        text::typeset,
        text_field::caption,
        tree_select::{row_height, tree_row},
    },
    tokens::{TypeStyle, color, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`ListBox`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ListBoxVariant {
    /// Rows inside a border.
    #[default]
    Default,
    /// Rows straight on the page, for a panel that has its own border.
    Ghost,
}

/// The props of [`ListBox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListBoxProps {
    /// The heading above the list; screen readers name the list by it.
    pub label: Prop<SharedString>,
    /// The options, in order, each with its group heading if any.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// The chosen option's value; the list keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ListBoxVariant>,
    /// The row height: 28, 32 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ListBox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListBoxEvent {
    /// Another option was chosen: its value.
    Change(String),
    /// Return or a double press on an option: its value.
    Action(String),
}

/// Rows shown before the list scrolls; the last one is cut, so that the list is seen to go on.
const ROWS: f32 = 6.5;
/// The id prefix of a group heading row, which no option value starts with.
const GROUP: &str = "\u{1}";
/// The check's visibility by its row's state.
const CHECK: &str = "opacity-0 group-selected:opacity-100";

/// The classes of a row by state: shaded under a pointer, chosen, and with the keyboard on it, in a ring then.
fn states() -> SharedString {
    format!(
        "group text-foreground hover:bg-accent focus:bg-accent selected:bg-accent selected:text-accent-foreground selected:font-[{}] focus-visible:ring-[{}px] focus-visible:ring-ring/{}",
        text::LABEL.weight,
        stroke::RING.0,
        opacity::RING * 100.0
    )
    .into()
}

/// The options as rows, each group under a heading row that takes no choice.
fn grouped(items: &[SelectItem]) -> Vec<TreeItem> {
    let mut rows: Vec<TreeItem> = Vec::new();
    for item in items {
        let leaf = TreeItem::new(item.value.clone(), item.title.clone()).disabled(item.disabled);
        match &item.group {
            Some(group) => match rows.last_mut().filter(|r| r.label == *group && r.id.starts_with(GROUP)) {
                Some(heading) => heading.children.push(leaf),
                None => rows.push(TreeItem::new(format!("{GROUP}{}{group}", rows.len()), group.clone()).disabled(true).child(leaf)),
            },
            None => rows.push(leaf),
        }
    }
    rows
}

/// A list that scrolls; arrows, Home, End and typeahead move the choice; only the rows in view are made.
#[component]
pub fn ListBox(props: ListBoxProps, cx: Scope<ListBoxEvent>) -> impl IntoElement {
    let boxed = move || props.variant.get() == ListBoxVariant::Default;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let rows = computed(move || props.items.with(|items| grouped(items)));
    let open = computed(move || rows.with(|r| r.iter().filter(|i| i.id.starts_with(GROUP)).map(|i| i.id.clone()).collect::<Vec<_>>()));
    let list = dynamic(move || {
        let at = props.size.get();
        nsh_base::tree()
            .items(move || rows.get())
            .expanded(move || Some(open.get()))
            .selected(move || SelectValue::Controlled(chosen.get()))
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .max_h(touch_height(row_height(at)) * ROWS)
            .list_style(move |s| s.p(move || if boxed() { space::S1 } else { space::S0 }))
            .item_class(Some(states()))
            .item_style(move |s| tree_row(s, at))
            .render_item(|e: &TreeEntry| {
                if e.folder {
                    let heading = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
                    typeset(text(e.label.clone()).number_of_lines(1), heading).text_color(color::muted_foreground).into_element()
                } else {
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .style_when(e.disabled, dimmed)
                        .child(text(e.label.clone()).number_of_lines(1).flex_1())
                        .child(view().app_class(Some(SharedString::from(CHECK))).child(icon().glyph(IconGlyph::Check).size(Size::Small)))
                        .into_element()
                }
            })
            .on_selected_change(move |id: &SharedString| {
                chosen.set(Some(id.clone()));
                cx.emit(ListBoxEvent::Change(id.to_string()));
            })
            .on_action(move |id: &SharedString| cx.emit(ListBoxEvent::Action(id.to_string())))
    });
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        view()
            .style_when(boxed, |s| s.rounded(radius::LG).border(stroke::BORDER).border_color(color::input).bg(raised).shadow(shadow::XS).overflow_hidden())
            .style_when(move || props.disabled.get(), dimmed)
            .child(list),
    )
}
