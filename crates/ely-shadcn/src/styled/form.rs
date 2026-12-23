//! 0121 Form: a titled set of fields over a bar with its status, a reset and a submit button.

use nsh_core::{LiveRegion, TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, button, loading_button,
    styled::{
        icon::{IconGlyph, icon},
        look,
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
    /// The submit button's label.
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
        .child(dynamic(move || (!body.with(|b| b.is_empty())).then(|| typeset(text(body), text::BODY).text_color(color::muted_foreground))))
}

/// `words` with each `{key}` of `values` filled in one pass: a value that reads like a key itself comes out as it is.
pub(crate) fn fill(words: &str, values: &[(&str, &str)]) -> String {
    let (mut filled, mut rest) = (String::with_capacity(words.len()), words);
    while let Some(at) = rest.find('{') {
        filled.push_str(&rest[..at]);
        let open = &rest[at + 1..];
        match values.iter().find_map(|(key, value)| Some((value, open.strip_prefix(key)?.strip_prefix('}')?))) {
            Some((value, after)) => {
                filled.push_str(value);
                rest = after;
            }
            None => {
                filled.push('{');
                rest = open;
            }
        }
    }
    filled + rest
}

/// What its spinner and the gap after it add to the submit button.
const SPINNER: Points = space::S6;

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
    // The status gives the spinner its room, so that sending never moves the buttons to another line.
    let least = move || space::S16 * 2.0 - if props.loading.get() { SPINNER } else { space::S0 };
    let status = view()
        .flex_1()
        .min_w(least)
        .flex_row()
        .gap(space::S2)
        .accessibility_live_region(|| LiveRegion::Polite)
        .text_color(move || if invalid.get() { color::destructive() } else { color::muted_foreground() })
        .style_when(move || message.with(|m| m.is_empty()), |s| s.hidden())
        .bind_transform(TransformKind::TranslateX, &offset)
        .child(dynamic(move || invalid.get().then(|| view().h(text::BODY.line_height).justify_center().child(icon().glyph(IconGlyph::Alert).size(Size::Small)))))
        .child(typeset(text(message), text::BODY).flex_shrink(1.0));
    let buttons = view()
        .flex_row()
        .gap(space::S2)
        .ml(auto())
        .child(dynamic(move || {
            (!props.reset.with(|r| r.is_empty())).then(|| button().label(props.reset).variant(ButtonVariant::Outline).size(size).on_press(move || cx.emit(FormEvent::Reset)))
        }))
        .child(loading_button().label(props.submit).loading(props.loading).size(size).on_press(move || cx.emit(FormEvent::Submit)));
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

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn a_value_that_reads_like_a_key_comes_out_as_it_is() {
        let values = [("name", "{field}"), ("field", "up")];
        assert_eq!(fill("sort by {name}, {field}", &values), "sort by {field}, up");
        assert_eq!(fill("{other} {name {name}", &values), "{other} {name {field}");
        assert_eq!(fill("", &values), "");
    }
}
