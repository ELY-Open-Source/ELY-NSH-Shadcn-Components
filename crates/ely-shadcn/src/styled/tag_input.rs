//! 0025 TagInput: chips with a remove key each and a dashed add key that opens a field (reference image 3 0025 TAGINPUT).

use nsh_core::{keymap::When, AutoCapitalize, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon, side},
        text_field::{caption, entry},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`TagInput`]'s chips; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TagInputVariant {
    /// Ink border on the card (image 3 Swiss ×).
    #[default]
    Outline,
    /// Ink fill (image 3 Industrial ×).
    Ink,
    /// Accent fill (image 3 Design ×).
    Accent,
}

/// The props of [`TagInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagInputProps {
    /// The label above the chips, shown upper case; screen readers name the add field by it.
    pub label: Prop<SharedString>,
    /// The tags; adds and removes change the chips at once and are reported for the app to keep.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// The add key's words (`+ ADD TAG`).
    pub add: Prop<SharedString>,
    /// Shown in the add field while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers say for a chip's remove key; `{tag}` is the tag.
    pub remove: Prop<SharedString>,
    /// The chips' look.
    #[prop(default)]
    pub variant: Prop<TagInputVariant>,
    /// The chip height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No adding or removing; the chips gray.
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

/// The chip height at `size`.
fn chip_height(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    }
}

/// Fill, border and text of a chip in `variant`, gray while `disabled`.
fn chip_colors(variant: TagInputVariant, disabled: bool) -> (AdaptiveColor, AdaptiveColor, AdaptiveColor) {
    match (disabled, variant) {
        (true, _) => (color::background(), color::disabled(), color::disabled()),
        (false, TagInputVariant::Outline) => (color::card(), color::foreground(), color::card_foreground()),
        (false, TagInputVariant::Ink) => (color::primary(), color::primary(), color::primary_foreground()),
        (false, TagInputVariant::Accent) => (color::accent(), color::accent(), color::accent_foreground()),
    }
}

/// Chips that pop in as they are added; Return adds the field's text, Escape closes the field, Backspace in the empty field removes the last chip.
#[component]
pub fn TagInput(props: TagInputProps, cx: Scope<TagInputEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let tags = signal(props.tags.get_untracked());
    effect(move || tags.set(props.tags.get()));
    let adding = signal(false);
    let draft = signal(String::new());
    let remove = move |index: usize| {
        if disabled.get_untracked() {
            return;
        }
        tags.update(|list| {
            list.remove(index);
        });
        cx.emit(TagInputEvent::Remove(index as u32));
    };
    let add = move || {
        let tag = draft.get_untracked().trim().to_string();
        draft.set(String::new());
        if tag.is_empty() || tags.with_untracked(|list| list.iter().any(|t| t.eq_ignore_ascii_case(&tag))) {
            return;
        }
        tags.update(|list| list.push(SharedString::from(tag.clone())));
        cx.emit(TagInputEvent::Add(tag));
    };
    effect(move || {
        if adding.get() {
            on_key_with(
                "escape",
                KeyOptions { when: When::Always, ..KeyOptions::default() },
                move |_| {
                    draft.set(String::new());
                    adding.set(false);
                },
            );
        }
    });
    let label = text::LABEL;
    let chip_text = move || if size.get() == Size::Large { text::INPUT } else { text::BODY };
    let chips = each(
        move || tags.get(),
        |tag: &SharedString| tag.clone(),
        move |tag: ReadSignal<SharedString>, index: ReadSignal<usize>| {
            let pop = animated_value(0.0);
            animate(&pop, 1.0, motion::FAST, motion::OUT);
            let colors = move || chip_colors(variant.get(), disabled.get());
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .pl(space::S2)
                .pr(space::S1)
                .h(move || chip_height(size.get()))
                .rounded(radius::KEY)
                .border(stroke::BORDER)
                .bg(move || colors().0)
                .border_color(move || colors().1)
                .text_color(move || colors().2)
                .font_family(move || chip_text().font)
                .text_size(move || chip_text().size)
                .bind_transform(TransformKind::Scale, &pop)
                .child(text(move || tag.get().to_string()).number_of_lines(1))
                .child(state_transition(
                    nsh_base::button()
                        .accessibility_label(move || Some(SharedString::from(props.remove.get().replace("{tag}", &tag.get()))))
                        .disabled(disabled)
                        .on_press(move || remove(index.get_untracked()))
                        .hit_slop(move || {
                            let glyph = side(Size::Small);
                            touch_slop(nsh_core::Size::new(glyph, glyph))
                        })
                        .rounded(radius::KEY)
                        .focus(|s| s.bg(color::ring))
                        .child(icon().glyph(IconGlyph::Close).size(Size::Small)),
                ))
        },
    );
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S2)
                .child(chips)
                .child(dynamic(move || {
                    if adding.get() {
                        let field = nsh_base::input()
                            .value(draft)
                            .label(props.label)
                            .placeholder(move || props.placeholder.get().to_string())
                            .auto_focus(true)
                            .auto_capitalize(AutoCapitalize::Characters)
                            .on_change(move |text: &str| draft.set(text.to_string()))
                            .on_submit(move |_: &str| add())
                            .on_blur(move || {
                                add();
                                adding.set(false);
                            })
                            .on_key_press(move |key: &str| {
                                if key == "Backspace" && draft.with_untracked(String::is_empty) {
                                    let last = tags.with_untracked(Vec::len);
                                    if last > 0 {
                                        remove(last - 1);
                                    }
                                }
                            });
                        view()
                            .flex_row()
                            .items_center()
                            .w(space::S9 + space::S9)
                            .h(move || touch_height(chip_height(size.get())))
                            .px(space::S2)
                            .rounded(radius::KEY)
                            .border(stroke::FOCUS)
                            .border_color(color::ring)
                            .bg(color::card)
                            .child(entry(field, size, Prop::from(false)))
                            .into_element()
                    } else {
                        state_transition(
                            nsh_base::button()
                                .accessibility_label(move || Some(props.add.get()))
                                .disabled(disabled)
                                .on_press(move || adding.set(true))
                                .hit_slop(move || touch_slop(nsh_core::Size::new(space::S9, chip_height(size.get()))))
                                .flex_row()
                                .items_center()
                                .h(move || chip_height(size.get()))
                                .px(space::S2)
                                .rounded(radius::KEY)
                                .border(stroke::BORDER)
                                .border_dashed()
                                .border_color(color::foreground)
                                .text_color(color::foreground)
                                .font_family(label.font)
                                .font_weight(FontWeight(label.weight))
                                .text_size(label.size)
                                .uppercase()
                                .hover(|s| s.bg(color::muted))
                                .focus(|s| s.border_color(color::ring))
                                .disabled_style(|s| s.border_color(color::disabled).text_color(color::disabled))
                                .child(text(props.add).number_of_lines(1)),
                        )
                        .into_element()
                    }
                })),
        )
}
