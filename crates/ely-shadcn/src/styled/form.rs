//! 0121 Form: a titled sheet of fields over a footer rule; the rule scans while it saves and the status line drops in (reference image 3 form blocks, image 2 module headers).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, LoadingButtonVariant, button, loading_button,
    motion::animate,
    styled::{text::typeset, text_field::shake},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Form`]; `sheet` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormVariant {
    /// A card sheet in a hairline frame with an ink corner tab.
    #[default]
    Sheet,
    /// No frame: the fields on the page, the footer rule alone.
    Bare,
}

/// The props of [`Form`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormProps {
    /// The title over the fields, upper case; screen readers name the form by it.
    pub title: Prop<SharedString>,
    /// The submit key's label.
    pub submit: Prop<SharedString>,
    /// The reset key's label; empty shows none.
    #[prop(default)]
    pub reset: Prop<SharedString>,
    /// The status line under the rule: progress, the result or the error.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// Saving: the submit key spins and the rule scans.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The last submit failed: the status line in the error color, shaken once.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormVariant>,
    /// The fields.
    pub children: Prop<Children>,
}

/// What a [`Form`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormEvent {
    /// The submit key was pressed.
    Submit,
    /// The reset key was pressed.
    Reset,
}

/// A form sheet: the fields, then a rule that a vermilion bar sweeps over `PULSE` while `loading`, the status line and the keys.
#[component]
pub fn Form(props: FormProps, cx: Scope<FormEvent>) -> impl IntoElement {
    let (variant, invalid, loading) = (props.variant, props.invalid, props.loading);
    let sheet = move || variant.get() == FormVariant::Sheet;
    let wide = signal(0.0_f32);
    let (drop, offset) = (animated_value(1.0), animated_value(0.0));
    effect(move || {
        if !props.message.with(|m| m.is_empty()) {
            drop.set(0.0);
            animate(&drop, 1.0, motion::BASE, motion::OUT);
        }
    });
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    view()
        .accessible(true)
        .role(AccessibilityRole::Region)
        .label(props.title)
        .w_full()
        .gap(space::S4)
        .p(move || if sheet() { space::S4 } else { space::S0 })
        .rounded(radius::MD)
        .border(move || if sheet() { stroke::BORDER } else { space::S0 })
        .border_color(color::foreground)
        .bg(move || if sheet() { color::card() } else { AdaptiveColor::TRANSPARENT })
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().w(space::S1).h(text::TITLE.line_height).bg(move || if sheet() { color::foreground() } else { color::primary() }))
                .child(typeset(text(props.title).number_of_lines(1), text::TITLE).text_color(color::foreground)),
        )
        .child(view().gap(space::S4).child(props.children))
        .child(
            view()
                .relative()
                .w_full()
                .h(stroke::BORDER)
                .bg(color::border)
                .overflow_hidden()
                .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
                .child(dynamic(move || {
                    loading.get().then(|| {
                        let sweep = animated_value(0.0);
                        if !reduce_motion() {
                            sweep.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::LINEAR).infinite());
                        }
                        view()
                            .absolute()
                            .top(space::S0)
                            .left(space::S0)
                            .w(space::S16)
                            .h(stroke::BORDER)
                            .bg(color::primary)
                            .bind_transform(TransformKind::TranslateX, &sweep.interpolate(&[0.0, 1.0], &[-space::S16.0, wide.get()]))
                    })
                })),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S3)
                .child(
                    typeset(text(props.message), text::BODY)
                        .flex_grow(1.0)
                        .basis(space::S16)
                        .text_color(move || if invalid.get() { color::destructive() } else { color::muted_foreground() })
                        .bind_opacity(&drop)
                        .bind_transform(TransformKind::TranslateX, &offset),
                )
                .child(dynamic(move || {
                    (!props.reset.with(|r| r.is_empty())).then(|| button().label(props.reset).variant(ButtonVariant::Ghost).on_press(move || cx.emit(FormEvent::Reset)))
                }))
                .child(loading_button().label(props.submit).loading(loading).variant(LoadingButtonVariant::Default).on_press(move || cx.emit(FormEvent::Submit))),
        )
}
