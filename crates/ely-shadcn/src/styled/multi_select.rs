//! 0030 MultiSelect: several values from a list, each chosen one a key chip in the box (reference image 3 DROPDOWN, image 2 key caps).

use nsh_base::{SelectEntry, SelectItem};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        select::{ROW, glyph_size, turn, heading, popup, popup_away, row},
        text_field::{caption, entry_type, field_box, field_height},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The props of [`MultiSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MultiSelectProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The choices, in order, each with its group heading if any.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// The chosen items' values; the field keeps what is chosen until the app sets another list.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call a chip's remove key: `{item}` is the chip's title.
    #[prop(default)]
    pub remove: Prop<SharedString>,
    /// What screen readers call the key that clears every chip.
    #[prop(default)]
    pub clear: Prop<SharedString>,
    /// The chip and row height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`MultiSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MultiSelectEvent {
    /// The chosen values changed: all of them, in the order chosen.
    Change(Vec<String>),
}

/// The height of a chip at `size`.
fn chip_height(size: Size) -> Points {
    match size {
        Size::Small => space::S4,
        Size::Default => space::S5,
        Size::Large => size::CONTROL,
    }
}

/// A labeled box of chips: rows toggle in a list that stays open; a chip's key takes one out, the clear key all.
#[component]
pub fn MultiSelect(props: MultiSelectProps, cx: Scope<MultiSelectEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let open = signal(false);
    let report = move |next: Vec<SharedString>| {
        chosen.set(next.clone());
        cx.emit(MultiSelectEvent::Change(
            next.iter().map(ToString::to_string).collect(),
        ));
    };
    let title = move |value: &SharedString| {
        props.items.with(|items| {
            items
                .iter()
                .find(|i| &i.value == value)
                .map_or_else(|| value.clone(), |i| i.title.clone())
        })
    };
    let chip_type = move || {
        if size.get() == Size::Large {
            text::INPUT
        } else {
            text::BODY
        }
    };
    let glyph = side(Size::Small);
    let chips = move || {
        each(
            move || chosen.get(),
            SharedString::clone,
            move |value: ReadSignal<SharedString>, _index: ReadSignal<usize>| {
                let pop = animated_value(0.0);
                animate(&pop, 1.0, motion::FAST, motion::OUT);
                let name = move || title(&value.get());
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S1)
                    .pl(space::S2)
                    .pr(space::S1)
                    .h(move || chip_height(size.get()))
                    .rounded(radius::KEY)
                    .border(stroke::HAIRLINE)
                    .border_color(color::foreground)
                    .bg(color::primary)
                    .text_color(color::primary_foreground)
                    .font_family(move || chip_type().font)
                    .text_size(move || chip_type().size)
                    .bind_transform(TransformKind::Scale, &pop)
                    .child(text(name).number_of_lines(1))
                    .child(state_transition(
                        nsh_base::button()
                            .accessibility_label(move || {
                                Some(SharedString::from(
                                    props.remove.get().replace("{item}", &name()),
                                ))
                            })
                            .disabled(disabled)
                            .on_press(move || {
                                let gone = value.get_untracked();
                                report(
                                    chosen
                                        .get_untracked()
                                        .into_iter()
                                        .filter(|v| *v != gone)
                                        .collect(),
                                );
                            })
                            .hit_slop(touch_slop(nsh_core::Size::new(glyph, glyph)))
                            .rounded(radius::KEY)
                            .focus(|s| s.bg(color::ring))
                            .child(icon().glyph(IconGlyph::Close).size(Size::Small)),
                    ))
            },
        )
    };
    let list = dynamic(move || {
        let at = size.get();
        let entry = entry_type(at);
        nsh_base::combobox()
            .multiple(true)
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(space::S1)
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .min_w(space::S0)
            .py(space::S1)
            .disabled(disabled)
            .items(props.items)
            .value(move || Some(chosen.get()))
            .placeholder(move || {
                Some(if chosen.with(Vec::is_empty) {
                    props.placeholder.get()
                } else {
                    SharedString::default()
                })
            })
            .accessibility_label(move || Some(props.label.get()))
            .cleanable(true)
            .clear_button_accessibility_label(move || Some(props.clear.get()))
            .clear_button(
                icon()
                    .glyph(IconGlyph::Close)
                    .variant(IconVariant::Muted)
                    .size(Size::Small),
            )
            .clear_button_class("hover:text-foreground")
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
                    .min_w(space::S7)
                    .h(chip_height(at))
                    .font_family(entry.font)
                    .text_size(entry.size)
                    .text_color(color::card_foreground)
                    .placeholder_color(color::muted_foreground)
                    .caret_color(color::ring)
            })
            .prefix(view().flex_row().flex_wrap().gap(space::S1).child(chips()))
            .trigger_button(
                view()
                    .hit_slop(touch_slop(nsh_core::Size::new(glyph, glyph)))
                    .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(move || glyph_size(size.get())))),
            )
            .render_item(|e: &SelectEntry| text(e.title.clone()).number_of_lines(1))
            .on_open_change(move |e: &nsh_base::ComboboxEvent| {
                if let nsh_base::ComboboxEvent::OpenChange(next, _) = e {
                    open.set(*next);
                }
            })
            .on_change(move |value: &Vec<SharedString>| report(value.clone()))
    });
    view()
        .gap(space::S1)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            field_box(view(), size, Prop::from(false), disabled)
                .min_h(move || touch_height(field_height(size.get())))
                .child(list),
        )
}
