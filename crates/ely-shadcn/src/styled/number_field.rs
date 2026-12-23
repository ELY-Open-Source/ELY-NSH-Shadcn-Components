//! 0049 NumberField: a typed number in a field box, stepped by a chevron column or − / + keys, with a currency mark, a percent sign or a unit key in a hairline cell (reference image 3 0057 TECHNICAL UNIT INPUTS, 0050 STEPPER).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text_field::{caption, entry_type, field_box, field_height, hint_line},
    },
    tokens::{color, motion, radius, space, stroke},
};

/// The bounds and step of a number: typed and stepped values are held to `min..=max` and snap to `step` (0: any).
#[derive(Debug, Clone, PartialEq, JsObject)]
#[non_exhaustive]
pub struct NumberRange {
    /// The smallest value.
    pub min: f64,
    /// The largest value.
    pub max: f64,
    /// The step the keys move by and values snap to.
    pub step: f64,
}

impl NumberRange {
    /// `min` to `max` in steps of `step`.
    pub fn new(min: f64, max: f64, step: f64) -> Self {
        Self { min, max, step }
    }
}

impl Default for NumberRange {
    /// 0 to 100 in steps of 1.
    fn default() -> Self {
        Self { min: 0.0, max: 100.0, step: 1.0 }
    }
}

/// The look of a [`NumberField`]; `spin` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NumberFieldVariant {
    /// A chevron column at the right.
    #[default]
    Spin,
    /// Alias 0050 Stepper: − and + keys either side of a centered number (image 3 0050 STEPPER).
    Stepper,
    /// Alias 0055 CurrencyInput: the first unit is a currency mark in a cell before the number.
    Currency,
    /// Alias 0056 PercentInput: the first unit is a sign in a cell after the number.
    Percent,
    /// Alias 0057 UnitInput: a key after the number cycles through the units (image 3 FREQUENCY BAND Hz).
    Unit,
}

/// The props of [`NumberField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberFieldProps {
    /// The heading above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// A line under the box; empty shows nothing.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The number; the field keeps what was typed or stepped until the app sets another.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The bounds and step.
    #[prop(default)]
    pub range: Prop<NumberRange>,
    /// The currency mark or sign (first entry), or the units a unit key cycles through.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NumberFieldVariant>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No typing or stepping; drawn gray with a dashed box.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`NumberField`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberFieldEvent {
    /// A typed or stepped number was taken.
    Change(f64),
    /// The unit key moved to another unit: its index.
    #[args(index)]
    Unit(u32),
}

/// A step key's colors: ink while held (R6), gray at a bound.
const KEY: &str = "group h-full text-muted-foreground hover:bg-muted active:bg-primary active:text-primary-foreground disabled:text-muted-foreground";

/// The minus bar of a step key, following the key's text color.
const BAR: &str = "bg-foreground group-active:bg-primary-foreground group-disabled:bg-muted-foreground";

