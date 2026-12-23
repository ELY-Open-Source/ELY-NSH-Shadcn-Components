//! 0035 ListBox: an always-open list of options under group headings, the chosen row in ink with a check (reference image 3 DROPDOWN open list).

use nsh_base::{SelectItem, SelectValue, TreeEntry, TreeItem};
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        select::row,
        text_field::{caption, field_height},
    },
    tokens::{color, radius, space, stroke},
};

/// The look of a [`ListBox`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ListBoxVariant {
    /// A card in a 2 pt ink frame.
    #[default]
    Outline,
    /// Rows on the page, hairlines above and below.
    Quiet,
}

/// The props of [`ListBox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ListBoxProps {
    /// The heading above the list, shown upper case; screen readers name the list by it.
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
    /// The row height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; drawn gray.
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

/// Rows shown before the list scrolls.
const ROWS: f32 = 6.0;
/// Theme colors of a row by state, with its check shown only while chosen.
const LIST_ROW: &str = "group text-card-foreground focus:bg-muted aria-selected:bg-primary aria-selected:text-primary-foreground disabled:text-muted-foreground";
/// The check's visibility by its row's state.
const CHECK: &str = "opacity-0 group-selected:opacity-100";
/// The id prefix of a group heading row, which no option value starts with.
const GROUP: &str = "\u{1}";

/// The options as rows, each group under a heading row that takes no choice.
fn grouped(items: &[SelectItem]) -> Vec<TreeItem> {
    let mut rows: Vec<TreeItem> = Vec::new();
    for item in items {
        let leaf = TreeItem::new(item.value.clone(), item.title.clone());
        match &item.group {
            Some(group) => match rows.last_mut().filter(|r| r.label == *group && r.id.starts_with(GROUP)) {
                Some(heading) => heading.children.push(leaf),
                None => {
                    let mut heading = TreeItem::new(format!("{GROUP}{group}"), group.clone());
                    heading.disabled = true;
                    heading.children.push(leaf);
                    rows.push(heading);
                }
            },
            None => rows.push(leaf),
        }
    }
    rows
}

/// A scrolling, virtualized list: arrows, Home, End and typeahead move the choice; only the rows in view exist.
#[component]
pub fn ListBox(props: ListBoxProps, cx: Scope<ListBoxEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let quiet = move || variant.get() == ListBoxVariant::Quiet;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let rows = computed(move || props.items.with(|items| grouped(items)));
    let open = computed(move || rows.with(|r| r.iter().filter(|i| i.id.starts_with(GROUP)).map(|i| i.id.clone()).collect::<Vec<_>>()));
    let list = dynamic(move || {
        let at = size.get();
        let line = touch_height(field_height(at));
        nsh_base::tree()
            .items(move || rows.get())
            .expanded(move || Some(open.get()))
            .selected(move || SelectValue::Controlled(chosen.get()))
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .h(line * ROWS)
            .item_class(LIST_ROW)
            .item_style(move |s| row(s, at))
            .render_item(|e: &TreeEntry| {
                if e.folder {
                    view()
                        .w_full()
                        .self_stretch()
                        .justify_end()
                        .pb(space::S1)
                        .border_b(stroke::BORDER)
                        .border_color(color::border)
                        .child(text(e.label.clone()).number_of_lines(1).text_color(color::muted_foreground))
                        .into_element()
                } else {
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .w_full()
                        .child(text(e.label.clone()).number_of_lines(1).flex_grow(1.0))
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
    view().gap(space::S1).child(caption(text(props.label).number_of_lines(1))).child(state_transition(
        view()
            .rounded(move || if quiet() { radius::NONE } else { radius::MD })
            .border(move || if quiet() { space::S0 } else { stroke::BORDER })
            .border_y(move || if quiet() { stroke::BORDER } else { stroke::BORDER })
            .border_color(move || if props.disabled.get() { color::muted_foreground() } else if quiet() { color::border() } else { color::foreground() })
            .bg(move || if quiet() { color::background() } else { color::card() })
            .overflow_hidden()
            .focus_within(|s| s.border_color(color::ring))
            .child(list),
    ))
}
