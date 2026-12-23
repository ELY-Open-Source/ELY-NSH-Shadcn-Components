//! 0271 Composer: the line a message is written in, with attach, emoji and send keys and a character count (reference image 3 TEXTFIELD, image 2 CONFIRM ACTION key).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, IconGlyph, Size, icon,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon_button::icon_button, text::typeset, text_field::caption},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Composer`]; `bar` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ComposerVariant {
    /// One framed row: attach, the growing line, emoji, send.
    #[default]
    Bar,
    /// A framed card: the text on top, the keys and the count on a rule below.
    Card,
}

/// The props of [`Composer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerProps {
    /// What screen readers call the field; the card shows it upper case above.
    pub label: Prop<SharedString>,
    /// The text; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The most characters; 0 sets no limit and hides the count.
    #[prop(default)]
    pub max: Prop<u32>,
    /// The words: send, attach, emoji keys, the count (`{n}`, `{max}`), the card's send key.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ComposerVariant>,
}

/// What a [`Composer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerEvent {
    /// The text changed.
    Change(String),
    /// The message was sent; the field empties.
    Send(String),
    /// The attach key was pressed.
    Attach,
    /// The emoji key was pressed.
    Emoji,
}

/// A composer: the send key fills vermilion from the left once there is something to send, the glyph flies off up-right as the message goes, and the count turns red past the limit.
#[component]
pub fn Composer(props: ComposerProps, cx: Scope<ComposerEvent>) -> impl IntoElement {
    let card = move || props.variant.get() == ComposerVariant::Card;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let draft = signal(props.value.get_untracked().to_string());
    effect(move || draft.set(props.value.get().to_string()));
    let length = move || draft.with(|d| d.chars().count()) as u32;
    let over = move || props.max.get() > 0 && length() > props.max.get();
    let ready = move || draft.with(|d| !d.trim().is_empty()) && !over();
    let (fill, fly) = (animated_value(0.0), animated_value(0.0));
    effect(move || animate(&fill, if ready() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let send = move || {
        if !ready() {
            return;
        }
        let message = draft.get_untracked().trim().to_string();
        draft.set(String::new());
        if !reduce_motion() {
            fly.keyframes([Keyframe::new(0.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
        }
        cx.emit(ComposerEvent::Change(String::new()));
        cx.emit(ComposerEvent::Send(message));
    };
    let field = move || {
        nsh_base::input()
            .multiline(true)
            .value(draft)
            .label(props.label)
            .placeholder(move || props.placeholder.get().to_string())
            .submit_behavior(if is_desktop() { SubmitBehavior::Submit } else { SubmitBehavior::Newline })
            .on_change(move |t: &str| {
                draft.set(t.to_string());
                cx.emit(ComposerEvent::Change(t.to_string()));
            })
            .on_submit(move |_: &str| send())
            .flex_1()
            .min_w(space::S0)
            .min_h(move || if card() { space::S9 + space::S4 } else { touch_height(size::CONTROL) })
            .max_h(space::S9 * 2.0)
            .py(space::S2)
            .font_family(text::BODY.font)
            .font_weight(FontWeight(text::BODY.weight))
            .text_size(text::BODY.size)
            .line_height(text::BODY.line_height)
            .text_color(color::foreground)
            .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
            .caret_color(move || nsh_core::prelude::color(color::ring()))
    };
    let key = move || {
        state_transition(
            nsh_base::button()
                .accessibility_label(move || Some(word(0)))
                .disabled(move || !ready())
                .on_press(send)
                .relative()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(space::S2)
                .h(touch_height(size::CONTROL))
                .min_w(touch_height(size::CONTROL))
                .px(move || if card() { space::S3 } else { space::S0 })
                .rounded(radius::KEY)
                .border(stroke::BORDER)
                .border_color(move || if ready() { color::accent() } else { color::border() })
                .overflow_hidden()
                .focus(|s| s.border_color(color::ring))
                .child(view().absolute().inset(space::S0).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &fill))
                .child(
                    view()
                        .text_color(move || if ready() { color::inverse_foreground() } else { color::muted_foreground() })
                        .bind_opacity(&fly.interpolate(&[0.0, 0.5, 1.0], &[1.0, 0.0, 0.0]))
                        .bind_transform(TransformKind::TranslateX, &fly.interpolate(&[0.0, 1.0], &[0.0, space::S5.0]))
                        .bind_transform(TransformKind::TranslateY, &fly.interpolate(&[0.0, 1.0], &[0.0, -space::S5.0]))
                        .child(icon().glyph(IconGlyph::Send).size(Size::Small)),
                )
                .child(when(card, move || typeset(text(move || word(4)), text::LABEL).uppercase().text_color(move || if ready() { color::inverse_foreground() } else { color::muted_foreground() }))),
        )
    };
    let count = move || {
        typeset(text(move || word(3).replace("{n}", &length().to_string()).replace("{max}", &props.max.get().to_string())), text::MICRO)
            .text_color(move || if over() { color::destructive() } else { color::muted_foreground() })
            .style_when(move || props.max.get() == 0, |s| s.hidden())
    };
    let tool = move |glyph: IconGlyph, at: usize, event: fn() -> ComposerEvent| icon_button().glyph(glyph).label(move || word(at)).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(event()));
    let frame = view()
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if over() { color::destructive() } else { color::foreground() })
        .bg(color::card)
        .focus_within(|s| s.border_color(color::ring))
        .child(dynamic(move || {
            if card() {
                view()
                    .child(view().px(space::S3).child(field()))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(space::S1)
                            .p(space::S2)
                            .border_t(stroke::HAIRLINE)
                            .border_color(color::border)
                            .child(tool(IconGlyph::Attach, 1, || ComposerEvent::Attach))
                            .child(tool(IconGlyph::Smile, 2, || ComposerEvent::Emoji))
                            .child(view().flex_1())
                            .child(count())
                            .child(key()),
                    )
                    .into_element()
            } else {
                view()
                    .flex_row()
                    .items_end()
                    .gap(space::S1)
                    .p(space::S1)
                    .child(tool(IconGlyph::Attach, 1, || ComposerEvent::Attach))
                    .child(field())
                    .child(view().items_end().gap(space::S1).child(count()))
                    .child(tool(IconGlyph::Smile, 2, || ComposerEvent::Emoji))
                    .child(key())
                    .into_element()
            }
        }));
    view().w_full().gap(space::S2).child(when(card, move || caption(text(props.label).number_of_lines(1)))).child(frame)
}