/// Up, Down, Page Up and Page Down step while the field edits; the focus mark lights beside the label; the unit key's word drops in.
#[component]
pub fn NumberField(props: NumberFieldProps, cx: Scope<NumberFieldEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let number = signal(props.value.get_untracked());
    effect(move || number.set(props.value.get()));
    let (focused, unit) = (signal(false), signal(0_usize));
    let (mark, drop) = (animated_value(0.0), animated_value(0.0));
    effect(move || animate(&mark, if focused.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let word = move || props.units.with(|u| u.get(unit.get()).cloned().unwrap_or_default());
    let pad = move || if size.get() == Size::Small { space::S2 } else { space::S3 };
    let rule = move || if focused.get() { color::ring() } else { color::input() };
    let glyph = move || if size.get() == Size::Large { Size::Default } else { Size::Small };
    let field = dynamic(move || {
        let look = variant.get();
        let stepper = look == NumberFieldVariant::Stepper;
        let key = move |up: bool| {
            if stepper {
                view()
                    .h_full()
                    .w(move || touch_height(field_height(size.get())))
                    .items_center()
                    .justify_center()
                    .border_l(if up { stroke::BORDER } else { space::S0 })
                    .border_r(if up { space::S0 } else { stroke::BORDER })
                    .border_color(rule)
                    .child(if up {
                        icon().glyph(IconGlyph::Plus).size(glyph).into_element()
                    } else {
                        view().w(space::S3).h(stroke::LINE).app_class(Some(SharedString::from(BAR))).into_element()
                    })
            } else {
                view()
                    .w(space::S8)
                    .h_full()
                    .items_center()
                    .justify_center()
                    .border_t(if up { space::S0 } else { stroke::BORDER })
                    .border_color(rule)
                    .child(icon().glyph(if up { IconGlyph::ChevronUp } else { IconGlyph::ChevronDown }).size(Size::Small))
            }
        };
        let cell = move || {
            view()
                .h_full()
                .justify_center()
                .px(pad)
                .bg(color::muted)
                .border_color(rule)
                .child(text(word).font_family(move || entry_type(size.get()).font).text_size(move || entry_type(size.get()).size).text_color(color::foreground))
        };
        let input = nsh_base::number_input()
            .value(move || Some(number.get()))
            .min(move || Some(props.range.get().min))
            .max(move || Some(props.range.get().max))
            .step(move || props.range.get().step)
            .disabled(disabled)
            .accessibility_label(move || Some(props.label.get()))
            .controls_right(!stepper)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_change(move |next: &Option<f64>| {
                if let Some(v) = *next {
                    number.set(v);
                    cx.emit(NumberFieldEvent::Change(v));
                }
            })
            .flex_row()
            .flex_grow(1.0)
            .h_full()
            .items_center()
            .input_style(move |s| {
                let s = if stepper { s.text_center() } else { s.text_left() };
                s.flex_grow(1.0)
                    .min_w(space::S0)
                    .h_full()
                    .px(pad)
                    .font_family(move || entry_type(size.get()).font)
                    .text_size(move || entry_type(size.get()).size)
                    .text_color(color::card_foreground)
            })
            .increment_button_class(Some(SharedString::from(KEY)))
            .decrement_button_class(Some(SharedString::from(KEY)))
            .increment_button_style(move |s| if stepper { state_transition(s) } else { state_transition(s).flex_grow(1.0) })
            .decrement_button_style(move |s| if stepper { state_transition(s) } else { state_transition(s).flex_grow(1.0) })
            .controls_style(move |s| s.h_full().w(move || if look == NumberFieldVariant::Spin { space::S8 } else { space::S0 }).overflow_hidden().border_l(stroke::BORDER).border_color(rule))
            .increment_button(key(true))
            .decrement_button(key(false));
        match look {
            NumberFieldVariant::Currency => input.prefix(cell().border_r(stroke::BORDER)).into_element(),
            NumberFieldVariant::Percent => input.suffix(cell().border_l(stroke::BORDER)).into_element(),
            NumberFieldVariant::Unit => input
                .suffix(
                    state_transition(nsh_base::button())
                        .accessibility_label(move || Some(SharedString::from(format!("{} {}", props.label.get(), word()))))
                        .disabled(disabled)
                        .on_press(move || {
                            let count = props.units.with_untracked(Vec::len).max(1);
                            let next = (unit.get_untracked() + 1) % count;
                            unit.set(next);
                            drop.set(-1.0);
                            animate(&drop, 0.0, motion::BASE, motion::OUT);
                            cx.emit(NumberFieldEvent::Unit(next as u32));
                        })
                        .h_full()
                        .flex_row()
                        .items_center()
                        .gap(space::S1)
                        .px(pad)
                        .bg(color::muted)
                        .border_l(stroke::BORDER)
                        .border_color(rule)
                        .hover(|s| s.bg(color::secondary))
                        .focus(|s| s.text_color(color::ring))
                        .overflow_hidden()
                        .child(
                            text(word)
                                .font_family(move || entry_type(size.get()).font)
                                .text_size(move || entry_type(size.get()).size)
                                .bind_transform(TransformKind::TranslateY, &drop.interpolate(&[-1.0, 0.0], &[-space::S4.0, 0.0]))
                                .bind_opacity(&drop.interpolate(&[-1.0, 0.0], &[0.0, 1.0])),
                        )
                        .child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(Size::Small)),
                )
                .into_element(),
            NumberFieldVariant::Spin | NumberFieldVariant::Stepper => input.into_element(),
        }
    });
    view()
        .gap(space::S1)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(caption(text(props.label).number_of_lines(1)))
                .child(view().size(space::S2).rounded(radius::FULL).bg(color::primary).bind_transform(TransformKind::Scale, &mark)),
        )
        .child(
            field_box(view(), size, Prop::from(false), disabled)
                .h(move || touch_height(field_height(size.get())))
                .px(space::S0)
                .gap(space::S0)
                .overflow_hidden()
                .child(field),
        )
        .child(dynamic(move || (!props.hint.with(|h| h.is_empty())).then(|| hint_line(text(props.hint), Prop::from(false)))))
}
