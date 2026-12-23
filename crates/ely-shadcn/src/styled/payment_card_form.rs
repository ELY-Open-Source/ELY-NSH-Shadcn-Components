//! 0130 PaymentCardForm: number, expiry, security code and holder over a line drawing of the card that turns to its back for the code (reference image 3 form blocks, image 1 orthographic outlines).

use nsh_core::{TransformKind, prelude::*, time::unix_ms};

use crate::{
    ButtonVariant, Size, button, masked_input,
    motion::animate,
    styled::text::typeset,
    text_field,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`PaymentCardForm`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PaymentCardFormVariant {
    /// The drawn card over the fields.
    #[default]
    Card,
    /// The fields alone.
    Fields,
}

/// The props of [`PaymentCardForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaymentCardFormProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// The labels: card number, expiry, security code, holder.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The errors: number, expiry, security code.
    #[prop(default)]
    pub errors: Prop<Vec<SharedString>>,
    /// The pay key's label.
    pub submit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PaymentCardFormVariant>,
}

/// What a [`PaymentCardForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaymentCardFormEvent {
    /// The key was pressed with every field valid: the digits, the expiry as `MMYY`, the code and the holder.
    #[args(number, expiry, cvc, holder)]
    Submit(String, String, String, String),
}

const NUMBER: usize = 0;
const EXPIRY: usize = 1;
const CVC: usize = 2;
const HOLDER: usize = 3;
const NUMBER_MASK: &str = "#### #### #### ####";
const EXPIRY_MASK: &str = "##/##";
const CVC_MASK: &str = "####";
const DIGITS: usize = 16;
const CVC_MIN: usize = 3;
/// ISO/IEC 7810 ID-1: 85.60 × 53.98 mm.
const CARD_RATIO: f32 = 85.60 / 53.98;
/// What an untyped digit shows on the drawn card.
const BLANK: char = '_';
const MS_PER_DAY: f64 = 86_400_000.0;

/// The Luhn checksum of `digits` holds.
fn luhn(digits: &str) -> bool {
    let sum: u32 = digits.chars().rev().filter_map(|c| c.to_digit(10)).enumerate().map(|(i, d)| if i % 2 == 1 { if d * 2 > 9 { d * 2 - 9 } else { d * 2 } } else { d }).sum();
    sum % 10 == 0
}

/// The civil year and month of `ms` since the Unix epoch (Hinnant's days-to-civil).
fn year_month(ms: f64) -> (i64, u32) {
    let z = (ms / MS_PER_DAY).floor() as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(month <= 2), month)
}

/// `MMYY` names a month from this one on.
fn expiry_ok(mmyy: &str) -> bool {
    let (Ok(month), Ok(yy)) = (mmyy[..2].parse::<u32>(), mmyy[2..].parse::<i64>()) else { return false };
    let (year, now) = year_month(unix_ms());
    (1..=12).contains(&month) && (2000 + yy, month) >= (year, now)
}

