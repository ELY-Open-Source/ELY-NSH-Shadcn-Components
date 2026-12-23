//! 0129 SignupForm: name, email, a new password with its strength meter, the confirmation and the terms (reference image 3 form blocks, image 7 segment meters).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, PasswordFieldVariant, Size, TextFieldVariant, button, checkbox, password_field,
    motion::animate,
    styled::text::typeset,
    text_field,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SignupForm`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SignupFormVariant {
    /// A framed card.
    #[default]
    Card,
    /// The fields on the page under a ruled title.
    Bare,
}

/// The props of [`SignupForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SignupFormProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// The labels: name, email, password, confirmation, terms.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The strength names, weakest first.
    #[prop(default)]
    pub strength: Prop<Vec<SharedString>>,
    /// What screen readers hear on the meter; `{name}` is the strength.
    pub strength_label: Prop<SharedString>,
    /// The errors: passwords differ, email not valid.
    #[prop(default)]
    pub errors: Prop<Vec<SharedString>>,
    /// The create key's label.
    pub submit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SignupFormVariant>,
}

/// What a [`SignupForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignupFormEvent {
    /// Every field is valid and the key was pressed: the name, the email and the password.
    #[args(name, email, password)]
    Submit(String, String, String),
}

const NAME: usize = 0;
const EMAIL: usize = 1;
const PASSWORD: usize = 2;
const CONFIRM: usize = 3;
const TERMS: usize = 4;
const MISMATCH: usize = 0;
const BAD_EMAIL: usize = 1;
/// Segments of the meter.
const LEVELS: usize = 3;
/// Characters for the length mark.
const LONG: usize = 12;
const MIN: usize = 8;

/// Strength 0 (empty) to `LEVELS`: length, mixed case, digits and symbols count.
fn strength(p: &str) -> usize {
    if p.is_empty() {
        return 0;
    }
    let marks = [
        p.chars().count() >= MIN,
        p.chars().count() >= LONG,
        p.chars().any(char::is_lowercase) && p.chars().any(char::is_uppercase),
        p.chars().any(|c| c.is_ascii_digit()),
        p.chars().any(|c| !c.is_alphanumeric()),
    ];
    match marks.iter().filter(|m| **m).count() {
        0..=1 => 1,
        2..=3 => 2,
        _ => LEVELS,
    }
}

/// Whether `email` reads as an address: one `@` with a dotted domain after it, no spaces.
fn email_ok(email: &str) -> bool {
    match email.split_once('@') {
        Some((user, domain)) => !user.is_empty() && !email.contains(char::is_whitespace) && !domain.contains('@') && domain.split('.').filter(|p| !p.is_empty()).count() >= 2 && !domain.ends_with('.'),
        None => false,
    }
}

/// A sign-up card; the meter's segments fill in turn as the password grows strong, the key wakes once all is valid.
#[component]
pub fn SignupForm(props: SignupFormProps, cx: Scope<SignupFormEvent>) -> impl IntoElement {
    let card = move || props.variant.get() == SignupFormVariant::Card;
    let label = move |i: usize| move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let error = move |i: usize| props.errors.with(|e| e.get(i).cloned().unwrap_or_default());
    let (name, email, password, confirm, terms) = (signal(String::new()), signal(String::new()), signal(String::new()), signal(String::new()), signal(false));
    let level = move || password.with(|p| strength(p));
    let bad_email = move || email.with(|e| !e.is_empty() && !email_ok(e));
    let mismatch = move || confirm.with(|c| !c.is_empty()) && confirm.get() != password.get();
    let ready = move || !name.with(String::is_empty) && email.with(|e| email_ok(e)) && level() >= 2 && !mismatch() && !confirm.with(String::is_empty) && terms.get();
    let tone = move || match level() {
        1 => color::destructive(),
        2 => color::signal(),
        _ => color::primary(),
    };
    let segment = move |i: usize| {
        let fill = animated_value(0.0);
        effect(move || animate(&fill, if level() > i { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        view()
            .flex_grow(1.0)
            .basis(space::S0)
            .h(space::S1)
            .bg(color::muted)
            .overflow_hidden()
            .child(view().size_full().bg(tone).origin_left().bind_transform(TransformKind::ScaleX, &fill))
    };
    let shown = move || props.strength.with(|s| level().checked_sub(1).and_then(|l| s.get(l).cloned()).unwrap_or_default());
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .max_w(space::S9 * 6.0)
        .gap(space::S4)
        .p(move || if card() { space::S4 } else { space::S0 })
        .rounded(radius::MICRO)
        .border(move || if card() { stroke::HAIRLINE } else { space::S0 })
        .border_color(color::foreground)
        .bg(move || if card() { color::card() } else { AdaptiveColor::TRANSPARENT })
        .child(typeset(text(props.title).number_of_lines(1), text::TITLE).pb(space::S2).border_b(stroke::HAIRLINE).border_color(color::foreground))
        .child(text_field().label(Prop::bind(label(NAME))).on_change(move |t: &String| name.set(t.clone())))
        .child(
            text_field()
                .label(Prop::bind(label(EMAIL)))
                .variant(TextFieldVariant::Email)
                .invalid(Prop::bind(bad_email))
                .hint(Prop::bind(move || if bad_email() { error(BAD_EMAIL) } else { SharedString::default() }))
                .on_change(move |t: &String| email.set(t.clone())),
        )
        .child(
            view()
                .gap(space::S2)
                .child(password_field().label(Prop::bind(label(PASSWORD))).variant(PasswordFieldVariant::New).on_change(move |t: &String| password.set(t.clone())))
                .child(
                    view()
                        .accessible(true)
                        .role(AccessibilityRole::Progressbar)
                        .label(move || props.strength_label.with(|l| l.replace("{name}", &shown())))
                        .flex_row()
                        .items_center()
                        .gap(space::S1)
                        .child(segment(0))
                        .child(segment(1))
                        .child(segment(2))
                        .child(typeset(text(shown), text::MICRO).uppercase().w(space::S9).text_color(tone)),
                ),
        )
        .child(
            password_field()
                .label(Prop::bind(label(CONFIRM)))
                .variant(PasswordFieldVariant::New)
                .invalid(Prop::bind(mismatch))
                .hint(Prop::bind(move || if mismatch() { error(MISMATCH) } else { SharedString::default() }))
                .on_change(move |t: &String| confirm.set(t.clone())),
        )
        .child(checkbox().label(Prop::bind(label(TERMS))).checked(Prop::bind(move || terms.get())).on_change(move |on: &bool| terms.set(*on)))
        .child(
            button()
                .label(props.submit)
                .variant(ButtonVariant::Primary)
                .size(Size::Large)
                .disabled(Prop::bind(move || !ready()))
                .on_press(move || cx.emit(SignupFormEvent::Submit(name.get_untracked(), email.get_untracked(), password.get_untracked()))),
        )
}
