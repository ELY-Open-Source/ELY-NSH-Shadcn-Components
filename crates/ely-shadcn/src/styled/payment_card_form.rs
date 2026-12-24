//! 0130 PaymentCardForm: a card's number with its network, its expiry beside its code, and its holder.

use nsh_core::{prelude::*, time::unix_ms};

use crate::{
    BadgeVariant, Size, badge, button, masked_input,
    adaptive::touch_height,
    styled::{
        form::{frame, head},
        look::{named as shown_if, says},
        text_field::field_height,
    },
    text_field,
    tokens::{space, text},
};

/// The look of a [`PaymentCardForm`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PaymentCardFormVariant {
    /// A card.
    #[default]
    Card,
    /// No frame, for a checkout page or a dialog.
    Plain,
}

/// The props of [`PaymentCardForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaymentCardFormProps {
    /// The title.
    pub title: Prop<SharedString>,
    /// The labels: number, expiry, security code, holder; a field without one is left out and not asked for.
    pub labels: Prop<Vec<SharedString>>,
    /// The errors, in the order of `labels`.
    #[prop(default)]
    pub errors: Prop<Vec<SharedString>>,
    /// What screen readers say for the card network found from the number; `{name}` is its name.
    #[prop(default)]
    pub network: Prop<SharedString>,
    /// The button's label; empty shows no button.
    pub submit: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PaymentCardFormVariant>,
}

/// What a [`PaymentCardForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaymentCardFormEvent {
    /// The button was pressed with every field right: the digits, the expiry as `MMYY`, the code and the holder in capitals.
    #[args(number, expiry, cvc, holder)]
    Submit(String, String, String, String),
}

const NUMBER: usize = 0;
const EXPIRY: usize = 1;
const CVC: usize = 2;
const HOLDER: usize = 3;
const EXPIRY_MASK: &str = "##/##";
/// The digits of the shortest security code.
const CVC_MIN: usize = 3;
const AMEX: &str = "Amex";
/// Below this width the network stands over the box, not in it.
const FOLD: f32 = space::S16.0 * 4.0;
const MS_PER_DAY: f64 = 86_400_000.0;

/// The networks, each with the first and the last number its cards start with.
const NETWORKS: [(&str, u32, u32); 8] =
    [("Visa", 4, 4), ("Mastercard", 51, 55), ("Mastercard", 2221, 2720), (AMEX, 34, 34), (AMEX, 37, 37), ("Discover", 65, 65), ("Discover", 644, 649), ("Discover", 6011, 6011)];

/// The network of the card whose number starts with `digits`, once they tell.
fn network(digits: &str) -> Option<&'static str> {
    NETWORKS
        .iter()
        .find(|(_, first, last)| {
            let start = digits.get(..first.to_string().len()).and_then(|d| d.parse::<u32>().ok());
            start.is_some_and(|start| (*first..=*last).contains(&start))
        })
        .map(|(name, ..)| *name)
}

/// How a number of `network` is grouped.
fn grouping(network: Option<&str>) -> &'static str {
    if network == Some(AMEX) { "#### ###### #####" } else { "#### #### #### ####" }
}

/// How many digits a number of `network` has.
fn digits(network: Option<&str>) -> usize {
    grouping(network).chars().filter(|c| *c == '#').count()
}

/// The security code of a card of `network`: as many digits as it has there, or room for the longest while the number tells none.
fn code_mask(network: Option<&str>) -> &'static str {
    if network.is_none_or(|n| n == AMEX) { "####" } else { "###" }
}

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

