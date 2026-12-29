//! 0015 PasswordField: a hidden one-line field with a button that shows it and, for a new password, a strength meter.

use nsh_core::{AccessibilityValue, AutoCapitalize, AutoFill, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, live_slop},
    motion::animate,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{named, says},
        search_field::{end_button, end_side},
        text::{measure, typeset},
        text_field::{caption, entry, field_box, field_height, hint_line, shake},
    },
    tokens::{TypeStyle, color, motion, radius, space, text},
};

/// The use of a [`PasswordField`]; `current` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PasswordFieldVariant {
    /// Signing in: the saved password autofills.
    #[default]
    Current,
    /// Choosing one: a strength meter under the box, and new-password autofill.
    New,
}

/// The props of [`PasswordField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PasswordFieldProps {
    /// The label above the box; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The password; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The line under the box: the rule, or the error while `invalid`.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// What screen readers call the button that shows the password, which is left out without a name, then the words beside the meter: weak, fair, good, strong; without those it is the segments alone.
    pub words: Prop<Vec<SharedString>>,
    /// The use.
    #[prop(default)]
    pub variant: Prop<PasswordFieldVariant>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The password is not accepted: the box and hint take the error color and the box shakes once as it turns on.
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

/// The segments of the meter.
const SEGMENTS: usize = 4;

/// The type of the word beside the meter.
const WORD: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };

/// How many segments `password` lights: one for any, else one per test passed: 8 characters, letters and digits, both cases, a symbol or 12 characters.
fn strength(password: &str) -> usize {
    let count = password.chars().count();
    let has = |test: fn(char) -> bool| password.chars().any(test);
    let passed = [
        count >= 8,
        has(char::is_alphabetic) && has(|c| c.is_ascii_digit()),
        has(char::is_lowercase) && has(char::is_uppercase),
        has(|c| !c.is_alphanumeric()) || count >= 12,
    ];
    passed.into_iter().filter(|p| *p).count().max(usize::from(count > 0))
}

/// The color of the lit segments at `score`.
fn lit(score: usize) -> AdaptiveColor {
    match score {
        0 | 1 => color::destructive(),
        2 => color::warning(),
        _ => color::success(),
    }
}

/// A hidden field; the meter of a new password fills segment by segment as it strengthens.
#[component]
pub fn PasswordField(props: PasswordFieldProps, cx: Scope<PasswordFieldEvent>) -> impl IntoElement {
    let (variant, invalid, size) = (props.variant, props.invalid, props.size);
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let shown = signal(false);
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let score = computed(move || typed.with(|t| strength(t)));
    let word = move |at: usize| props.words.with(|w| w.get(at).cloned().unwrap_or_default());
    effect(move || {
        if !says(&word(0)) {
            shown.set(false);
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
        .on_change(move |text: &str| {
            typed.set(text.to_string());
            cx.emit(PasswordFieldEvent::Change(text.to_string()));
        })
        .on_submit(move |text: &str| cx.emit(PasswordFieldEvent::Submit(text.to_string())));
    let eye = move || {
        let eye = nsh_base::toggle()
            .pressed(shown)
            .accessibility_label(move || Some(word(0)))
            .disabled(props.disabled)
            .on_change(move |next: &bool| shown.set(*next))
            .hit_slop(move || live_slop(props.disabled.get(), end_side(size.get())));
        end_button(eye, size).child(icon().glyph(move || if shown.get() { IconGlyph::EyeOff } else { IconGlyph::Eye }).size(Size::Small))
    };
    let segment = move |at: usize| {
        let fill = animated_value(0.0);
        effect(move || animate(&fill, if at < score.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        view()
            .flex_1()
            .h(space::S1)
            .rounded(radius::FULL)
            .bg(color::muted)
            .overflow_hidden()
            .child(view().size_full().rounded(radius::FULL).bg(move || lit(score.get())).origin_left().bind_transform(TransformKind::ScaleX, &fill))
    };
    let verdict = move || if score.get() == 0 { SharedString::default() } else { word(score.get()) };
    let widest = move || px((1..=SEGMENTS).map(|at| measure(&word(at), WORD)).fold(0.0, f32::max).ceil());
    let meter = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S3)
            .accessible(true)
            .role(AccessibilityRole::Progressbar)
            .label(props.label)
            .accessibility_value(move || {
                let word = Some(verdict()).filter(|w| !w.is_empty());
                Some(AccessibilityValue { min: Some(0.0), max: Some(SEGMENTS as f32), now: Some(score.get() as f32), text: word.map(|w| w.as_ref().into()), ..Default::default() })
            })
            .child(view().flex_1().flex_row().gap(space::S1).children((0..SEGMENTS).map(segment)))
            .child(dynamic(move || (widest() > space::S0).then(|| typeset(text(verdict).number_of_lines(1), WORD).min_w(widest).text_right().text_color(color::muted_foreground))))
    };
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            field_box(view(), size, invalid, props.disabled)
                .h(move || touch_height(field_height(size.get())))
                .bind_transform(TransformKind::TranslateX, &offset)
                .child(entry(field, size, invalid))
                .child(dynamic(move || invalid.get().then(|| icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(Size::Small))))
                .child(named(move || word(0), eye)),
        )
        .child(dynamic(move || (variant.get() == PasswordFieldVariant::New).then(meter)))
        .child(dynamic(move || props.hint.with(|h| says(h)).then(|| hint_line(text(props.hint), invalid))))
}

#[cfg(test)]
mod tests {
    use super::strength;

    #[test]
    fn each_test_passed_lights_a_segment() {
        assert_eq!(strength(""), 0);
        assert_eq!(strength("abc"), 1);
        assert_eq!(strength("abcdefgh"), 1);
        assert_eq!(strength("abcdef12"), 2);
        assert_eq!(strength("Abcdef12"), 3);
        assert_eq!(strength("Deploy-04x"), 4);
    }
}
