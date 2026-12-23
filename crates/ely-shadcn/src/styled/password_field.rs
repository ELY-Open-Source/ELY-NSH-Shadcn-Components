//! 0015 PasswordField: a hidden one-line field with an eye toggle and, for a new password, a four-segment strength bar (reference image 3 PASSWORD [ERROR]).

use nsh_core::{AccessibilityValue, AutoCapitalize, AutoFill, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        text_field::{caption, field_height, entry, field_box, hint_line, shake},
    },
    tokens::{color, motion, radius, space},
};

/// The use of a [`PasswordField`]; `current` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PasswordFieldVariant {
    /// Signing in: the saved password autofills.
    #[default]
    Current,
    /// Choosing one: a strength bar under the box and new-password autofill.
    New,
}

/// The props of [`PasswordField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PasswordFieldProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The password; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The line under the box: the rule, or the error while `invalid`.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// What screen readers say for the eye toggle.
    pub reveal: Prop<SharedString>,
    /// The use.
    #[prop(default)]
    pub variant: Prop<PasswordFieldVariant>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The password is not accepted: a vermilion border, an alert glyph, the hint in the error color, a shake.
    #[prop(default)]
    pub invalid: Prop<bool>,
}

/// What a [`PasswordField`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PasswordFieldEvent {
    /// The password changed: the new one.
    Change(String),
    /// Return was pressed: the password.
    Submit(String),
}

/// The segments of the strength bar.
const SEGMENTS: usize = 4;

/// How many of the four tests `password` passes: 8 characters, letters and digits, both cases, a symbol or 12 characters.
fn strength(password: &str) -> usize {
    let count = password.chars().count();
    let has = |test: fn(char) -> bool| password.chars().any(test);
    [
        count >= 8,
        has(|c| c.is_alphabetic()) && has(|c| c.is_ascii_digit()),
        has(|c| c.is_lowercase()) && has(|c| c.is_uppercase()),
        has(|c| !c.is_alphanumeric()) || count >= 12,
    ]
    .into_iter()
    .filter(|passed| *passed)
    .count()
}

/// The color of the lit segments at `score`: vermilion while weak, ink in between, signal green at full strength (R14).
fn lit(score: usize) -> AdaptiveColor {
    match score {
        0 | 1 => color::destructive(),
        SEGMENTS => color::signal(),
        _ => color::foreground(),
    }
}

/// A hidden field: the eye shows the characters while pressed on; a new password grows its bar segment by segment as it strengthens.
#[component]
pub fn PasswordField(props: PasswordFieldProps, cx: Scope<PasswordFieldEvent>) -> impl IntoElement {
    let (variant, invalid, size) = (props.variant, props.invalid, props.size);
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let shown = signal(false);
    let focused = signal(false);
    let mark = animated_value(0.0);
    effect(move || animate(&mark, if focused.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let score = computed(move || typed.with(|t| strength(t)));
    let segments: Vec<AnimatedValue> = (0..SEGMENTS).map(|_| animated_value(0.0)).collect();
    let fills = segments.clone();
    effect(move || {
        let now = score.get();
        for (i, fill) in fills.iter().enumerate() {
            animate(fill, if i < now { 1.0 } else { 0.0 }, motion::BASE, motion::OUT);
        }
    });
    let field = nsh_base::input()
        .value(typed)
        .masked(move || !shown.get())
        .label(props.label)
        .disabled(props.disabled)
        .auto_fill(move || if variant.get() == PasswordFieldVariant::New { AutoFill::NewPassword } else { AutoFill::Password })
        .auto_capitalize(AutoCapitalize::None)
        .auto_correct(false)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_change(move |text: &str| {
            typed.set(text.to_string());
            cx.emit(PasswordFieldEvent::Change(text.to_string()));
        })
        .on_submit(move |text: &str| cx.emit(PasswordFieldEvent::Submit(text.to_string())));
    let eye = nsh_base::toggle()
        .pressed(shown)
        .accessibility_label(move || Some(props.reveal.get()))
        .disabled(props.disabled)
        .on_change(move |next: &bool| shown.set(*next))
        .hit_slop(move || {
            let glyph = side(Size::Small);
            touch_slop(nsh_core::Size::new(glyph, glyph))
        })
        .rounded(radius::KEY)
        .text_color(color::muted_foreground)
        .hover(|s| s.text_color(color::foreground))
        .focus(|s| s.text_color(color::ring))
        .child(dynamic(move || icon().glyph(if shown.get() { IconGlyph::EyeOff } else { IconGlyph::Eye }).size(Size::Small)));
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
            field_box(view(), size, invalid, props.disabled)
                .h(move || touch_height(field_height(size.get())))
                .bind_transform(TransformKind::TranslateX, &offset)
                .child(entry(field, size, invalid))
                .child(dynamic(move || invalid.get().then(|| icon().glyph(IconGlyph::Alert).variant(IconVariant::Accent).size(Size::Small))))
                .child(state_transition(eye)),
        )
        .child(dynamic(move || {
            let bars = segments.clone();
            (variant.get() == PasswordFieldVariant::New).then(|| {
                view()
                    .flex_row()
                    .gap(space::S1)
                    .accessible(true)
                    .role(AccessibilityRole::Progressbar)
                    .label(props.label)
                    .accessibility_value(move || {
                        Some(AccessibilityValue { min: Some(0.0), max: Some(SEGMENTS as f32), now: Some(score.get() as f32), text: None, ..Default::default() })
                    })
                    .children(bars.into_iter().map(move |fill| {
                        view()
                            .flex_grow(1.0)
                            .h(space::S1)
                            .bg(color::led_off)
                            .overflow_hidden()
                            .child(view().size_full().bg(move || lit(score.get())).origin_left().bind_transform(TransformKind::ScaleX, &fill))
                    }))
            })
        }))
        .child(dynamic(move || {
            (!props.hint.with(|h| h.is_empty())).then(|| hint_line(text(props.hint), invalid))
        }))
}

#[cfg(test)]
mod tests {
    use super::strength;

    #[test]
    fn each_test_passed_lights_a_segment() {
        assert_eq!(strength(""), 0);
        assert_eq!(strength("abcdefgh"), 1);
        assert_eq!(strength("abcdef12"), 2);
        assert_eq!(strength("Abcdef12"), 3);
        assert_eq!(strength("Bench-04x"), 4);
    }
}
