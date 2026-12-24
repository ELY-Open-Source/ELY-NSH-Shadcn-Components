//! 0121 Form: a titled set of fields over a bar with its status, a reset and a submit button.

use nsh_core::{LiveRegion, TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, button, loading_button,
    styled::{
        icon::{IconGlyph, icon},
        loading_button::growth,
        look::{self, says},
        text::typeset,
        text_field::shake,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`Form`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormVariant {
    /// A card, the status and the buttons in a shaded bar at its foot.
    #[default]
    Card,
    /// No frame, for fields that stand on the page or in a dialog.
    Plain,
}

/// The props of [`Form`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormProps {
    /// The title over the fields; screen readers name the form by it.
    pub title: Prop<SharedString>,
    /// The submit button's label; empty shows no button.
    pub submit: Prop<SharedString>,
    /// The reset button's label; empty shows no button.
    #[prop(default)]
    pub reset: Prop<SharedString>,
    /// The line beside the buttons: a note, the progress, the result or the error. Screen readers hear it change.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// It is being sent: the submit button turns a spinner and takes no presses.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The last submit failed: `message` takes the error color and an icon, and shakes once.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormVariant>,
    /// The fields, 24 pt apart.
    pub children: Prop<Children>,
}

/// What a [`Form`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormEvent {
    /// The submit button was pressed.
    Submit,
    /// The reset button was pressed.
    Reset,
}

/// `element` around the parts of a form, 24 pt apart: a card, or nothing while `plain`.
pub(crate) fn frame(element: View, plain: impl Fn() -> bool + 'static) -> View {
    look::card(element).w_full().gap(space::S6).p(space::S6).style_when(plain, |s| {
        s.p(space::S0).rounded(radius::NONE).border(space::S0).bg(AdaptiveColor::TRANSPARENT).shadow_none()
    })
}

/// The title of a form over a line of `body`; an empty line shows none.
pub(crate) fn head(title: Prop<SharedString>, body: Prop<SharedString>) -> View {
    view()
        .gap(space::S1_5)
        .child(typeset(text(title), text::TITLE).role(AccessibilityRole::Header).text_color(color::foreground))
        .child(dynamic(move || body.with(|b| says(b)).then(|| typeset(text(body), text::BODY).text_color(color::muted_foreground))))
}

/// The fields over the bar; on narrow screens the buttons go under the status.
#[component]
pub fn Form(props: FormProps, cx: Scope<FormEvent>) -> impl IntoElement {
    let (invalid, message) = (props.invalid, props.message);
    let card = move || props.variant.get() == FormVariant::Card;
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let size = Prop::bind(move || if card() { Size::Small } else { Size::Default });
    // The buttons keep the spinner's room, so that sending never moves one to another line.
    let spare = move || if props.loading.get() || !props.submit.with(|s| says(s)) { space::S0 } else { props.submit.with(|s| growth(s, size.get())) };
    let status = view()
        .flex_1()
        .min_w(space::S16 + space::S10)
        .flex_row()
        .gap(space::S2)
        .accessibility_live_region(|| LiveRegion::Polite)
        .text_color(move || if invalid.get() { color::destructive() } else { color::muted_foreground() })
        .style_when(move || !message.with(|m| says(m)), |s| s.hidden())
        .bind_transform(TransformKind::TranslateX, &offset)
        .child(dynamic(move || invalid.get().then(|| view().h(text::BODY.line_height).justify_center().child(icon().glyph(IconGlyph::Alert).size(Size::Small)))))
        .child(typeset(text(message), text::BODY).flex_shrink(1.0));
    let buttons = view()
        .flex_row()
        .flex_wrap()
        .justify_end()
        .max_w(relative(1.0))
        .gap_x(space::S2)
        .gap_y(if is_desktop() { space::S2 } else { space::S3 })
        .ml(auto())
        .pl(spare)
        .child(dynamic(move || {
            props.reset.with(|r| says(r)).then(|| button().label(props.reset).variant(ButtonVariant::Outline).size(size).on_press(move || cx.emit(FormEvent::Reset)))
        }))
        .child(look::named(move || props.submit.get(), move || loading_button().label(props.submit).loading(props.loading).size(size).on_press(move || cx.emit(FormEvent::Submit))));
    frame(view(), move || !card())
        .role(AccessibilityRole::Region)
        .label(props.title)
        .style_when(card, |s| s.p(space::S0).gap(space::S0).overflow_hidden())
        .child(
            view()
                .gap(space::S6)
                .style_when(card, |s| s.p(space::S6))
                .child(head(props.title, Prop::from(SharedString::default())))
                .child(view().gap(space::S6).child(props.children)),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S3)
                .style_when(card, |s| s.px(space::S6).py(space::S3).border_t(stroke::BORDER).border_color(color::border).bg(color::muted))
                .child(status)
                .child(buttons),
        )
}