/// A card form; the drawing turns to its back over `SLOW` while the code is typed; the key reports only valid cards and flags what is missing.
#[component]
pub fn PaymentCardForm(props: PaymentCardFormProps, cx: Scope<PaymentCardFormEvent>) -> impl IntoElement {
    let drawn = move || props.variant.get() == PaymentCardFormVariant::Card;
    let label = move |i: usize| move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let error = move |i: usize| props.errors.with(|e| e.get(i).cloned().unwrap_or_default());
    let (number, expiry, cvc, holder) = (signal(String::new()), signal(String::new()), signal(String::new()), signal(String::new()));
    let (tried, last) = (signal(false), signal(NUMBER));
    let bad_number = move || number.with(|n| if n.len() == DIGITS { !luhn(n) } else { tried.get() });
    let bad_expiry = move || expiry.with(|e| if e.len() == 4 { !expiry_ok(e) } else { tried.get() });
    let bad_cvc = move || tried.get() && cvc.with(|c| c.len() < CVC_MIN);
    let typing_code = move || last.get() == CVC;
    let ready = move || number.with(|n| n.len() == DIGITS && luhn(n)) && expiry.with(|e| e.len() == 4 && expiry_ok(e)) && cvc.with(|c| c.len() >= CVC_MIN) && !holder.with(|h| h.trim().is_empty());
    let turn = animated_value(0.0);
    effect(move || animate(&turn, if typing_code() { 1.0 } else { 0.0 }, motion::SLOW, motion::OUT));
    let face = |e: View| e.absolute().inset(space::S0).p(space::S4).rounded(radius::STANDARD).border(stroke::BORDER).border_color(color::foreground).bg(color::card).overflow_hidden();
    let shown_number = move || {
        number.with(|n| {
            let mut digits = n.chars().chain(std::iter::repeat(BLANK)).take(DIGITS);
            (0..DIGITS / 4).map(|_| digits.by_ref().take(4).collect::<String>()).collect::<Vec<_>>().join(" ")
        })
    };
    let shown_expiry = move || expiry.with(|e| e.chars().chain(std::iter::repeat(BLANK)).take(4).enumerate().fold(String::new(), |mut s, (i, c)| {
        if i == 2 {
            s.push('/');
        }
        s.push(c);
        s
    }));
    let half = |e: View| e.flex_grow(1.0).basis(space::S0);
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .max_w(space::S9 * 6.0)
        .gap(space::S4)
        .child(typeset(text(props.title).number_of_lines(1), text::LABEL).pb(space::S2).border_b(stroke::HAIRLINE).border_color(color::foreground))
        .child(dynamic(move || {
            drawn().then(|| {
                view()
                    .relative()
                    .w_full()
                    .max_w(space::S9 * 5.0)
                    .aspect_ratio(CARD_RATIO)
                    .accessible(false)
                    .child(
                        face(view())
                            .justify_between()
                            .origin_left()
                            .bind_transform(TransformKind::ScaleX, &turn.interpolate(&[0.0, 0.5, 1.0], &[1.0, 0.0, 0.0]))
                            .child(view().w(space::S7).h(space::S6).rounded(radius::MICRO).border(stroke::HAIRLINE).border_color(color::foreground).bg(color::muted).child(view().absolute().top(space::S3).left(space::S0).right(space::S0).h(stroke::HAIRLINE).bg(color::foreground)))
                            .child(typeset(text(shown_number), text::TITLE).number_of_lines(1).text_color(color::card_foreground))
                            .child(
                                view()
                                    .flex_row()
                                    .justify_between()
                                    .gap(space::S2)
                                    .child(typeset(text(move || holder.get()), text::LABEL).number_of_lines(1).flex_shrink(1.0))
                                    .child(typeset(text(shown_expiry), text::LABEL).text_color(color::accent)),
                            ),
                    )
                    .child(
                        face(view())
                            .px(space::S0)
                            .gap(space::S3)
                            .origin_right()
                            .bind_transform(TransformKind::ScaleX, &turn.interpolate(&[0.0, 0.5, 1.0], &[0.0, 0.0, 1.0]))
                            .child(view().w_full().h(space::S7).mt(space::S2).bg(color::foreground))
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap(space::S2)
                                    .px(space::S4)
                                    .child(view().flex_grow(1.0).h(space::S6).bg(color::muted))
                                    .child(typeset(text(move || cvc.get()), text::TITLE).min_w(space::S8).px(space::S2).border(stroke::BORDER).border_color(color::accent)),
                            ),
                    )
            })
        }))
        .child(
            masked_input()
                .label(Prop::bind(label(NUMBER)))
                .mask(NUMBER_MASK)
                .invalid(Prop::bind(bad_number))
                .hint(Prop::bind(move || if bad_number() { error(NUMBER) } else { SharedString::default() }))
                .on_change(move |d: &String| {
                    last.set(NUMBER);
                    number.set(d.clone());
                }),
        )
        .child(
            view()
                .flex_row()
                .gap(space::S3)
                .child(
                    half(view()).child(
                        masked_input()
                            .label(Prop::bind(label(EXPIRY)))
                            .mask(EXPIRY_MASK)
                            .invalid(Prop::bind(bad_expiry))
                            .hint(Prop::bind(move || if bad_expiry() { error(EXPIRY) } else { SharedString::default() }))
                            .on_change(move |d: &String| {
                                last.set(EXPIRY);
                                expiry.set(d.clone());
                            }),
                    ),
                )
                .child(
                    half(view()).child(
                        masked_input()
                            .label(Prop::bind(label(CVC)))
                            .mask(CVC_MASK)
                            .invalid(Prop::bind(bad_cvc))
                            .hint(Prop::bind(move || if bad_cvc() { error(CVC) } else { SharedString::default() }))
                            .on_change(move |d: &String| {
                                last.set(CVC);
                                cvc.set(d.clone());
                            }),
                    ),
                ),
        )
        .child(text_field().label(Prop::bind(label(HOLDER))).on_change(move |t: &String| {
            last.set(HOLDER);
            holder.set(t.to_uppercase());
        }))
        .child(
            button()
                .label(props.submit)
                .variant(ButtonVariant::Accent)
                .size(Size::Large)
                .on_press(move || {
                    tried.set(true);
                    if ready() {
                        cx.emit(PaymentCardFormEvent::Submit(number.get_untracked(), expiry.get_untracked(), cvc.get_untracked(), holder.get_untracked()));
                    }
                }),
        )
}
