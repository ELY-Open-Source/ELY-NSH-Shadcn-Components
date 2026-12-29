//! 0030 MultiSelect: several values from a searched list, each chosen one a chip in a box that grows by rows.

use std::rc::Rc;

use nsh_base::SelectItem;
use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min, live_slop},
    motion::state_transition,
    styled::{
        combobox::{Finder, chevron, commands, title_row},
        icon::{IconGlyph, icon},
        look::says,
        tag_input::{chip, chip_gap, chip_height, chip_inset},
        text_field::{caption, entry_type, field_box},
    },
    tokens::{color, size, space, stroke, text},
};

/// The props of [`MultiSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MultiSelectProps {
    /// The label above the box; screen readers name the box and its list by it.
    pub label: Prop<SharedString>,
    /// The choices, in order, each with its group heading if any.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// The chosen items' values; the box keeps what is chosen until the app sets another list.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The words, in order: what screen readers call a chip's remove button (`{item}` is its title) and the button that clears all, the search row's placeholder, the line while nothing matches.
    pub words: Prop<Vec<SharedString>>,
    /// The height of a box of one row: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`MultiSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MultiSelectEvent {
    /// The chosen values changed: all of them, in the order chosen.
    Change(Vec<String>),
}

/// A labeled box of chips: rows toggle in a list that stays open; a chip's button takes it out, Delete or Backspace on the closed box the last one, the clear button all.
#[component]
pub fn MultiSelect(props: MultiSelectProps, cx: Scope<MultiSelectEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let word = move |at: usize| props.words.with(|w| w.get(at).cloned().unwrap_or_default());
    let title = move |value: &SharedString| props.items.with(|items| items.iter().find(|i| i.value == *value && says(&i.title)).map_or_else(|| value.clone(), |i| i.title.clone()));
    let report = move |next: Vec<SharedString>| {
        chosen.set(next.clone());
        cx.emit(MultiSelectEvent::Change(next.iter().map(ToString::to_string).collect()));
    };
    let without = move |value: &SharedString| chosen.get_untracked().into_iter().filter(|v| v != value).collect::<Vec<_>>();
    // The chip whose button takes the keyboard focus over from one taken out.
    let next = signal(None::<SharedString>);
    let open = signal(false);
    let finder = Finder {
        open,
        label: props.label,
        search: Prop::bind(move || word(2)),
        empty: Prop::bind(move || word(3)),
        items: commands(props.items),
        chosen: Prop::bind(move || chosen.get()),
        many: true,
        size,
        disabled,
        row: Rc::new(title_row),
        choose: Rc::new(move |id: &SharedString| {
            let mut next = without(id);
            if next.len() == chosen.with_untracked(Vec::len) {
                next.push(id.clone());
            }
            report(next);
        }),
        typed: Rc::new(|_: &str| {}),
        erase: Rc::new(move || {
            if let Some(last) = chosen.with_untracked(|c| c.last().cloned()) {
                report(without(&last));
            }
        }),
    };
    let empty = move || chosen.with(Vec::is_empty);
    let chips = each(
        move || chosen.get(),
        SharedString::clone,
        move |value: ReadSignal<SharedString>, index: ReadSignal<usize>| {
            let name = move || title(&value.get());
            let button = element_ref();
            effect(move || {
                if next.get().is_some_and(|n| n == value.get_untracked()) {
                    next.set(None);
                    button.focus();
                }
            });
            let out = move || {
                let at = index.get_untracked();
                next.set(chosen.with_untracked(|c| c.get(at + 1).or_else(|| c.get(at.checked_sub(1)?)).cloned()));
                report(without(&value.get_untracked()));
            };
            chip(name, || false, move || SharedString::from(word(0).replace("{item}", &name())), size, disabled, Some(&button), out)
        },
    );
    let side = move || chip_height(size.get());
    let clearable = move || !empty() && !word(1).trim().is_empty();
    let room = move || if !clearable() { space::S0 } else { touch_height(space::S5) };
    let trigger = view()
        .flex_row()
        .items_center()
        .gap(space::S1_5)
        .h(side)
        .pl(space::S1_5)
        .pr(space::S1)
        .hit_slop(move || live_slop(disabled.get(), nsh_core::Size::new(size::TOUCH_MIN, side())))
        .disabled(disabled)
        .child(
            text(move || if empty() { props.placeholder.get() } else { SharedString::default() })
                .number_of_lines(1)
                .flex_1()
                .font_family(text::INPUT.font)
                .text_size(move || entry_type(size.get()).size)
                .line_height(text::INPUT.line_height)
                .text_color(color::muted_foreground),
        )
        .child(view().w(room))
        .child(chevron(open));
    let clear = move || {
        let button = nsh_base::button()
            .accessibility_label(move || Some(word(1)))
            .disabled(disabled)
            .on_press(move || report(vec![]))
            .focusable(false)
            .hit_slop(move || live_slop(disabled.get(), nsh_core::Size::new(room(), side())))
            .absolute()
            .right(space::S6)
            .w(room)
            .h(side)
            .items_center()
            .justify_center()
            .text_color(color::muted_foreground)
            .hover(|s| s.text_color(color::foreground))
            .child(icon().glyph(IconGlyph::Close).size(Size::Small));
        state_transition(button)
    };
    let (around, width) = (element_ref(), signal(px(0.0)));
    let reading = move || SharedString::from(chosen.with(|c| c.iter().map(|v| title(v).to_string()).collect::<Vec<_>>().join(", ")));
    let rest = view().relative().flex_1().min_w(move || (room() + space::S10).max(if clearable() { space::S6 + room() } else { space::S0 } + touch_min())).child(finder.present(trigger, reading, Some((around, width)))).child(dynamic(move || clearable().then(clear)));
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        field_box(view(), size, Prop::from(false), disabled)
            .element_ref(&around)
            .on_layout(move |b: &Bounds<Points>| width.set(b.size.width))
            // The open list's search field has the focus within the box, which then shows its border alone, as a select's does.
            .focus_within(move |s| s.ring(move || if open.get() { space::S0 } else { stroke::RING }))
            .flex_wrap()
            .gap(chip_gap())
            .p(move || chip_inset(size.get()))
            .px(move || chip_inset(size.get()))
            .child(chips)
            .child(rest),
    )
}
