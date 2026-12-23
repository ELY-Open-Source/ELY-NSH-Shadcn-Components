//! 0014 TextArea: several lines of text in a bordered box, with a character count beside its label (reference image 3 TEXTFIELD box, multi-line).

use nsh_core::{AccessibilityState, TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text_field::{caption, hint_line, shake},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The height of a [`TextArea`]; `fixed` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TextAreaVariant {
    /// Four lines tall, scrolling past them.
    #[default]
    Fixed,
    /// Alias 0026 AutoGrowInput: one line tall, growing with the text to eight lines, then scrolling.
    Grow,
}

/// The props of [`TextArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextAreaProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The text; the box keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The line under the box: help, or the error while `invalid`.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// At most this many characters, counted right of the label; 0 sets no limit and shows no count.
    #[prop(default)]
    pub max: Prop<u32>,
    /// The height.
    #[prop(default)]
    pub variant: Prop<TextAreaVariant>,
    /// No editing; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The text is wrong: a vermilion border, the hint in the error color, a shake.
    #[prop(default)]
    pub invalid: Prop<bool>,
}

/// What a [`TextArea`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextAreaEvent {
    /// The text changed: the new text.
    Change(String),
}

/// Lines of a fixed box.
const ROWS: f32 = 4.0;
/// Lines a growing box stops at.
const MAX_ROWS: f32 = 8.0;
/// Every this many lines the ruler tick is long.
const MAJOR: u32 = 4;
/// The share of `max` from which the count turns vermilion.
const NEAR: f32 = 0.9;

/// A multi-line field ruled at its line pitch, like the mm rulers of image 3: a hairline under the box and the count fill toward `max` and turn vermilion near it; the growing variant follows its text.
#[component]
pub fn TextArea(props: TextAreaProps, cx: Scope<TextAreaEvent>) -> impl IntoElement {
    let (variant, invalid, max) = (props.variant, props.invalid, props.max);
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let count = computed(move || typed.with(|t| t.chars().count()) as u32);
    let near = move || max.get() > 0 && count.get() as f32 >= max.get() as f32 * NEAR;
    let used = animated_value(0.0);
    effect(move || {
        let share = if max.get() > 0 { count.get() as f32 / max.get() as f32 } else { 0.0 };
        animate(&used, share.min(1.0), motion::FAST, motion::OUT);
    });
    let focused = signal(false);
    let mark = animated_value(0.0);
    effect(move || animate(&mark, if focused.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let face = text::INPUT;
    let body = text::BODY;
    let pad = space::S2;
    let lines = move |rows: f32| px(face.line_height.0 * rows) + pad + pad + stroke::BORDER + stroke::BORDER;
    let field = move || {
        nsh_base::input()
            .multiline(true)
            .value(typed)
            .placeholder(move || props.placeholder.get().to_string())
            .label(props.label)
            .disabled(props.disabled)
            .accessibility_state(move || AccessibilityState { invalid: invalid.get(), ..AccessibilityState::default() })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_change(move |text: &str| {
                typed.set(text.to_string());
                cx.emit(TextAreaEvent::Change(text.to_string()));
            })
            .flex_grow(1.0)
            .font_family(face.font)
            .font_weight(FontWeight(face.weight))
            .text_size(face.size)
            .line_height(face.line_height)
            .text_color(color::card_foreground)
            .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
            .caret_color(move || nsh_core::prelude::color(color::ring()))
    };
    // With no limit the input gets no max_length: the web reflects it into a 32-bit `maxlength`, which u32::MAX overflows.
    let limited = computed(move || max.get() > 0);
    let tall = signal(px(0.0));
    let ruler = canvas(move || {
        let lines = ((tall.get().0 - (pad + pad + stroke::BORDER + stroke::BORDER).0) / face.line_height.0).floor().max(0.0) as u32;
        let ink = nsh_core::prelude::color(color::muted_foreground());
        let edge = space::S2.0;
        let mut p = Painter::new().line_width(stroke::BORDER.0).stroke_color(ink);
        for i in 0..=lines {
            let y = i as f32 * face.line_height.0;
            let reach = if i % MAJOR == 0 { space::S2.0 } else { space::S1.0 };
            p = p.begin_path().move_to(edge - reach, y).line_to(edge, y).stroke();
        }
        p
    })
    .w(space::S2)
    .h_full()
    .flex_shrink_0();
    let frame = view()
        .flex_row()
        .gap(space::S2)
        .on_layout(move |bounds: &Bounds<Points>| tall.set(bounds.size.height))
        .p(pad)
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .bg(color::card)
        .border_color(move || if invalid.get() { color::destructive() } else { color::input() })
        .focus_within(|s| s.border_color(color::ring))
        .disabled(props.disabled)
        .disabled_style(|s| s.bg(color::background).border(stroke::BORDER).border_dashed().border_color(color::muted_foreground).text_color(color::muted_foreground))
        .h(move || if variant.get() == TextAreaVariant::Fixed { Length::from(lines(ROWS)) } else { Length::Auto })
        .min_h(move || touch_height(lines(1.0)))
        .max_h(move || lines(MAX_ROWS))
        .bind_transform(TransformKind::TranslateX, &offset)
        .child(ruler)
        .child(when(limited, move || field().max_length(max)).otherwise(field));
    view()
        .gap(space::S1)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(caption(text(props.label).number_of_lines(1)))
                .child(view().size(space::S2).rounded(radius::FULL).bg(color::primary).bind_transform(TransformKind::Scale, &mark))
                .child(dynamic(move || {
                    (max.get() > 0).then(|| {
                        text(move || format!("{} / {}", count.get(), max.get()))
                            .flex_grow(1.0)
                            .text_right()
                            .font_family(body.font)
                            .text_size(body.size)
                            .line_height(body.line_height)
                            .text_color(move || if near() { color::destructive() } else { color::muted_foreground() })
                    })
                })),
        )
        .child(state_transition(frame))
        .child(dynamic(move || {
            (max.get() > 0).then(|| {
                view().h(stroke::BORDER).bg(color::muted).overflow_hidden().child(
                    view()
                        .size_full()
                        .bg(move || if near() { color::destructive() } else { color::foreground() })
                        .origin_left()
                        .bind_transform(TransformKind::ScaleX, &used),
                )
            })
        }))
        .child(hint_line(text(props.hint), invalid))
}
