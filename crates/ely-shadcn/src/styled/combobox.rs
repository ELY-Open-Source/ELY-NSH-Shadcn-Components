//! 0029 Combobox: one value from a list that is searched, dropped below a box like a select's.

use std::rc::Rc;

use nsh_base::{CommandApi, CommandEntry, CommandItem, SelectItem};
use nsh_core::{
    AccessibilityValue,
    element::ElementTarget,
    keymap::{OverFocused, When},
    prelude::*,
};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        look::{heading, popup, popup_away, row, row_states, says, scrim_style, turn},
        search_field::search_row,
        text::typeset,
        text_field::{caption, entry_type, field_box, field_height},
        tree_select::{ROWS, row_height},
    },
    tokens::{color, space, text},
};

/// The props of [`Combobox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxProps {
    /// The label above the box; screen readers name the box and its list by it.
    pub label: Prop<SharedString>,
    /// The choices, in order, each with its group heading if any.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// The chosen item's value; the box keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Shown in the search row over the list while nothing is typed; screen readers name the row by it, by `label` without it.
    #[prop(default)]
    pub search: Prop<SharedString>,
    /// The list's line while no item matches what is typed.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Combobox`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComboboxEvent {
    /// The chosen value changed: the new value.
    Change(String),
    /// The user typed: the query.
    Query(String),
}

/// A searched list that opens from a trigger: a popup as wide as the box around it, or a sheet on touch screens.
#[derive(Clone)]
pub(crate) struct Finder {
    /// Whether the list shows.
    pub(crate) open: Signal<bool>,
    /// What screen readers call the trigger and the list.
    pub(crate) label: Prop<SharedString>,
    /// The search row's placeholder.
    pub(crate) search: Prop<SharedString>,
    /// The line while nothing matches.
    pub(crate) empty: Prop<SharedString>,
    /// The choices.
    pub(crate) items: Prop<Vec<CommandItem>>,
    /// The ids of the chosen ones.
    pub(crate) chosen: Prop<Vec<SharedString>>,
    /// Several can be chosen: the list stays open on a choice.
    pub(crate) many: bool,
    /// The height of the box and the rows.
    pub(crate) size: Prop<Size>,
    /// No opening.
    pub(crate) disabled: Prop<bool>,
    /// What an item's row shows before its check.
    pub(crate) row: Rc<dyn Fn(&CommandEntry) -> AnyElement>,
    /// An item was chosen: its id.
    pub(crate) choose: Rc<dyn Fn(&SharedString)>,
    /// The user typed: the query.
    pub(crate) typed: Rc<dyn Fn(&str)>,
    /// Delete or Backspace was pressed on the closed trigger.
    pub(crate) erase: Rc<dyn Fn()>,
}

impl Finder {
    /// The box of a trigger with one choice: `words`, or `placeholder` muted while there are none, then `rest` and a chevron.
    pub(crate) fn trigger(&self, words: impl Fn() -> Option<SharedString> + Copy + 'static, placeholder: Prop<SharedString>, rest: Vec<AnyElement>) -> View {
        let (size, open) = (self.size, self.open);
        field_box(view(), size, Prop::from(false), self.disabled)
            .h(move || touch_height(field_height(size.get())))
            .style_when(open, |s| s.border_color(color::ring))
            .child(
                text(move || words().unwrap_or_else(|| placeholder.get()))
                    .number_of_lines(1)
                    .flex_1()
                    .font_family(text::INPUT.font)
                    .text_size(move || entry_type(size.get()).size)
                    .line_height(text::INPUT.line_height)
                    .text_color(move || if words().is_some() { color::foreground() } else { color::muted_foreground() }),
            )
            .children(rest)
            .child(chevron(open))
    }

