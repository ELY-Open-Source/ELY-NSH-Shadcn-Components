//! 0029 Combobox: a field box that filters its drop-down list as it is typed in (reference image 3 TEXTFIELD with DROPDOWN).

use nsh_base::{SelectEntry, SelectItem};
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        select::{ROW, glyph_size, turn, heading, popup, popup_away, row},
        text_field::{caption, entry_type, field_box, field_height},
    },
    tokens::{color, space, text},
};

/// The props of [`Combobox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComboboxProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The choices, in order, each with its group heading if any.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// The chosen item's value; the field keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// Shown while the box is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The list's line while no item matches what is typed.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No typing, no opening; drawn gray with a dashed border.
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

/// A labeled field that narrows its list to the rows matching what is typed; the chosen title fills the box.
#[component]
pub fn Combobox(props: ComboboxProps, cx: Scope<ComboboxEvent>) -> impl IntoElement {
    let size = props.size;
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let open = signal(false);
    let list = dynamic(move || {
        let at = size.get();
        let entry = entry_type(at);
        let label = text::LABEL;
        let glyph = side(Size::Small);
        let field = nsh_base::combobox()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .flex_grow(1.0)
            .h_full()
            .disabled(props.disabled)
            .items(props.items)
            .value(move || Some(chosen.get().into_iter().collect::<Vec<_>>()))
            .placeholder(move || Some(props.placeholder.get()))
            .accessibility_label(move || Some(props.label.get()))
            .offset(space::S1)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .backdrop_style(|s| s.bg(color::background).opacity(0.6))
            .item_class(ROW)
            .item_style(move |s| row(s, at))
            .group_style(heading)
            .input_style(move |s| {
                s.flex_grow(1.0)
                    .min_w(space::S0)
                    .h_full()
                    .font_family(entry.font)
                    .text_size(entry.size)
                    .text_color(color::card_foreground)
                    .placeholder_color(color::muted_foreground)
                    .caret_color(color::ring)
            })
            .prefix(
                icon()
                    .glyph(IconGlyph::Search)
                    .variant(IconVariant::Muted)
                    .size(Size::Small),
            )
            .trigger_button(
                view()
                    .hit_slop(touch_slop(nsh_core::Size::new(glyph, glyph)))
                    .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(move || glyph_size(size.get())))),
            )
            .empty(
                text(props.empty)
                    .px(space::S3)
                    .py(space::S3)
                    .font_family(label.font)
                    .text_size(label.size)
                    .text_color(color::muted_foreground)
                    .uppercase(),
            )
            .render_item(|e: &SelectEntry| text(e.title.clone()).number_of_lines(1))
            .on_open_change(move |e: &nsh_base::ComboboxEvent| {
                if let nsh_base::ComboboxEvent::OpenChange(next, _) = e {
                    open.set(*next);
                }
            })
            .on_query_change(move |query: &SharedString| {
                cx.emit(ComboboxEvent::Query(query.to_string()))
            })
            .on_change(move |value: &Vec<SharedString>| {
                let next = value.first().cloned();
                chosen.set(next.clone());
                cx.emit(ComboboxEvent::Change(
                    next.as_deref().unwrap_or_default().to_string(),
                ));
            });
        field_box(view(), size, Prop::from(false), props.disabled)
            .h(touch_height(field_height(at)))
            .child(field)
    });
    view()
        .gap(space::S1)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(list)
}
