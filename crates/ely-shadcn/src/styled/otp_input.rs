//! 0020 OtpInput: a one-time code in joined slots, the one that takes the next character ringed.

use nsh_base::{OtpInputCompleteEvent, OtpInputValidationType};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{faded, raised},
        text_field::{caption, field_height, hint_line, shake},
    },
    tokens::{TypeStyle, opacity, radius, shadow, space, stroke, text},
};

/// The kind of an [`OtpInput`]; `code` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OtpInputVariant {
    /// Digits, shown.
    #[default]
    Code,
    /// Alias 0021 PinInput: digits shown as bullets, kept out of suggestions.
    Pin,
    /// Letters and digits, the letters in capitals.
    Letters,
}

/// The props of [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OtpInputProps {
    /// The label above the slots; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The code; the input keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The line under the slots: help, or the error while `invalid`.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// How many characters; six or more stand in two groups.
    #[prop(default = 6)]
    pub length: Prop<u32>,
    /// The kind.
    #[prop(default)]
    pub variant: Prop<OtpInputVariant>,
    /// The side of a slot: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The code was rejected: the slots and hint take the error color and the slots shake once as it turns on.
    #[prop(default)]
    pub invalid: Prop<bool>,
}

/// What an [`OtpInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OtpInputEvent {
    /// The code changed: the new code.
    Change(String),
    /// The last slot was filled: the code, to verify.
    Complete(String),
}

/// The least length that is split into two groups.
const SPLIT: u32 = 6;

/// The type of a character at `size`.
fn character(size: Size) -> TypeStyle {
    if size == Size::Small { text::LABEL } else { TypeStyle { weight: text::LABEL.weight, tracking: 0.0, ..text::TITLE } }
}

/// The classes of a slot by its place and state: neighbors share a border, the next one to fill stands over them in a ring.
fn slot(invalid: bool) -> SharedString {
    let (border, tone, ring, strength) = if invalid { ("destructive", "destructive", "destructive", opacity::ERROR_RING) } else { ("input", "ring", "ring", opacity::RING) };
    let (line, round) = (stroke::BORDER.0, radius::MD.0);
    format!(
        "border-{border} text-foreground -ml-[{line}px] first:ml-0 first:rounded-l-[{round}px] last:rounded-r-[{round}px] focus:z-10 focus:border-{tone} focus:ring-[{}px] focus:ring-{ring}/{} {}",
        stroke::RING.0,
        strength * 100.0,
        faded()
    )
    .into()
}

/// Slots over one native field: typing, paste and the system's one-time-code autofill fill them in order.
#[component]
pub fn OtpInput(props: OtpInputProps, cx: Scope<OtpInputEvent>) -> impl IntoElement {
    let (variant, size, invalid, length) = (props.variant, props.size, props.invalid, props.length);
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let split = move || length.get() >= SPLIT;
    let slots = dynamic(move || {
        let at = size.get();
        let (side, digit) = (field_height(at), character(at));
        nsh_base::otp_input()
            .length(length)
            .value(move || Some(SharedString::from(typed.get())))
            .validation_type(move || if variant.get() == OtpInputVariant::Letters { OtpInputValidationType::Alphanumeric } else { OtpInputValidationType::Numeric })
            .masked(move || variant.get() == OtpInputVariant::Pin)
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .flex_row()
            .gap(space::S6)
            .groups(move || if split() { 2_u32 } else { 1 })
            .group_style(|s| s.flex_row().flex_shrink(1.0))
            .cell_class(move || Some(slot(invalid.get())))
            .cell_style(move |s| {
                state_transition(s)
                    .w(touch_height(side))
                    .h(touch_height(side))
                    .flex_shrink(1.0)
                    .items_center()
                    .justify_center()
                    .border(stroke::BORDER)
                    .bg(raised)
                    .shadow(shadow::XS)
                    .font_family(digit.font)
                    .font_weight(FontWeight(digit.weight))
                    .text_size(digit.size)
                    .line_height(digit.line_height)
                    .tabular_nums()
            })
            .caret_class("bg-foreground")
            .caret_style(move |s| s.w(stroke::BORDER).h(digit.size))
            .on_change(move |code: &SharedString| {
                typed.set(code.to_string());
                cx.emit(OtpInputEvent::Change(code.to_string()));
            })
            .on_complete(move |done: &OtpInputCompleteEvent| cx.emit(OtpInputEvent::Complete(done.value.to_string())))
    });
    // The dash stands in the gap: the rows of slots beside it take their share of the width, as the groups do.
    let dash = dynamic(move || {
        split().then(|| {
            let (first, second) = (length.get().div_ceil(2) as f32, (length.get() / 2) as f32);
            view()
                .absolute()
                .inset(space::S0)
                .flex_row()
                .items_center()
                .pointer_events(PointerEvents::None)
                .child(view().flex_grow(first).basis(space::S0))
                .child(view().w(space::S6).items_center().child(icon().glyph(IconGlyph::Minus).variant(IconVariant::Muted).size(Size::Small)))
                .child(view().flex_grow(second).basis(space::S0))
        })
    });
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(view().relative().self_start().max_w(relative(1.0)).bind_transform(TransformKind::TranslateX, &offset).child(slots).child(dash))
        .child(dynamic(move || (!props.hint.with(|h| h.is_empty())).then(|| hint_line(text(props.hint), invalid))))
}
