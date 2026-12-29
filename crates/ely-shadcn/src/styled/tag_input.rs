//! 0025 TagInput: tags as chips in a field box that grows by rows, with a field after them that adds more.

use std::rc::Rc;

use nsh_core::{AutoCapitalize, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{live_slop, touch_slop},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        look::{appear, named, ringed},
        text_field::{caption, entry, field_box, field_height},
    },
    tokens::{TypeStyle, color, radius, size, space, stroke, text},
};

/// The look of a [`TagInput`]'s chips; `secondary` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TagInputVariant {
    /// A quiet fill.
    #[default]
    Secondary,
    /// A border.
    Outline,
}

/// The props of [`TagInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagInputProps {
    /// The label above the box; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The tags; adds and removes change the chips at once and are reported for the app to keep.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Shown in the field while nothing is typed.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call a chip's remove button; `{tag}` is the tag.
    pub remove: Prop<SharedString>,
    /// The chips' look.
    #[prop(default)]
    pub variant: Prop<TagInputVariant>,
    /// The height of a box of one row: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No adding or removing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TagInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagInputEvent {
    /// A tag was added: its text.
    Add(String),
    /// The tag at this index was removed.
    Remove(u32),
}

/// The room around the rows of chips; the neighbors' remove buttons are twice that apart on touch screens.
pub(crate) fn chip_gap() -> Points {
    if is_desktop() { space::S1_5 } else { space::S2_5 }
}

/// The height of a chip in a box of `size`, which one row fills.
pub(crate) fn chip_height(size: Size) -> Points {
    if is_desktop() { field_height(size) - (space::S1_5 + stroke::BORDER) * 2.0 } else { size::TOUCH_MIN - chip_gap() }
}

/// The room between a box's border and its rows, so that one row fills the least height of the box.
pub(crate) fn chip_inset(size: Size) -> Points {
    if is_desktop() { space::S1_5 } else { (size::TOUCH_MIN - chip_height(size)) / 2.0 - stroke::BORDER }
}

/// A chip in a box of `size`: `name`, and, unless `remove` is empty, a button called that, held by `me` if given, that takes it out.
pub(crate) fn chip(name: impl Fn() -> SharedString + 'static, outline: impl Fn() -> bool + 'static, remove: impl Fn() -> SharedString + 'static, size: Prop<Size>, disabled: Prop<bool>, me: Option<&ElementRef>, out: impl Fn() + 'static) -> View {
    let height = move || chip_height(size.get());
    let words = move || if size.get() == Size::Large || !is_desktop() { text::LABEL } else { TypeStyle { weight: text::LABEL.weight, ..text::CAPTION } };
    let (remove, me, out) = (computed(remove), me.copied(), Rc::new(out));
    let button = move || {
        let button = match me {
            Some(me) => nsh_base::button().element_ref(&me),
            None => nsh_base::button(),
        };
        let out = out.clone();
        let button = button
            .accessibility_label(move || Some(remove.get()))
            .disabled(disabled)
            .on_press(move || out())
            .hit_slop(move || live_slop(disabled.get(), nsh_core::Size::new(height(), height())))
            .size(height)
            .items_center()
            .justify_center()
            .rounded(radius::SM)
            .text_color(color::muted_foreground)
            .hover(|s| s.text_color(color::foreground))
            .focus_visible(ringed)
            .child(icon().glyph(IconGlyph::Close).size(Size::Small));
        state_transition(button)
    };
    let outline = computed(outline);
    appear(view())
        .max_w(relative(1.0))
        .flex_row()
        .items_center()
        .h(height)
        .pl(space::S2)
        .style_when(move || remove.with(|r| r.trim().is_empty()), |s| s.pr(space::S2))
        .rounded(radius::SM)
        .bg(move || if outline.get() { AdaptiveColor::TRANSPARENT } else { color::secondary() })
        .style_when(move || outline.get(), |s| s.inset_ring(stroke::BORDER).inset_ring_color(color::border))
        .child(
            text(name)
                .number_of_lines(1)
                .flex_shrink(1.0)
                .font_family(text::LABEL.font)
                .font_weight(FontWeight(text::LABEL.weight))
                .text_size(move || words().size)
                .line_height(move || words().line_height)
                .text_color(color::secondary_foreground),
        )
        .child(named(move || remove.get(), button))
}

/// Return adds what is typed, as leaving the field does; Escape drops it, Backspace in the empty field removes the last chip.
#[component]
pub fn TagInput(props: TagInputProps, cx: Scope<TagInputEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let tags = signal(props.tags.get_untracked());
    effect(move || tags.set(props.tags.get()));
    let draft = signal(String::new());
    let typing = element_ref();
    let remove = move |index: usize| {
        if index < tags.with_untracked(Vec::len) {
            tags.update(|list| {
                list.remove(index);
            });
            cx.emit(TagInputEvent::Remove(index as u32));
        }
    };
    let add = move || {
        let tag = draft.get_untracked().trim().to_string();
        draft.set(String::new());
        if tag.is_empty() || tags.with_untracked(|list| list.iter().any(|t| t.to_lowercase() == tag.to_lowercase())) {
            return;
        }
        tags.update(|list| list.push(SharedString::from(tag.clone())));
        cx.emit(TagInputEvent::Add(tag));
    };
    let drafting = computed(move || !draft.with(String::is_empty));
    effect(move || {
        if drafting.get() {
            on_key_with("escape", KeyOptions { when: When::Always, ..KeyOptions::default() }, move |_| draft.set(String::new()));
        }
    });
    let chips = each(
        move || tags.get(),
        SharedString::clone,
        move |tag: ReadSignal<SharedString>, index: ReadSignal<usize>| {
            chip(
                move || tag.get(),
                move || props.variant.get() == TagInputVariant::Outline,
                move || SharedString::from(props.remove.with(|r| r.replace("{tag}", &tag.get()))),
                size,
                disabled,
                None,
                move || {
                    remove(index.get_untracked());
                    // On touch screens this would bring the keyboard up.
                    if is_desktop() {
                        typing.focus();
                    }
                },
            )
        },
    );
    let field = nsh_base::input()
        .element_ref(&typing)
        .value(draft)
        .label(props.label)
        .placeholder(move || props.placeholder.get().to_string())
        .disabled(disabled)
        .auto_capitalize(AutoCapitalize::None)
        .on_change(move |text: &str| draft.set(text.to_string()))
        .on_submit(move |_: &str| add())
        .submit_behavior(SubmitBehavior::Submit)
        .on_blur(add)
        .on_key_press(move |key: &str| {
            if key == "Backspace" && draft.with_untracked(String::is_empty) {
                if let Some(last) = tags.with_untracked(|t| t.len().checked_sub(1)) {
                    remove(last);
                }
            }
        });
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(
        field_box(view(), size, Prop::from(false), disabled)
            .flex_wrap()
            .gap(chip_gap())
            .p(move || chip_inset(size.get()))
            .px(move || chip_inset(size.get()))
            .child(chips)
            .child(entry(field, size, Prop::from(false)).h(move || chip_height(size.get())).hit_slop(move || touch_slop(nsh_core::Size::new(size::TOUCH_MIN, chip_height(size.get())))).basis(space::S0).min_w(size::CONTROL * 2.5).px(space::S1_5)),
    )
}
