//! 0128 LoginForm: an id, a password, keep-signed-in and the sign-in key, with a forgotten-password link (reference image 3 form blocks, image 2 keys).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    LoadingButtonVariant, PasswordFieldVariant, Size, checkbox, loading_button, password_field,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text::typeset,
        text_field::shake,
    },
    text_field,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`LoginForm`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LoginFormVariant {
    /// A framed card with an ink title strip.
    #[default]
    Card,
    /// The fields on the page under a ruled title.
    Bare,
}

/// The props of [`LoginForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LoginFormProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// The labels: id, password, keep signed in, forgotten password, show password.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The sign-in key's label.
    pub submit: Prop<SharedString>,
    /// The failure from the last attempt; empty shows none.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Signing in: the key spins and the fields wait.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LoginFormVariant>,
}

/// What a [`LoginForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoginFormEvent {
    /// The sign-in key or Return in the password: the id, the password and whether to stay signed in.
    #[args(user, password, remember)]
    Submit(String, String, bool),
    /// The forgotten-password link was pressed.
    Forgot,
}

const USER: usize = 0;
const PASSWORD: usize = 1;
const REMEMBER: usize = 2;
const FORGOT: usize = 3;
const REVEAL: usize = 4;

/// A sign-in card; a failure drops a vermilion strip in under the title and shakes the card once.
#[component]
pub fn LoginForm(props: LoginFormProps, cx: Scope<LoginFormEvent>) -> impl IntoElement {
    let card = move || props.variant.get() == LoginFormVariant::Card;
    let label = move |i: usize| move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (user, password, remember) = (signal(String::new()), signal(String::new()), signal(false));
    let failed = move || !props.error.with(|e| e.is_empty());
    let (offset, drop) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        if failed() {
            shake(&offset);
            drop.set(0.0);
            animate(&drop, 1.0, motion::BASE, motion::OUT);
        }
    });
    let submit = move || {
        if !props.loading.get_untracked() {
            cx.emit(LoginFormEvent::Submit(user.get_untracked(), password.get_untracked(), remember.get_untracked()));
        }
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .max_w(space::S9 * 6.0)
        .rounded(radius::MICRO)
        .border(move || if card() { stroke::HAIRLINE } else { space::S0 })
        .border_color(color::foreground)
        .bg(move || if card() { color::card() } else { AdaptiveColor::TRANSPARENT })
        .overflow_hidden()
        .bind_transform(TransformKind::TranslateX, &offset)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .h(size::PANEL_HEADER)
                .px(move || if card() { space::S4 } else { space::S0 })
                .bg(move || if card() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
                .border_b(stroke::HAIRLINE)
                .border_color(color::foreground)
                .text_color(move || if card() { color::inverse_foreground() } else { color::foreground() })
                .child(view().size(space::S2).rounded(radius::PILL).bg(move || if props.loading.get() { color::accent() } else { color::led_off() }))
                .child(typeset(text(props.title).number_of_lines(1), text::LABEL)),
        )
        .child(dynamic(move || {
            failed().then(|| {
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .px(space::S4)
                    .py(space::S2)
                    .bg(color::accent)
                    .text_color(color::accent_foreground)
                    .bind_opacity(&drop)
                    .bind_transform(TransformKind::TranslateY, &drop.interpolate(&[0.0, 1.0], &[-space::S2.0, 0.0]))
                    .child(icon().glyph(IconGlyph::Alert).variant(IconVariant::Current).size(Size::Small))
                    .child(typeset(text(props.error), text::BODY).flex_shrink(1.0))
            })
        }))
        .child(
            view()
                .gap(space::S4)
                .p(move || if card() { space::S4 } else { space::S0 })
                .pt(space::S4)
                .pointer_events(move || if props.loading.get() { PointerEvents::None } else { PointerEvents::Auto })
                .child(text_field().label(Prop::bind(label(USER))).invalid(Prop::bind(failed)).on_change(move |t: &String| user.set(t.clone())))
                .child(
                    password_field()
                        .label(Prop::bind(label(PASSWORD)))
                        .reveal(Prop::bind(label(REVEAL)))
                        .variant(PasswordFieldVariant::Current)
                        .invalid(Prop::bind(failed))
                        .on_change(move |t: &String| password.set(t.clone()))
                        .on_submit(move |_: &String| submit()),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(space::S3)
                        .child(checkbox().label(Prop::bind(label(REMEMBER))).checked(Prop::bind(move || remember.get())).on_change(move |on: &bool| remember.set(*on)))
                        .child(
                            state_transition(nsh_base::link())
                                .accessibility_label(move || Some(label(FORGOT)()))
                                .on_press(move || cx.emit(LoginFormEvent::Forgot))
                                .min_h(touch_height(size::CONTROL_SMALL))
                                .justify_center()
                                .text_color(color::muted_foreground)
                                .hover(|s| s.text_color(color::foreground))
                                .focus_visible(|s| s.text_color(color::ring))
                                .child(typeset(text(Prop::bind(label(FORGOT))), text::LABEL).underline()),
                        ),
                )
                .child(loading_button().label(props.submit).loading(props.loading).variant(LoadingButtonVariant::Primary).size(Size::Large).on_press(move || submit())),
        )
}
