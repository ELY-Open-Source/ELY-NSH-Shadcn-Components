//! 0027 Select: one value from a list that drops below its box, the chosen row checked.

use nsh_base::{SelectEntry, SelectItem, SelectValue};
use nsh_core::{keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{heading, popup, popup_away, raised, row, row_states, says, scrim_style, turn},
        text::typeset,
        text_field::{caption, entry_type, field_box, field_height},
    },
    tokens::{color, opacity, space, text},
};

/// The look of a [`Select`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SelectVariant {
    /// The field box; the list drops below it with its group headings and a clear button.
    #[default]
    Default,
    /// No box until a pointer is on it, for toolbars and table heads.
    Ghost,
    /// Alias 0028 NativeSelect: the list opens over the box at the chosen row, as the platform's pop-up button.
    Native,
}

/// The props of [`Select`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// The label above the box, not shown in the ghost look; screen readers name the select by it.
    pub label: Prop<SharedString>,
    /// The choices, in order, each with its group heading if any.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// The chosen item's value; the select keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call the clear button; empty, no clear button.
    #[prop(default)]
    pub clear: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SelectVariant>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Select`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    /// The chosen value changed: the new value, empty once cleared.
    Change(String),
}

/// A labeled drop-down: typeahead and arrows on the box, a sheet on touch screens.
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let (open, focused) = (signal(false), signal(false));
    let title = computed(move || {
        let value = chosen.get();
        props.items.with(|items| items.iter().find(|i| Some(&i.value) == value.as_ref() && says(&i.title)).map(|i| i.title.clone()))
    });
    let cleanable = move || variant.get() != SelectVariant::Native && !props.disabled.get() && !props.clear.with(|c| c.trim().is_empty());
    let full = move || cleanable() && title.with(Option::is_some);
    effect(move || {
        if props.disabled.get() {
            open.set(false);
        }
    });
    let choose = move |next: Option<SharedString>| {
        chosen.set(next.clone());
        cx.emit(SelectEvent::Change(next.as_deref().unwrap_or_default().to_string()));
    };
    effect(move || {
        if focused.get() && !open.get() && full() {
            for key in ["delete", "backspace"] {
                on_key_with(key, KeyOptions { when: When::NotEditing, for_focus: true, ..KeyOptions::default() }, move |_| choose(None));
            }
        }
    });
    let list = dynamic(move || {
        let at = size.get();
        let ghost = variant.get() == SelectVariant::Ghost;
        let trigger = field_box(view(), size, Prop::from(false), props.disabled)
            .h(touch_height(field_height(at)))
            .when(ghost, |v| v.border_color(|| AdaptiveColor::TRANSPARENT).bg(|| AdaptiveColor::TRANSPARENT).shadow_none().hover(|s| s.bg(color::accent)))
            .when(!ghost, |v| v.hover(|s| s.bg(|| AdaptiveColor { light: raised().light, dark: color::input().opacity(opacity::VEIL).dark })))
            .child(
                typeset(text(move || title.get().unwrap_or_else(|| props.placeholder.get())).number_of_lines(1), entry_type(at))
                    .flex_grow(1.0)
                    .flex_shrink(1.0)
                    .text_color(move || if title.with(Option::is_some) { color::foreground() } else { color::muted_foreground() }),
            )
            .child(dynamic(move || full().then(|| view().w(touch_height(space::S5)))))
            .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small)));
        nsh_base::select()
            .relative()
            // Room for a finger beside the clear button.
            .min_w(move || if full() { space::S8 + touch_height(space::S6) + touch_min() } else { space::S0 })
            .items(Prop::bind(move || props.items.with(|items| items.iter().filter(|i| says(&i.title)).cloned().collect::<Vec<_>>())))
            .value(move || SelectValue::Controlled(chosen.get()))
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .cover(move || Some(variant.get() == SelectVariant::Native))
            // Base would keep the button for a value whose item lost its name or is gone.
            .cleanable(full)
            .clear_button_accessibility_label(move || Some(props.clear.get()))
            .clear_button(icon().glyph(IconGlyph::Close).variant(IconVariant::Muted).size(Size::Small))
            .clear_button_style(move |s| s.absolute().top(space::S0).bottom(space::S0).right(space::S8).w(touch_height(space::S6)).items_center().justify_center())
            .offset(space::S1)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .backdrop_style(scrim_style)
            .item_class(Some(row_states()))
            .item_style(move |s| row(s, at))
            .group_style(heading)
            .render_item(move |e: &SelectEntry| {
                let value = e.value.clone();
                let on = move || chosen.with(|c| c.as_ref() == Some(&value));
                view()
                    .flex_1()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(typeset(text(e.title.clone()).number_of_lines(1), text::BODY).flex_1())
                    .child(dynamic(move || on().then(|| icon().glyph(IconGlyph::Check).size(Size::Small))))
            })
            .trigger(state_transition(trigger).on_focus(move || focused.set(true)).on_blur(move || focused.set(false)))
            .on_open_change(move |e: &nsh_base::SelectEvent| {
                if let nsh_base::SelectEvent::OpenChange(next, _) = e {
                    open.set(*next);
                }
            })
            .on_change(move |value: &Option<SharedString>| choose(value.clone()))
    });
    let named = move || variant.get() != SelectVariant::Ghost;
    view().gap(space::S2).child(dynamic(move || named().then(|| caption(text(props.label).number_of_lines(1))))).child(list)
}
