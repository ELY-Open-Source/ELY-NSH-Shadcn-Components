//! 0129 SignupForm: a name, an email, a new password typed twice and the terms.

use nsh_core::{AutoCapitalize, AutoFill, LiveRegion, prelude::*};

use crate::{
    PasswordFieldVariant, Size, TextFieldVariant, button, checkbox, password_field,
    adaptive::touch_height,
    styled::{
        form::{frame, head},
        icon::{IconGlyph, IconVariant, icon},
        look::{named as shown, says},
        text_field::{caption, entry, field_box, field_height, hint_line},
    },
    text_field,
    tokens::space,
};

/// The look of a [`SignupForm`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SignupFormVariant {
    /// A card.
    #[default]
    Card,
    /// No frame, for a page or a dialog of its own.
    Plain,
}

/// The props of [`SignupForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SignupFormProps {
    /// The title.
    pub title: Prop<SharedString>,
    /// The line under the title; empty shows none.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// The labels: name, email, password, password again, terms, and what screen readers say for the button that shows the password; what has none is left out and not asked for.
    pub labels: Prop<Vec<SharedString>>,
    /// The words for a weak, a fair and a strong password.
    #[prop(default)]
    pub strength: Prop<Vec<SharedString>>,
    /// The line under the password once something is typed; `{name}` is its strength, without a word for which there is no line.
    pub strength_label: Prop<SharedString>,
    /// The errors: the passwords differ, the email is not one.
    #[prop(default)]
    pub errors: Prop<Vec<SharedString>>,
    /// The button's label; it takes no presses until every field is right and the password is at least fair. Empty shows no button.
    pub submit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SignupFormVariant>,
}

/// What a [`SignupForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignupFormEvent {
    /// The button, or Return in a field, with every field right: the name, the email and the password.
    #[args(name, email, password)]
    Submit(String, String, String),
}

const NAME: usize = 0;
const EMAIL: usize = 1;
const PASSWORD: usize = 2;
const CONFIRM: usize = 3;
const TERMS: usize = 4;
const REVEAL: usize = 5;
const MISMATCH: usize = 0;
const BAD_EMAIL: usize = 1;
const FAIR: usize = 2;
const STRONG: usize = 3;

/// 0 for no password, then weak, fair, strong: all four tests of [`PasswordField`](crate::PasswordField)'s bar make it strong, two make it fair.
fn strength(password: &str) -> usize {
    if password.is_empty() {
        return 0;
    }
    let long = |count: usize| password.chars().count() >= count;
    let has = |test: fn(char) -> bool| password.chars().any(test);
    let passed = [
        long(8),
        has(char::is_alphabetic) && has(|c| c.is_ascii_digit()),
        has(char::is_lowercase) && has(char::is_uppercase),
        has(|c| !c.is_alphanumeric()) || long(12),
    ];
    match passed.iter().filter(|p| **p).count() {
        0 | 1 => 1,
        2 | 3 => FAIR,
        _ => STRONG,
    }
}

/// Whether `email` reads as an address: one `@` with a dotted domain after it, no spaces.
fn email_ok(email: &str) -> bool {
    email.split_once('@').is_some_and(|(user, domain)| {
        !user.is_empty() && !email.contains(char::is_whitespace) && !domain.contains('@') && domain.contains('.') && domain.split('.').all(|part| !part.is_empty())
    })
}