    /// `trigger`, which reads as `reading`, with its list under `around` and as wide (else under itself): a press, the arrows and typing open it, Escape, Cmd or Ctrl with Return and a choice close it and give the focus back.
    pub(crate) fn present(self, trigger: View, reading: impl Fn() -> SharedString + 'static, around: Option<(ElementRef, Signal<Points>)>) -> View {
        let Self { open, label, disabled, .. } = self;
        let query = signal(String::new());
        let focused = signal(false);
        let width = around.map_or_else(|| signal(px(0.0)), |(_, width)| width);
        let flip = move |next: bool| {
            if next {
                query.set(String::new());
            }
            open.set(next);
        };
        effect(move || {
            if disabled.get() {
                open.set(false);
            }
        });
        let (typed, erase) = (self.typed.clone(), self.erase.clone());
        effect(move || {
            if !focused.get() || open.get() || disabled.get() {
                return;
            }
            let keys = KeyOptions { when: When::NotEditing, for_focus: true, ..KeyOptions::default() };
            for key in ["down", "up"] {
                on_key_with(key, keys, move |_| flip(true));
            }
            for key in ["delete", "backspace"] {
                let erase = erase.clone();
                on_key_with(key, keys, move |_| erase());
            }
            let typed = typed.clone();
            on_key_char(KeyOptions::default(), move |c| {
                query.set(c.to_string());
                open.set(true);
                typed(c);
            });
        });
        let trigger = trigger
            .role(AccessibilityRole::Combobox)
            .label(label)
            .accessibility_value(move || Some(AccessibilityValue { text: Some(reading().as_ref().into()), ..AccessibilityValue::default() }))
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false));
        let content = move || self.list(query);
        if !is_desktop() {
            let trigger = trigger.accessibility_state(move || AccessibilityState { expanded: Some(open.get()), has_popup: true, disabled: disabled.get(), ..AccessibilityState::default() }).on_press(move || flip(true));
            let sheet = nsh_base::sheet()
                .open(move || Some(open.get()))
                .on_open_change(move |e: &nsh_base::SheetEvent| {
                    if let nsh_base::SheetEvent::OpenChange(next, _) = e {
                        flip(*next);
                    }
                })
                .auto_focus(false)
                .accessibility_label(move || Some(label.get()))
                .popup_style(|s| popup(s).p(space::S0))
                .backdrop_style(scrim_style)
                .child(dynamic(content));
            return view().child(trigger).child(sheet);
        }
        let trigger = if around.is_some() { trigger } else { trigger.on_layout(move |b: &Bounds<Points>| width.set(b.size.width)) };
        view().child(
            nsh_base::popover()
                .open(move || Some(open.get()))
                .on_open_change(move |e: &nsh_base::PopoverEvent| {
                    if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                        flip(*next);
                    }
                })
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(space::S1)
                .popup_style(move |s| popup(s).p(space::S0).w(move || width.get()))
                .popup_starting_style(popup_away)
                .popup_ending_style(popup_away)
                .anchor(around.and_then(|(anchor, _)| Option::<ElementTarget>::from(anchor)))
                .trigger(trigger)
                .child(dynamic(content)),
        )
    }

    /// The search row over the rows, a check at the right of each chosen one; the first chosen is highlighted as it opens.
    fn list(&self, query: Signal<String>) -> AnyElement {
        let Self { open, label, search, empty, items, chosen, many, size, .. } = *self;
        let (row_of, choose, typed) = (self.row.clone(), self.choose.clone(), self.typed.clone());
        let at = size.get_untracked();
        let list = component_ref::<nsh_base::Command>();
        if query.with_untracked(String::is_empty) {
            request_animation_frame(move |_| {
                if let (Some(api), Some(id)) = (list.api::<CommandApi>(), chosen.with_untracked(|c| c.first().cloned())) {
                    api.highlight(id.to_string());
                }
            });
        }
        for key in ["escape", "mod+enter"] {
            on_key_with(key, KeyOptions { when: When::Always, over_focused: OverFocused::Always, ..KeyOptions::default() }, move |_| open.set(false));
        }
        nsh_base::command()
            .component_ref(&list)
            .items(items)
            .separator(false)
            .query(move || Some(SharedString::from(query.get())))
            .placeholder(move || Some(search.get()))
            .accessibility_label(move || Some(label.get()))
            .search_accessibility_label(move || Some(if search.with(|s| s.trim().is_empty()) { label.get() } else { search.get() }))
            .auto_focus(is_desktop())
            .search_prefix(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small))
            .search_bar_style(move |s| search_row(s, size))
            .search_style(move |s| {
                let entry = entry_type(at);
                s.flex_1()
                    .min_w(space::S0)
                    .h_full()
                    .font_family(entry.font)
                    .text_size(entry.size)
                    .text_color(color::popover_foreground)
                    .placeholder_color(color::muted_foreground)
                    .caret_color(color::foreground)
            })
            .list_style(move |s| s.p(space::S1).max_h(touch_height(row_height(at)) * ROWS + space::S1 * 2.0))
            .item_class(Some(row_states()))
            .item_style(move |s| row(s, at))
            .group_style(heading)
            .empty(typeset(text(empty), text::BODY).py(space::S6).text_center().text_color(color::muted_foreground))
            .render_item(move |e: &CommandEntry| {
                let id = e.id.clone();
                let on = move || chosen.with(|c| c.contains(&id));
                let check = view().w(side(Size::Small)).child(dynamic(move || on().then(|| icon().glyph(IconGlyph::Check).size(Size::Small))));
                view().flex_1().flex_row().items_center().gap(space::S2).child(row_of(e)).child(check)
            })
            .on_query_change(move |q: &SharedString| {
                query.set(q.to_string());
                typed(q);
            })
            .on_select(move |id: &SharedString| {
                open.set(many);
                choose(id);
            })
            .into_element()
    }
}

