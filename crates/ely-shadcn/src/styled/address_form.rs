//! 0127 AddressForm: street, city, region, postal code and country, in pairs where there is room.

use nsh_core::prelude::*;

use crate::{
    SelectItem, select,
    styled::form::head,
    text_field,
    tokens::space,
};

/// The look of an [`AddressForm`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AddressFormVariant {
    /// City beside region and postal code beside country, one column where there is under 448 pt.
    #[default]
    Grid,
    /// One field to a line at any width.
    Column,
}

/// The props of [`AddressForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AddressFormProps {
    /// The title over the fields.
    pub title: Prop<SharedString>,
    /// The fields' labels: street, city, region, postal code, country; a field without one is left out.
    pub labels: Prop<Vec<SharedString>>,
    /// The countries to choose from.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// Shown under the postal code while what is typed there cannot be one.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// The address in the order of `labels`; the form keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AddressFormVariant>,
}

/// What an [`AddressForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AddressFormEvent {
    /// A field changed: the whole address, in the order of `labels`.
    Change(Vec<String>),
}

/// Fields of an address.
const PARTS: usize = 5;
const STREET: usize = 0;
const CITY: usize = 1;
const REGION: usize = 2;
const POSTAL: usize = 3;
const COUNTRY: usize = 4;
/// Below this width the pairs stack.
const FOLD: f32 = space::S16.0 * 7.0;

/// Whether `code` reads as a postal code: at least three letters or digits, spaces and dashes between.
fn postal_ok(code: &str) -> bool {
    code.chars().filter(char::is_ascii_alphanumeric).count() >= 3 && code.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-')
}

/// Five fields under one title; a postal code that cannot be one is marked as it is typed.
#[component]
pub fn AddressForm(props: AddressFormProps, cx: Scope<AddressFormEvent>) -> impl IntoElement {
    let filled = |v: &Vec<SharedString>| (0..PARTS).map(|i| v.get(i).map(ToString::to_string).unwrap_or_default()).collect::<Vec<_>>();
    let parts = signal(props.value.with_untracked(filled));
    effect(move || parts.set(props.value.with(filled)));
    let wide = signal(0.0_f32);
    let paired = move || props.variant.get() == AddressFormVariant::Grid && wide.get() >= FOLD;
    let named = move |i: usize| props.labels.with(|l| l.get(i).is_some_and(|l| !l.is_empty()));
    let label = move |i: usize| Prop::bind(move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default()));
    let part = move |i: usize| move || SharedString::from(parts.with(|p| p[i].clone()));
    let set = move |i: usize, text: &String| {
        parts.update(|p| p[i] = text.clone());
        cx.emit(AddressFormEvent::Change(parts.get_untracked()));
    };
    let bad = move || parts.with(|p| !p[POSTAL].is_empty() && !postal_ok(&p[POSTAL]));
    let field = move |i: usize| text_field().label(label(i)).value(Prop::bind(part(i))).on_change(move |t: &String| set(i, t));
    let pair = move || view().gap(space::S6).style_when(paired, |s| s.flex_row().gap(space::S4));
    let half = move || view().style_when(paired, |s| s.flex_1().min_w(space::S0));
    let postal = move || field(POSTAL).invalid(Prop::bind(bad)).hint(Prop::bind(move || if bad() { props.error.get() } else { SharedString::default() }));
    let country = move || {
        select()
            .label(label(COUNTRY))
            .items(Prop::bind(move || props.countries.with(|c| c.iter().filter(|n| !n.is_empty()).map(|n| SelectItem::new(n.clone(), n.clone())).collect())))
            .value(Prop::bind(move || Some(part(COUNTRY)()).filter(|c| !c.is_empty())))
            .on_change(move |c: &String| set(COUNTRY, c))
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .gap(space::S6)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(head(props.title, Prop::from(SharedString::default())))
        .child(when(move || named(STREET), move || field(STREET)))
        .child(when(move || named(CITY) || named(REGION), move || {
            pair().child(when(move || named(CITY), move || half().child(field(CITY)))).child(when(move || named(REGION), move || half().child(field(REGION))))
        }))
        .child(when(move || named(POSTAL) || named(COUNTRY), move || {
            pair().child(when(move || named(POSTAL), move || half().child(postal()))).child(when(move || named(COUNTRY), move || half().child(country())))
        }))
}