/// Each field says what is wrong as it is typed; the button wakes once nothing is.
#[component]
pub fn SignupForm(props: SignupFormProps, cx: Scope<SignupFormEvent>) -> impl IntoElement {
    let named = move |i: usize| props.labels.with(|l| l.get(i).is_some_and(|l| says(l)));
    let label = move |i: usize| Prop::bind(move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default()));
    let error = move |i: usize, wrong: bool| if wrong { props.errors.with(|e| e.get(i).cloned().unwrap_or_default()) } else { SharedString::default() };
    let (name, email, password, again, agreed) = (signal(String::new()), signal(String::new()), signal(String::new()), signal(String::new()), signal(false));
    // A field that goes takes what was typed with it.
    effect(move || if !named(NAME) { name.set(String::new()) });
    effect(move || if !named(EMAIL) { email.set(String::new()) });
    effect(move || if !named(PASSWORD) { password.set(String::new()) });
    effect(move || if !named(CONFIRM) { again.set(String::new()) });
    effect(move || if !named(TERMS) { agreed.set(false) });
    let level = computed(move || password.with(|p| strength(p)));
    let bad_email = move || email.with(|e| !e.is_empty() && !email_ok(e));
    let differs = move || !again.with(String::is_empty) && again.get() != password.get();
    let ready = move || {
        (!named(NAME) || !name.with(|n| n.trim().is_empty()))
            && (!named(EMAIL) || email.with(|e| email_ok(e)))
            && (!named(PASSWORD) || level.get() >= FAIR)
            && (!named(CONFIRM) || again.get() == password.get())
            && (!named(TERMS) || agreed.get())
    };
    let submit = move || {
        if untracked(ready) {
            cx.emit(SignupFormEvent::Submit(name.get_untracked(), email.get_untracked(), password.get_untracked()));
        }
    };
    let verdict = move || {
        let word = props.strength.with(|s| level.get().checked_sub(1).and_then(|l| s.get(l).cloned())).unwrap_or_default();
        if says(&word) { SharedString::from(props.strength_label.with(|l| l.replace("{name}", &word))) } else { SharedString::default() }
    };
    let secret = move || {
        view()
            .gap(space::S2)
            .child(
                password_field()
                    .label(label(PASSWORD))
                    .words(Prop::bind(move || vec![label(REVEAL).get()]))
                    .variant(PasswordFieldVariant::New)
                    .on_change(move |t: &String| password.set(t.clone()))
                    .on_submit(move |_: &String| submit()),
            )
            .child(shown(verdict, move || hint_line(text(verdict), Prop::from(false)).accessibility_live_region(|| LiveRegion::Polite)))
    };
    // Typed blind a second time: no bar and no button to show it, as the first field has both.
    let (size, mismatch) = (Prop::from(Size::Default), Prop::bind(differs));
    let repeat = move || {
        let input = nsh_base::input()
            .value(again)
            .masked(true)
            .label(label(CONFIRM))
            .auto_fill(AutoFill::NewPassword)
            .auto_capitalize(AutoCapitalize::None)
            .auto_correct(false)
            .on_change(move |t: &str| again.set(t.to_string()))
            .on_submit(move |_: &str| submit());
        view()
            .gap(space::S2)
            .child(caption(text(label(CONFIRM)).number_of_lines(1)))
            .child(field_box(view(), size, mismatch, Prop::from(false)).h(touch_height(field_height(Size::Default))).child(entry(input, size, mismatch, Prop::from(false))).child(when(differs, || icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(Size::Small))))
            .child(shown(move || error(MISMATCH, differs()), move || hint_line(text(move || error(MISMATCH, true)), Prop::from(true))))
    };
    frame(view(), move || props.variant.get() == SignupFormVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .max_w(space::S16 * 6.0)
        .child(head(props.title, props.description))
        .child(when(move || named(NAME), move || text_field().label(label(NAME)).on_change(move |t: &String| name.set(t.clone())).on_submit(move |_: &String| submit())))
        .child(when(move || named(EMAIL), move || {
            text_field()
                .label(label(EMAIL))
                .variant(TextFieldVariant::Email)
                .invalid(Prop::bind(bad_email))
                .hint(Prop::bind(move || error(BAD_EMAIL, bad_email())))
                .on_change(move |t: &String| email.set(t.clone()))
                .on_submit(move |_: &String| submit())
        }))
        .child(when(move || named(PASSWORD), secret))
        .child(when(move || named(CONFIRM), repeat))
        .child(when(move || named(TERMS), move || checkbox().label(label(TERMS)).checked(agreed).on_change(move |on: &bool| agreed.set(*on))))
        .child(shown(move || props.submit.get(), move || button().label(props.submit).disabled(Prop::bind(move || !ready())).on_press(submit)))
}

#[cfg(test)]
mod tests {
    use super::{email_ok, strength};

    #[test]
    fn a_password_is_weak_fair_or_strong() {
        assert_eq!(["", "abc", "12345678", "abcdef12", "Abcdef12", "Abcdef-12"].map(strength), [0, 1, 1, 2, 2, 3]);
    }

    #[test]
    fn an_email_has_a_dotted_domain() {
        assert_eq!(["ada@acme.dev", "ada@acme", "@acme.dev", "ada@acme.", "a da@acme.dev", "a@b@c.d"].map(email_ok), [true, false, false, false, false, false]);
    }
}
