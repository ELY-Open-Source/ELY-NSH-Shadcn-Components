//! 0022 MaskedInput: digits typed into a fixed pattern, its unfilled slots ghosted in place (reference image 3 PHONE NUMBER +41 79 382 91 04).

use nsh_core::{AutoCapitalize, KeyboardType, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text_field::{caption, field_height, entry, entry_type, field_box, hint_line, shake},
    },
    tokens::{color, motion, radius, space},
};

/// The props of [`MaskedInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MaskedInputProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The digits typed, without the pattern's fixed characters.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The pattern: `#` takes a digit, any other character is fixed (`+1 (###) ###-####`).
    pub mask: Prop<SharedString>,
    /// The line under the box: the format, or the error while `invalid`.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The value is wrong: a vermilion border, an alert glyph, the hint in the error color, a shake.
    #[prop(default)]
    pub invalid: Prop<bool>,
}

/// What a [`MaskedInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MaskedInputEvent {
    /// The digits changed: the new digits.
    Change(String),
    /// The last slot filled: the text as shown.
    Complete(String),
}

/// What a slot of the pattern is written as.
const SLOT: char = '#';
/// What an unfilled slot shows.
const BLANK: char = '_';

/// `digits` laid into `mask` up to the last digit, fixed characters included.
fn format(mask: &str, digits: &str) -> String {
    let mut digits = digits.chars();
    let mut shown = String::new();
    let mut pending = String::new();
    for c in mask.chars() {
        if c != SLOT {
            pending.push(c);
            continue;
        }
        let Some(d) = digits.next() else { break };
        shown.push_str(&pending);
        pending.clear();
        shown.push(d);
    }
    shown
}

/// The digits of `text`, at most as many as `mask` has slots.
fn digits_of(mask: &str, text: &str) -> String {
    let slots = mask.chars().filter(|c| *c == SLOT).count();
    text.chars().filter(char::is_ascii_digit).take(slots).collect()
}

/// The pattern after the first `shown` characters, blanks for slots, the shown part as spaces so the mono ghost lines up under the text.
fn ghost(mask: &str, shown: usize) -> String {
    mask.chars().enumerate().map(|(i, c)| if i < shown { ' ' } else if c == SLOT { BLANK } else { c }).collect()
}

/// A number pad field that writes the pattern's fixed characters itself; backspace over one removes the digit before it.
#[component]
pub fn MaskedInput(props: MaskedInputProps, cx: Scope<MaskedInputEvent>) -> impl IntoElement {
    let (mask, invalid, size) = (props.mask, props.invalid, props.size);
    let digits = signal(String::new());
    effect(move || digits.set(mask.with(|m| digits_of(m, &props.value.get()))));
    let shown = computed(move || mask.with(|m| digits.with(|d| format(m, d))));
    let focused = signal(false);
    let mark = animated_value(0.0);
    effect(move || animate(&mark, if focused.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let field = nsh_base::input()
        .value(move || shown.get())
        .label(props.label)
        .disabled(props.disabled)
        .keyboard_type(KeyboardType::Number)
        .auto_capitalize(AutoCapitalize::None)
        .auto_correct(false)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_change(move |text: &str| {
            let m = mask.get();
            let mut next = digits_of(&m, text);
            if next == digits.get_untracked() && text.chars().count() < shown.get_untracked().chars().count() {
                next.pop();
            }
            digits.set(next.clone());
            cx.emit(MaskedInputEvent::Change(next.clone()));
            if next.chars().count() == m.chars().filter(|c| *c == SLOT).count() {
                cx.emit(MaskedInputEvent::Complete(format(&m, &next)));
            }
        });
    let face = entry_type(Size::Default);
    view()
        .gap(space::S1)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(caption(text(props.label).number_of_lines(1)))
                .child(view().size(space::S2).rounded(radius::FULL).bg(color::primary).bind_transform(TransformKind::Scale, &mark)),
        )
        .child(
            field_box(view(), size, invalid, props.disabled)
                .h(move || touch_height(field_height(size.get())))
                .bind_transform(TransformKind::TranslateX, &offset)
                .child(
                    view()
                        .flex_grow(1.0)
                        .h_full()
                        .justify_center()
                        .child(
                            text(move || mask.with(|m| ghost(m, shown.with(|s| s.chars().count()))))
                                .absolute()
                                .number_of_lines(1)
                                .font_family(face.font)
                                .text_size(move || entry_type(size.get()).size)
                                .text_color(color::muted_foreground)
                                .role(AccessibilityRole::None),
                        )
                        .child(entry(field, size, invalid).w_full()),
                )
                .child(dynamic(move || invalid.get().then(|| icon().glyph(IconGlyph::Alert).variant(IconVariant::Primary).size(Size::Small)))),
        )
        .child(dynamic(move || {
            (!props.hint.with(|h| h.is_empty())).then(|| hint_line(text(props.hint), invalid))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_fill_the_slots_and_the_fixed_characters_between_them() {
        assert_eq!(format("+1 (###) ###-####", "5550"), "+1 (555) 0");
        assert_eq!(format("####-##-##", "2026"), "2026");
        assert_eq!(format("####-##-##", "20261"), "2026-1");
        assert_eq!(digits_of("##-##", "1a2-3456"), "1234");
        assert_eq!(ghost("##-##", 3), "   __");
    }
}