/// The chevron of a box that opens a list, turned while it is `open`.
pub(crate) fn chevron(open: Signal<bool>) -> View {
    turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small))
}

/// The `items` with a title for a searched list, with their groups.
pub(crate) fn commands(items: Prop<Vec<SelectItem>>) -> Prop<Vec<CommandItem>> {
    let command = |i: &SelectItem| {
        let item = CommandItem::new(i.value.clone(), i.title.clone()).disabled(i.disabled);
        match &i.group {
            Some(group) => item.group(group.clone()),
            None => item,
        }
    };
    Prop::bind(move || items.with(|items| items.iter().filter(|i| says(&i.title)).map(command).collect::<Vec<_>>()))
}

/// The row of an item that shows its title only.
pub(crate) fn title_row(e: &CommandEntry) -> AnyElement {
    typeset(text(e.label.clone()).number_of_lines(1), text::BODY).flex_1().into_element()
}

/// A labeled box whose list narrows to the rows matching what is typed; typing on the closed box opens it.
#[component]
pub fn Combobox(props: ComboboxProps, cx: Scope<ComboboxEvent>) -> impl IntoElement {
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let title = move || {
        let value = chosen.get()?;
        props.items.with(|items| items.iter().find(|i| i.value == value && says(&i.title)).map(|i| i.title.clone()))
    };
    let finder = Finder {
        open: signal(false),
        label: props.label,
        search: props.search,
        empty: props.empty,
        items: commands(props.items),
        chosen: Prop::bind(move || chosen.get().into_iter().collect()),
        many: false,
        size: props.size,
        disabled: props.disabled,
        row: Rc::new(title_row),
        choose: Rc::new(move |id: &SharedString| {
            if chosen.get_untracked().as_ref() != Some(id) {
                chosen.set(Some(id.clone()));
                cx.emit(ComboboxEvent::Change(id.to_string()));
            }
        }),
        typed: Rc::new(move |q: &str| cx.emit(ComboboxEvent::Query(q.to_string()))),
        erase: Rc::new(|| {}),
    };
    let trigger = finder.trigger(title, props.placeholder, vec![]);
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(finder.present(trigger, move || title().unwrap_or_else(|| props.placeholder.get()), None))
}