/// A number or a date is checked once it is all there; pressing the button checks everything and marks what is missing.
#[component]
pub fn PaymentCardForm(props: PaymentCardFormProps, cx: Scope<PaymentCardFormEvent>) -> impl IntoElement {
    let named = move |i: usize| props.labels.with(|l| l.get(i).is_some_and(|l| says(l)));
    let label = move |i: usize| Prop::bind(move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default()));
    let error = move |i: usize, wrong: bool| if wrong { props.errors.with(|e| e.get(i).cloned().unwrap_or_default()) } else { SharedString::default() };
    let (number, expiry, cvc, holder) = (signal(String::new()), signal(String::new()), signal(String::new()), signal(String::new()));
    // A field that goes takes what was typed with it.
    effect(move || if !named(NUMBER) { number.set(String::new()) });
    effect(move || if !named(EXPIRY) { expiry.set(String::new()) });
    effect(move || if !named(CVC) { cvc.set(String::new()) });
    effect(move || if !named(HOLDER) { holder.set(String::new()) });
    let tried = signal(false);
    let found = computed(move || number.with(|n| network(n)));
    // What the boxes show: another network may cut the end off what was typed.
    let card = move || number.with(|n| n.chars().take(digits(found.get())).collect::<String>());
    let code = move || cvc.with(|c| c.chars().take(code_mask(found.get()).len()).collect::<String>());
    let number_ok = move || !named(NUMBER) || card().len() == digits(found.get()) && luhn(&card());
    let date_ok = move || !named(EXPIRY) || expiry.with(|e| e.len() == 4 && expiry_ok(e));
    let code_ok = move || !named(CVC) || code().len() >= if found.get().is_some() { code_mask(found.get()).len() } else { CVC_MIN };
    let holder_ok = move || !named(HOLDER) || !holder.with(|h| h.trim().is_empty());
    let bad_number = move || !number_ok() && (tried.get() || card().len() == digits(found.get()));
    let bad_date = move || !date_ok() && (tried.get() || expiry.with(String::len) == 4);
    let bad_code = move || !code_ok() && tried.get();
    let bad_holder = move || !holder_ok() && tried.get();
    let pay = move || {
        tried.set(true);
        if untracked(|| number_ok() && date_ok() && code_ok() && holder_ok()) {
            cx.emit(PaymentCardFormEvent::Submit(untracked(card), expiry.get_untracked(), untracked(code), holder.get_untracked().to_uppercase()));
        }
    };
    let masked = move |i: usize, typed: Signal<String>, wrong: Prop<bool>| {
        masked_input()
            .label(label(i))
            .value(Prop::bind(move || SharedString::from(typed.get())))
            .invalid(wrong)
            .hint(Prop::bind(move || error(i, wrong.get())))
            .on_change(move |d: &String| typed.set(d.clone()))
    };
    let wide = signal(f32::INFINITY);
    let shown = computed(move || if bad_number() { None } else { found.get() });
    // It lies over the end of the box, where the mark of a wrong number shows instead.
    let mark = move || {
        dynamic(move || {
            shown.get().map(|name| {
                view()
                    .absolute()
                    .right(space::S3)
                    .bottom(space::S0)
                    .h(touch_height(field_height(Size::Default)))
                    .justify_center()
                    .pointer_events(PointerEvents::None)
                    .style_when(move || wide.get() < FOLD, |s| s.right(space::S0).bottom(auto()).top(space::S0).h(text::LABEL.line_height))
                    .child(badge().label(name).announce(Prop::bind(move || SharedString::from(props.network.with(|n| n.replace("{name}", name))))).variant(BadgeVariant::Secondary).size(Size::Small))
            })
        })
    };
    // On the web a masked field is wider than half a phone: the clip holds it, clear of the box's ring and shake.
    let half = || view().flex_1().min_w(space::S0).overflow_hidden().m(-space::S2).p(space::S2);
    frame(view(), move || props.variant.get() == PaymentCardFormVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .max_w(space::S16 * 6.0)
        .child(head(props.title, Prop::from(SharedString::default())))
        .child(when(move || named(NUMBER), move || {
            view()
                .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
                .child(masked(NUMBER, number, Prop::bind(bad_number)).mask(Prop::bind(move || SharedString::from(grouping(found.get())))))
                .child(mark())
        }))
        .child(when(move || named(EXPIRY) || named(CVC), move || {
            view()
                .flex_row()
                .gap(space::S4)
                .child(when(move || named(EXPIRY), move || half().child(masked(EXPIRY, expiry, Prop::bind(bad_date)).mask(EXPIRY_MASK))))
                .child(when(move || named(CVC), move || half().child(masked(CVC, cvc, Prop::bind(bad_code)).mask(Prop::bind(move || SharedString::from(code_mask(found.get())))))))
        }))
        .child(when(move || named(HOLDER), move || {
            text_field()
                .label(label(HOLDER))
                .invalid(Prop::bind(bad_holder))
                .hint(Prop::bind(move || error(HOLDER, bad_holder())))
                .on_change(move |t: &String| holder.set(t.clone()))
                .on_submit(move |_: &String| pay())
        }))
        .child(shown_if(move || props.submit.get(), move || button().label(props.submit).on_press(pay)))
}

#[cfg(test)]
mod tests {
    use super::{code_mask, digits, network};

    #[test]
    fn a_number_tells_its_network_and_its_length() {
        let found = ["", "4", "5", "55", "2221", "2721", "37", "6011", "9"].map(network);
        assert_eq!(found, [None, Some("Visa"), None, Some("Mastercard"), Some("Mastercard"), None, Some("Amex"), Some("Discover"), None]);
        assert_eq!((digits(network("37")), digits(network("4")), digits(None)), (15, 16, 16));
        assert_eq!([network("37"), network("4"), None].map(|n| code_mask(n).len()), [4, 3, 4]);
    }
}
