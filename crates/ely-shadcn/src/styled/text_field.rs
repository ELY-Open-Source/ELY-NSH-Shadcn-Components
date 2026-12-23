//! 0013 TextField: one line of text under an upper-case label, in the 32 pt box of reference image 3 TEXTFIELD STATES.

use nsh_base::Input;
use nsh_core::{AccessibilityState, AutoCapitalize, AutoFill, KeyboardType, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::icon::{IconGlyph, IconVariant, icon},
    tokens::{TypeStyle, color, motion, radius, size, space, stroke, text},
};

/// The kind of a [`TextField`]: its keyboard and autofill; `text` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TextFieldVariant {
    /// Any text (image 3 TEXTFIELD).
    #[default]
    Text,
    /// Alias 0017 EmailField: the address keyboard and email autofill (image 3 EMAIL ADDRESS).
    Email,
    /// Alias 0018 PhoneField: the phone pad and phone autofill (image 3 PHONE NUMBER).
    Phone,
    /// Alias 0019 UrlField: the web address keyboard.
    Url,
}

/// The props of [`TextField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The text; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The line under the box: help, or the error while `invalid`.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The kind.
    #[prop(default)]
    pub variant: Prop<TextFieldVariant>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The value is wrong: a vermilion border, an alert glyph, the hint in the error color, a shake as it turns on.
    #[prop(default)]
    pub invalid: Prop<bool>,
}

/// What a [`TextField`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextFieldEvent {
    /// The text changed: the new text.
    Change(String),
    /// Return was pressed: the text.
    Submit(String),
}

/// The drawn box height at `size`: 32, 24 or 40 pt (image 3 TEXTFIELD 32).
pub(crate) fn field_height(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    }
}

/// The type of what is typed at `size`.
pub(crate) fn entry_type(size: Size) -> TypeStyle {
    if size == Size::Small { text::BODY } else { text::INPUT }
}

/// Upper-case label type in the foreground (image 3 EMAIL ADDRESS).
pub(crate) fn caption<E: Styled>(element: E) -> E {
    let label = text::LABEL;
    element
        .font_family(label.font)
        .font_weight(FontWeight(label.weight))
        .text_size(label.size)
        .line_height(label.line_height)
        .uppercase()
        .text_color(color::foreground)
}

/// Body type for the line under a box: muted, or the error color while `invalid` (image 3 Password must contain…).
pub(crate) fn hint_line<E: Styled>(element: E, invalid: Prop<bool>) -> E {
    let body = text::BODY;
    element
        .font_family(body.font)
        .font_weight(FontWeight(body.weight))
        .text_size(body.size)
        .line_height(body.line_height)
        .text_color(move || if invalid.get() { color::destructive() } else { color::muted_foreground() })
}

/// The look of a field box: card fill, 2 pt input border, the ring while what is inside edits, vermilion while `invalid`, dashed gray while disabled.
pub(crate) fn field_box<E: Styled + Interactive>(element: E, size: Prop<Size>, invalid: Prop<bool>, disabled: Prop<bool>) -> E {
    let element = element
        .flex_row()
        .items_center()
        .gap(space::S2)
        .px(move || if size.get() == Size::Small { space::S2 } else { space::S3 })
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .bg(color::card)
        .border_color(move || if invalid.get() { color::destructive() } else { color::input() })
        .focus_within(|s| s.border_color(color::ring))
        .disabled(disabled)
        .disabled_style(|s| s.bg(color::background).border(stroke::HAIRLINE).border_dashed().border_color(color::disabled).text_color(color::disabled));
    state_transition(element)
}

/// The look of the text input in a box at `size`: mono type, muted placeholder, accent caret, filling the row; screen readers hear `invalid`.
pub(crate) fn entry(input: Input, size: Prop<Size>, invalid: Prop<bool>) -> Input {
    input
        .accessibility_state(move || AccessibilityState { invalid: invalid.get(), ..AccessibilityState::default() })
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .min_w(space::S0)
        .h_full()
        .font_family(move || entry_type(size.get()).font)
        .font_weight(FontWeight(text::INPUT.weight))
        .text_size(move || entry_type(size.get()).size)
        .text_color(color::card_foreground)
        .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
        .caret_color(move || nsh_core::prelude::color(color::ring()))
}

/// Shakes `offset` sideways once, from rest back to rest, unless the system reduces motion (R4).
pub(crate) fn shake(offset: &AnimatedValue) {
    if reduce_motion() {
        return;
    }
    let d = space::S1.0;
    offset.keyframes(
        [Keyframe::new(0.0), Keyframe::new(-d), Keyframe::new(d), Keyframe::new(-d / 2.0), Keyframe::new(0.0)],
        KeyframeTiming::new(motion::SLOW).easing(motion::OUT),
    );
}

/// A labeled one-line field: the focus mark lights beside the label while it edits; an invalid value turns it vermilion and shakes it once.
#[component]
pub fn TextField(props: TextFieldProps, cx: Scope<TextFieldEvent>) -> impl IntoElement {
    let (variant, invalid) = (props.variant, props.invalid);
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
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
        .value(typed)
        .placeholder(move || props.placeholder.get().to_string())
        .label(props.label)
        .disabled(props.disabled)
        .keyboard_type(move || match variant.get() {
            TextFieldVariant::Text => KeyboardType::Default,
            TextFieldVariant::Email => KeyboardType::Email,
            TextFieldVariant::Phone => KeyboardType::Phone,
            TextFieldVariant::Url => KeyboardType::Url,
        })
        .auto_fill(move || match variant.get() {
            TextFieldVariant::Email => AutoFill::Email,
            TextFieldVariant::Phone => AutoFill::Tel,
            TextFieldVariant::Text | TextFieldVariant::Url => AutoFill::Default,
        })
        .auto_capitalize(move || if variant.get() == TextFieldVariant::Text { AutoCapitalize::Sentences } else { AutoCapitalize::None })
        .auto_correct(move || variant.get() == TextFieldVariant::Text)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_change(move |text: &str| {
            typed.set(text.to_string());
            cx.emit(TextFieldEvent::Change(text.to_string()));
        })
        .on_submit(move |text: &str| cx.emit(TextFieldEvent::Submit(text.to_string())));
    view()
        .gap(space::S1)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(caption(text(props.label).number_of_lines(1)))
                .child(view().size(space::S2).rounded(radius::PILL).bg(color::accent).bind_transform(TransformKind::Scale, &mark)),
        )
        .child(
            field_box(view(), props.size, invalid, props.disabled)
                .h(move || touch_height(field_height(props.size.get())))
                .bind_transform(TransformKind::TranslateX, &offset)
                .child(entry(field, props.size, invalid))
                .child(dynamic(move || invalid.get().then(|| icon().glyph(IconGlyph::Alert).variant(IconVariant::Accent).size(Size::Small)))),
        )
        .child(dynamic(move || {
            (!props.hint.with(|h| h.is_empty())).then(|| hint_line(text(props.hint), invalid))
        }))
}
