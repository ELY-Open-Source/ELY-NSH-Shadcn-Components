//! 0127 AddressForm: street, city, region, postal code and country; two columns on wide screens, one on narrow ones (reference image 3 form blocks).

use nsh_core::prelude::*;

use crate::{
    SelectItem, SelectVariant, select,
    styled::text::typeset,
    text_field,
    tokens::{color, space, stroke, text},
};

/// The look of an [`AddressForm`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AddressFormVariant {
    /// Paired fields side by side when there is room.
    #[default]
    Grid,
    /// One field per line at any width.
    Column,
}

/// The props of [`AddressForm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AddressFormProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// The field labels: street, city, region, postal code, country.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The countries to choose from.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// Shown under the postal code while it is not valid.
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
    /// A field changed: the address in the order of `labels`.
    Change(Vec<String>),
}

/// Fields of an address.
const PARTS: usize = 5;
const STREET: usize = 0;
const CITY: usize = 1;
const REGION: usize = 2;
const POSTAL: usize = 3;
const COUNTRY: usize = 4;
/// Below this width the paired fields stack.
const FOLD: f32 = space::S9.0 * 6.0;

/// Whether `code` reads as a postal code: at least three letters or digits, spaces and dashes between.
fn postal_ok(code: &str) -> bool {
    code.chars().filter(char::is_ascii_alphanumeric).count() >= 3 && code.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '-')
}

/// An address block; a postal code that cannot be one turns its field vermilion and shakes it.
#[component]
pub fn AddressForm(props: AddressFormProps, cx: Scope<AddressFormEvent>) -> impl IntoElement {
    let filled = |v: &Vec<SharedString>| (0..PARTS).map(|i| v.get(i).map(ToString::to_string).unwrap_or_default()).collect::<Vec<_>>();
    let parts = signal(props.value.with_untracked(filled));
    effect(move || parts.set(props.value.with(filled)));
    let wide = signal(0.0_f32);
    let paired = move || props.variant.get() == AddressFormVariant::Grid && wide.get() >= FOLD;
    let label = move |i: usize| move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let part = move |i: usize| move || SharedString::from(parts.with(|p| p[i].clone()));
    let set = move |i: usize, text: String| {
        parts.update(|p| p[i] = text);
        cx.emit(AddressFormEvent::Change(parts.get_untracked()));
    };
    let bad = move || parts.with(|p| !p[POSTAL].is_empty() && !postal_ok(&p[POSTAL]));
    let field = move |i: usize| text_field().label(Prop::bind(label(i))).value(Prop::bind(part(i))).on_change(move |t: &String| set(i, t.clone()));
    let row = move || view().style_when(paired, |s| s.flex_row()).gap(space::S3);
    let half = |e: View| e.flex_grow(1.0).basis(space::S0);
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .gap(space::S3)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(
            typeset(text(props.title).number_of_lines(1), text::LABEL)
                .pb(space::S2)
                .border_b(stroke::HAIRLINE)
                .border_color(color::foreground),
        )
        .child(field(STREET))
        .child(row().child(half(view()).child(field(CITY))).child(half(view()).child(field(REGION))))
        .child(
            row()
                .child(
                    half(view()).child(
                        text_field()
                            .label(Prop::bind(label(POSTAL)))
                            .value(Prop::bind(part(POSTAL)))
                            .invalid(Prop::bind(bad))
                            .hint(Prop::bind(move || if bad() { props.error.get() } else { SharedString::default() }))
                            .on_change(move |t: &String| set(POSTAL, t.clone())),
                    ),
                )
                .child(
                    half(view()).child(
                        select()
                            .label(Prop::bind(label(COUNTRY)))
                            .items(Prop::bind(move || props.countries.with(|c| c.iter().map(|n| SelectItem::new(n.clone(), n.clone())).collect())))
                            .value(Prop::bind(move || parts.with(|p| (!p[COUNTRY].is_empty()).then(|| SharedString::from(p[COUNTRY].clone())))))
                            .variant(SelectVariant::Outline)
                            .on_change(move |c: &String| set(COUNTRY, c.clone())),
                    ),
                ),
        )
}
