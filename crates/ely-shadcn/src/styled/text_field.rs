//! 0013 TextField: one line of text in a bordered box, its label above, help or an error below.

use nsh_base::Input;
use nsh_core::{AccessibilityState, AutoCapitalize, AutoFill, KeyboardType, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, live_slop},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{dimmed, raised, ringed, says, wrong},
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, shadow, size, space, stroke, text},
};

/// The kind of a [`TextField`]: its keyboard and autofill; `text` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TextFieldVariant {
    /// Any text.
    #[default]
    Text,
    /// Alias 0017 EmailField: the address keyboard and email autofill.
    Email,
    /// Alias 0018 PhoneField: the phone pad and phone autofill.
    Phone,
    /// Alias 0019 UrlField: the web address keyboard.
    Url,
}

/// The props of [`TextField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextFieldProps {
    /// The label above the box; screen readers name the field by it.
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
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The value is wrong: the box and hint take the error color and the box shakes once as it turns on.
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

/// The drawn box height at `size`: 32, 36 or 40 pt.
pub(crate) fn field_height(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    }
}

/// The type of what is typed at `size`.
pub(crate) fn entry_type(size: Size) -> TypeStyle {
    if size == Size::Small { TypeStyle { weight: text::INPUT.weight, ..text::BODY } } else { text::INPUT }
}

/// The type of a field's label.
pub(crate) fn caption<E: Styled>(element: E) -> E {
    typeset(element, text::LABEL).text_color(color::foreground)
}

/// The type of the line under a box: muted, or the error color while `invalid`.
pub(crate) fn hint_line<E: Styled>(element: E, invalid: Prop<bool>) -> E {
    typeset(element, text::BODY).text_color(move || if invalid.get() { color::destructive() } else { color::muted_foreground() })
}

/// The look of a field box: a border over the page, the ring while what is inside edits, the error color while `invalid`.
pub(crate) fn field_box<E: Styled + Interactive>(element: E, size: Prop<Size>, invalid: Prop<bool>, disabled: Prop<bool>) -> E {
    let element = element
        .flex_row()
        .items_center()
        .gap(space::S2)
        .px(move || if size.get() == Size::Small { space::S2_5 } else { space::S3 })
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .bg(raised)
        .border_color(color::input)
        .shadow(shadow::XS)
        .focus_within(ringed)
        .style_when(move || invalid.get(), wrong)
        .disabled(disabled)
        .disabled_style(dimmed);
    state_transition(element)
}

/// The look of the text input in a box at `size`, filling the row, on touch screens with the box's borders too; screen readers hear `invalid`, and a `disabled` one takes neither typing nor the touches around it.
pub(crate) fn entry(input: Input, size: Prop<Size>, invalid: Prop<bool>, disabled: Prop<bool>) -> Input {
    input
        .disabled(disabled)
        .accessibility_state(move || AccessibilityState { invalid: invalid.get(), ..AccessibilityState::default() })
        .flex_grow(1.0)
        .flex_shrink(1.0)
        .min_w(space::S0)
        .h_full()
        .hit_slop(move || live_slop(disabled.get(), nsh_core::Size::new(size::TOUCH_MIN, size::TOUCH_MIN - stroke::BORDER * 2.0)))
        .font_family(move || entry_type(size.get()).font)
        .font_weight(FontWeight(text::INPUT.weight))
        .text_size(move || entry_type(size.get()).size)
        .text_color(color::foreground)
        .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
        .caret_color(move || nsh_core::prelude::color(color::foreground()))
}

/// Shakes `offset` sideways once, from rest back to rest, unless the system reduces motion.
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

/// A labeled one-line field; a value that turns out wrong shakes the box once.
#[component]
pub fn TextField(props: TextFieldProps, cx: Scope<TextFieldEvent>) -> impl IntoElement {
    let (variant, invalid) = (props.variant, props.invalid);
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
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
        .on_change(move |text: &str| {
            typed.set(text.to_string());
            cx.emit(TextFieldEvent::Change(text.to_string()));
        })
        .on_submit(move |text: &str| cx.emit(TextFieldEvent::Submit(text.to_string())));
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            field_box(view(), props.size, invalid, props.disabled)
                .h(move || touch_height(field_height(props.size.get())))
                .bind_transform(TransformKind::TranslateX, &offset)
                .child(entry(field, props.size, invalid, props.disabled))
                .child(dynamic(move || invalid.get().then(|| icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(Size::Small)))),
        )
        .child(dynamic(move || props.hint.with(|h| says(h)).then(|| hint_line(text(props.hint), invalid))))
}
