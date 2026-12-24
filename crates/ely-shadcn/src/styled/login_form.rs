//! 0128 LoginForm: an email, a password and a button, with a link for a forgotten password.

use nsh_core::prelude::*;

use crate::{
    Size, TextFieldVariant, checkbox, loading_button, password_field,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        form::{frame, head},
        icon::{IconGlyph, icon},
        look::{named as shown, ringed, says},
        text::{measure, typeset},
    },
    text_field,
    tokens::{color, opacity, radius, space, stroke, text},
};

/// The look of a [`LoginForm`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LoginFormVariant {
    /// A card.
    #[default]
    Card,
    /// No frame, for a page or a dialog of its own.
    Plain,
}

/// The props of [`LoginForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LoginFormProps {
    /// The title.
    pub title: Prop<SharedString>,
    /// The line under the title; empty shows none.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// The labels: email, password, stay signed in, forgotten password, and what screen readers say for the button that shows the password; what has none is left out.
    pub labels: Prop<Vec<SharedString>>,
    /// The button's label; empty shows no button.
    pub submit: Prop<SharedString>,
    /// Why the last attempt failed; empty means it did not. Both fields are marked while it is set.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Signing in: the button turns a spinner and the fields take no input.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LoginFormVariant>,
}

/// What a [`LoginForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoginFormEvent {
    /// The button, or Return in a field: what was typed, and whether to stay signed in.
    #[args(user, password, remember)]
    Submit(String, String, bool),
    /// The link for a forgotten password was pressed.
    Forgot,
}

const USER: usize = 0;
const PASSWORD: usize = 1;
const REMEMBER: usize = 2;
const FORGOT: usize = 3;
const REVEAL: usize = 4;

/// The fields keep what was typed after a failure, so that one of them can be corrected.
#[component]
pub fn LoginForm(props: LoginFormProps, cx: Scope<LoginFormEvent>) -> impl IntoElement {
    let loading = props.loading;
    let words = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let label = move |i: usize| Prop::bind(move || words(i));
    let named = move |i: usize| says(&words(i));
    let (user, password, remember) = (signal(String::new()), signal(String::new()), signal(false));
    // A field that goes takes what was typed with it.
    effect(move || if !named(USER) { user.set(String::new()) });
    effect(move || if !named(PASSWORD) { password.set(String::new()) });
    effect(move || if !named(REMEMBER) { remember.set(false) });
    let failed = move || props.error.with(|e| says(e));
    let submit = move || {
        if !loading.get_untracked() {
            cx.emit(LoginFormEvent::Submit(user.get_untracked(), password.get_untracked(), remember.get_untracked()));
        }
    };
    let failure = dynamic(move || {
        failed().then(|| {
            view()
                .role(AccessibilityRole::Alert)
                .flex_row()
                .gap(space::S2)
                .px(space::S3)
                .py(space::S2)
                .rounded(radius::MD)
                .bg(|| color::destructive().opacity(opacity::TINT))
                .text_color(color::destructive)
                .child(view().h(text::BODY.line_height).justify_center().child(icon().glyph(IconGlyph::Alert).size(Size::Small)))
                .child(typeset(text(props.error), text::BODY).flex_1())
        })
    });
    // The link stands at the end of the password's label, grown upwards on touch screens to stay clear of the box, or under the box without room for both.
    let line = text::LABEL.line_height;
    let wide = signal(f32::INFINITY);
    let beside = move || measure(&words(PASSWORD), text::LABEL) + space::S4.0 + (measure(&words(FORGOT), text::BODY) + stroke::BORDER.0 * 2.0).max(touch_min().0) <= wide.get();
    let forgot = move || {
        let link = nsh_base::link()
            .accessibility_label(move || Some(words(FORGOT)))
            .on_press(move || cx.emit(LoginFormEvent::Forgot))
            .group()
            .self_end()
            .style_when(beside, |s| s.absolute().top(line - touch_height(line)).right(space::S0))
            .h(touch_height(line))
            .min_w(touch_min())
            .max_w(relative(1.0))
            .justify_end()
            .rounded(radius::SM)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .text_color(color::muted_foreground)
            .hover(|s| s.text_color(color::foreground))
            .focus_visible(ringed)
            .child(typeset(text(label(FORGOT)).number_of_lines(1), text::BODY).underline().underline_offset(space::S1).text_decoration_color(AdaptiveColor::TRANSPARENT).group_hover(|s| s.text_decoration_color(color::foreground)));
        state_transition(link)
    };
    let secret = move || {
        password_field()
            .label(label(PASSWORD))
            .words(Prop::bind(move || vec![label(REVEAL).get()]))
            .disabled(loading)
            .invalid(Prop::bind(failed))
            .on_change(move |t: &String| password.set(t.clone()))
            .on_submit(move |_: &String| submit())
    };
    frame(view(), move || props.variant.get() == LoginFormVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .max_w(space::S16 * 6.0)
        .child(head(props.title, props.description))
        .child(failure)
        .child(when(move || named(USER), move || {
            text_field()
                .label(label(USER))
                .variant(TextFieldVariant::Email)
                .disabled(loading)
                .invalid(Prop::bind(failed))
                .on_change(move |t: &String| user.set(t.clone()))
                .on_submit(move |_: &String| submit())
        }))
        .child(when(move || named(PASSWORD), move || view().on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0)).child(secret()).child(when(move || named(FORGOT), forgot))))
        .child(when(move || named(REMEMBER), move || checkbox().label(label(REMEMBER)).disabled(loading).checked(remember).on_change(move |on: &bool| remember.set(*on))))
        .child(shown(move || props.submit.get(), move || loading_button().label(props.submit).loading(loading).on_press(submit)))
}
