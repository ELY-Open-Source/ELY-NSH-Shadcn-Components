//! 0020 OtpInput: `nsh_base::OtpInput`'s one-time code in mono cells, the next cell ringed (reference image 3 0020 OTPINPUT).

use nsh_base::{OtpInputCompleteEvent, OtpInputValidationType};
use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::text_field::{caption, shake},
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The kind of an [`OtpInput`]; `code` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OtpInputVariant {
    /// Digits, shown (image 3 6-DIGIT VERIFICATION).
    #[default]
    Code,
    /// Alias 0021 PinInput: digits shown as bullets, kept out of suggestions.
    Pin,
    /// Letters and digits, upper-cased.
    Letters,
}

/// The props of [`OtpInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OtpInputProps {
    /// The label above the cells, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The code; the input keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// How many cells.
    #[prop(default = 6)]
    pub length: Prop<u32>,
    /// The kind.
    #[prop(default)]
    pub variant: Prop<OtpInputVariant>,
    /// The cell size: 40 × 48, 32 × 40 or 48 × 64 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing; the cells gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The code was rejected: the cells shake once and the bar turns vermilion.
    #[prop(default)]
    pub invalid: Prop<bool>,
}

/// What an [`OtpInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OtpInputEvent {
    /// The code changed: the new code.
    Change(String),
    /// The last cell filled: the code, to verify.
    Complete(String),
}

/// A cell's width, height and digit type at `size`.
fn cell(size: Size) -> (Points, Points, TypeStyle) {
    match size {
        Size::Small => (space::S8, touch_height(space::S10), text::INPUT),
        Size::Default => (space::S10, touch_height(space::S12), text::H3),
        Size::Large => (space::S12, space::S16, text::STAT),
    }
}

/// Theme colors of a cell by state: card fill, input border, ring on the next cell, ink once filled.
const CELL: &str = "bg-card text-card-foreground border-input data-filled:border-foreground focus:border-ring disabled:border-muted-foreground disabled:text-muted-foreground";
/// The caret's color.
const CARET: &str = "bg-ring";

/// Code cells over one native field, rebuilt only when the size changes (typing, paste, one-time-code autofill); a bar under them counts the cells filled in steps.
#[component]
pub fn OtpInput(props: OtpInputProps, cx: Scope<OtpInputEvent>) -> impl IntoElement {
    let (variant, size, invalid, length) = (props.variant, props.size, props.invalid, props.length);
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let filled = animated_value(0.0);
    effect(move || {
        let share = typed.with(|t| t.chars().count()) as f32 / length.get().max(1) as f32;
        animate(&filled, share.min(1.0), motion::FAST, motion::steps(1));
    });
    let offset = animated_value(0.0);
    effect(move || {
        if invalid.get() {
            shake(&offset);
        }
    });
    let cells = dynamic(move || {
        let (w, h, digit) = cell(size.get());
        nsh_base::otp_input()
            .length(length)
            .value(move || Some(SharedString::from(typed.get())))
            .validation_type(move || {
                if variant.get() == OtpInputVariant::Letters { OtpInputValidationType::Alphanumeric } else { OtpInputValidationType::Numeric }
            })
            .masked(move || variant.get() == OtpInputVariant::Pin)
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .groups(move || if length.get() >= 6 { 2_u32 } else { 1 })
            .group_style(|s| s.flex_row().gap(space::S2))
            .cell_class(CELL)
            .cell_style(move |s| {
                s.w(w)
                    .h(h)
                    .items_center()
                    .justify_center()
                    .border(stroke::BORDER)
                    .rounded(radius::MD)
                    .font_family(digit.font)
                    .font_weight(FontWeight(digit.weight))
                    .text_size(digit.size)
                    .line_height(digit.line_height)
            })
            .caret_class(CARET)
            .caret_style(move |s| s.w(stroke::BORDER).h(digit.size))
            .on_change(move |code: &SharedString| {
                typed.set(code.to_string());
                cx.emit(OtpInputEvent::Change(code.to_string()));
            })
            .on_complete(move |done: &OtpInputCompleteEvent| cx.emit(OtpInputEvent::Complete(done.value.to_string())))
    });
    view()
        .gap(space::S2)
        .self_start()
        .child(caption(text(props.label).number_of_lines(1)))
        .child(view().gap(space::S2).bind_transform(TransformKind::TranslateX, &offset).child(cells).child(
            view().h(space::S1).bg(color::muted).overflow_hidden().child(
                view()
                    .size_full()
                    .bg(move || if invalid.get() { color::destructive() } else { color::primary() })
                    .origin_left()
                    .bind_transform(TransformKind::ScaleX, &filled),
            ),
        ))
}
