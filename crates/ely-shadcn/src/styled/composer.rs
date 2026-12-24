//! 0271 Composer: the field a message is written in, with buttons to attach, to add an emoji and to send.

use nsh_core::prelude::*;

use crate::{
    IconButtonVariant, IconGlyph, Size, button,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon_button::icon_button,
        look::{named, raised, ringed, says, wrong},
        text::{fill, typeset},
        toolbar::apart,
    },
    tokens::{color, radius, shadow, size, space, stroke, text},
};

/// The look of a [`Composer`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ComposerVariant {
    /// One row: attach, the field that grows with its lines, emoji, send.
    #[default]
    Default,
    /// The field over a bar with the buttons and the count, for longer messages.
    Card,
}

/// The props of [`Composer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerProps {
    /// What screen readers call the field.
    pub label: Prop<SharedString>,
    /// The text; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The most characters it sends; 0 sets no limit and shows no count.
    #[prop(default)]
    pub max: Prop<u32>,
    /// The words: what screen readers call the buttons that send, attach and add an emoji, the count (`{n}`, `{max}`), and the word on the card's send button. A button without its word is left out.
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
    /// The message was sent, by its button or by Return on desktops; the field empties.
    Send(String),
    /// The button to attach something was pressed.
    Attach,
    /// The button to add an emoji was pressed.
    Emoji,
}

/// Sends once there is something to send and it keeps to the limit.
#[component]
pub fn Composer(props: ComposerProps, cx: Scope<ComposerEvent>) -> impl IntoElement {
    let card = move || props.variant.get() == ComposerVariant::Card;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let draft = signal(props.value.get_untracked().to_string());
    effect(move || draft.set(props.value.get().to_string()));
    let length = move || draft.with(|d| d.chars().count()) as u32;
    let over = move || props.max.get() > 0 && length() > props.max.get();
    let ready = move || draft.with(|d| !d.trim().is_empty()) && !over();
    let send = move || {
        if !untracked(ready) {
            return;
        }
        let message = draft.get_untracked().trim().to_string();
        draft.set(String::new());
        cx.emit(ComposerEvent::Change(String::new()));
        cx.emit(ComposerEvent::Send(message));
    };
    let line = touch_height(size::CONTROL_SMALL);
    let field = move || {
        nsh_base::input()
            .multiline(true)
            .value(draft)
            .label(props.label)
            .accessibility_state(move || AccessibilityState { invalid: over(), ..AccessibilityState::default() })
            .placeholder(move || props.placeholder.get().to_string())
            .submit_behavior(if is_desktop() { SubmitBehavior::Submit } else { SubmitBehavior::Newline })
            .on_change(move |t: &str| {
                draft.set(t.to_string());
                cx.emit(ComposerEvent::Change(t.to_string()));
            })
            .on_submit(move |_: &str| send())
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .min_w(space::S0)
            .min_h(move || if card() { space::S16 } else { line })
            .max_h(space::S16 * 3.0)
            .py((line - text::INPUT.line_height) / 2.0)
            .font_family(text::INPUT.font)
            .font_weight(FontWeight(text::INPUT.weight))
            .text_size(text::INPUT.size)
            .line_height(text::INPUT.line_height)
            .text_color(color::foreground)
            .placeholder_color(move || nsh_core::prelude::color(color::muted_foreground()))
            .caret_color(move || nsh_core::prelude::color(color::foreground()))
    };
    let count = move || {
        when(
            move || props.max.get() > 0 && says(&word(3)),
            move || {
                let words = move || fill(&word(3), &[("n", &length().to_string()), ("max", &props.max.get().to_string())]);
                typeset(text(words).number_of_lines(1), text::CAPTION).flex_shrink(1.0).tabular_nums().text_color(move || if over() { color::destructive() } else { color::muted_foreground() })
            },
        )
    };
    let tool = move |glyph: IconGlyph, at: usize, event: fn() -> ComposerEvent| {
        named(move || word(at), move || icon_button().glyph(glyph).label(move || word(at)).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(move || cx.emit(event())))
    };
    let row = || view().flex_row().items_center().gap(apart(size::CONTROL_SMALL));
    let frame = view()
        .w_full()
        .rounded(radius::XL)
        .border(stroke::BORDER)
        .border_color(color::input)
        .bg(raised)
        .shadow(shadow::XS)
        .focus_within(ringed)
        .style_when(over, wrong)
        .child(dynamic(move || {
            if card() {
                let go = named(move || word(4), move || button().label(move || word(4)).size(Size::Small).flex_shrink(1.0).disabled(Prop::bind(move || !ready())).on_press(send));
                view()
                    .child(view().px(space::S4).pt(space::S2).child(field()))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(space::S2)
                            .p(space::S2)
                            .child(row().child(tool(IconGlyph::Attach, 1, || ComposerEvent::Attach)).child(tool(IconGlyph::Smile, 2, || ComposerEvent::Emoji)))
                            .child(row().gap(space::S3).flex_shrink(1.0).min_w(space::S0).child(count()).child(go)),
                    )
                    .into_element()
            } else {
                let go = named(move || word(0), move || icon_button().glyph(IconGlyph::Send).label(move || word(0)).variant(IconButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || !ready())).on_press(send));
                view()
                    .flex_row()
                    .items_end()
                    .gap(apart(size::CONTROL_SMALL))
                    .p(space::S1_5)
                    .child(when(move || says(&word(1)), move || row().h(line).child(tool(IconGlyph::Attach, 1, || ComposerEvent::Attach))))
                    .child(view().flex_1().min_w(space::S0).pl(move || if !says(&word(1)) { space::S2 } else { space::S0 }).child(field()))
                    .child(row().h(line).max_w(relative(0.6)).child(count()).child(tool(IconGlyph::Smile, 2, || ComposerEvent::Emoji)).child(go))
                    .into_element()
            }
        }));
    state_transition(frame)
}