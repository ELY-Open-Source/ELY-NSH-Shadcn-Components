//! 0049 NumberField: a number to type or step, with chevrons, minus and plus buttons, a sign or a unit in its box.

use nsh_core::{TransformKind, element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min, live_slop},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{faded, ringed, says},
        text::typeset,
        text_field::{caption, entry_type, field_box, field_height, hint_line},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The bounds and step of a number: typed and stepped values are held to `min..=max` and snap to `step` (0: any).
#[derive(Debug, Clone, PartialEq, JsObject)]
#[non_exhaustive]
pub struct NumberRange {
    /// The smallest value.
    pub min: f64,
    /// The largest value.
    pub max: f64,
    /// The step the buttons and the arrow keys move by, and values snap to.
    pub step: f64,
}

impl NumberRange {
    /// `min` to `max` in steps of `step`.
    pub fn new(min: f64, max: f64, step: f64) -> Self {
        Self { min, max, step }
    }

    /// `value` as text with the decimals the step and the value itself need.
    pub(crate) fn show(&self, value: f64) -> String {
        let places = decimals(self.step).max(decimals(value));
        format!("{value:.places$}")
    }
}

/// The most decimals a number is written with.
const DECIMALS: usize = 6;

/// The decimals it takes to write `number`.
fn decimals(number: f64) -> usize {
    format!("{number:.DECIMALS$}").trim_end_matches('0').split_once('.').map_or(0, |(_, places)| places.len())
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
    /// Two chevrons at the right, one over the other, or side by side on touch screens.
    #[default]
    Spin,
    /// Alias 0050 Stepper: minus and plus buttons on either side of a centered number.
    Stepper,
    /// Alias 0055 CurrencyInput: the first unit is a currency sign before the number.
    Currency,
    /// Alias 0056 PercentInput: the first unit is a sign after the number.
    Percent,
    /// Alias 0057 UnitInput: a button after the number goes through the units.
    Unit,
}

/// The props of [`NumberField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberFieldProps {
    /// The label above the box; screen readers name the field by it.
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
    /// The currency or percent sign (first entry), or the units the unit button goes through.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NumberFieldVariant>,
    /// The box height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No typing or stepping.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`NumberField`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberFieldEvent {
    /// A typed or stepped number was taken.
    Change(f64),
    /// The unit button moved to another unit: its index.
    #[args(index)]
    Unit(u32),
}

/// A step button's colors by state: quiet, shaded under a pointer, faded where the range ends.
fn step_states() -> SharedString {
    format!("text-muted-foreground hover:bg-accent hover:text-accent-foreground active:bg-accent {}", faded()).into()
}

/// Up, Down, Page Up and Page Down step while the field edits; the unit button's word drops in as it changes.
#[component]
pub fn NumberField(props: NumberFieldProps, cx: Scope<NumberFieldEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let number = signal(props.value.get_untracked());
    effect(move || number.set(props.value.get()));
    let unit = signal(0_usize);
    let drop = animated_value(0.0);
    let word = move || props.units.with(|u| u.get(unit.get()).cloned().unwrap_or_default());
    let sign = move || typeset(text(word), text::INPUT).text_color(color::muted_foreground);
    let units = move || {
        let next = move || {
            let next = (unit.get_untracked() + 1) % props.units.with_untracked(Vec::len).max(1);
            unit.set(next);
            drop.set(-1.0);
            animate(&drop, 0.0, motion::BASE, motion::OUT);
            cx.emit(NumberFieldEvent::Unit(next as u32));
        };
        let inner = move || touch_height(field_height(size.get())) - (space::S1 + stroke::BORDER) * 2.0;
        let button = nsh_base::button()
            .accessibility_label(move || Some(SharedString::from(format!("{} {}", props.label.get(), word()))))
            .disabled(disabled)
            .on_press(next)
            .hit_slop(move || live_slop(disabled.get(), nsh_core::Size::new(size::TOUCH_MIN, inner())))
            .min_w(touch_min())
            .h(inner)
            .mr(space::S1)
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S1)
            .px(space::S2)
            .rounded(radius::SM)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .text_color(color::muted_foreground)
            .overflow_hidden()
            .hover(|s| s.bg(color::accent).text_color(color::accent_foreground))
            .focus_visible(ringed)
            .child(
                typeset(text(word), text::LABEL)
                    .bind_transform(TransformKind::TranslateY, &drop.interpolate(&[-1.0, 0.0], &[-space::S2.0, 0.0]))
                    .bind_opacity(&drop.interpolate(&[-1.0, 0.0], &[0.0, 1.0])),
            )
            .child(icon().glyph(IconGlyph::ChevronsUpDown).variant(IconVariant::Muted).size(Size::Small));
        state_transition(button)
    };
    let touch = !is_desktop();
    let field = dynamic(move || {
        let look = variant.get();
        let (spin, stepper) = (look == NumberFieldVariant::Spin, look == NumberFieldVariant::Stepper);
        let pad = move || if size.get() == Size::Small { space::S2_5 } else { space::S3 };
        let glyph = |glyph: IconGlyph| icon().glyph(glyph).size(Size::Small);
        let step = move |s: StyleRefinement, up: bool| {
            let s = s.items_center().justify_center().border_color(color::input);
            state_transition(match (stepper, touch, up) {
                (true, _, true) => s.h_full().w(move || touch_height(field_height(size.get()))).border_l(stroke::BORDER),
                (true, _, false) => s.h_full().w(move || touch_height(field_height(size.get()))).border_r(stroke::BORDER),
                (false, true, true) => s.h_full().flex_1().border_l(stroke::BORDER),
                (false, true, false) => s.h_full().flex_1(),
                (false, false, true) => s.flex_1(),
                (false, false, false) => s.flex_1().border_t(stroke::BORDER),
            })
        };
        let input = nsh_base::number_input()
            .value(move || Some(number.get()))
            .min(move || Some(props.range.get().min))
            .max(move || Some(props.range.get().max))
            .step(move || props.range.get().step)
            .disabled(disabled)
            .accessibility_label(move || Some(props.label.get()))
            .controls_right(!stepper)
            .on_change(move |next: &Option<f64>| {
                if let Some(v) = *next {
                    number.set(v);
                    cx.emit(NumberFieldEvent::Change(v));
                }
            })
            .flex_row()
            .flex_1()
            .min_w(space::S0)
            .h_full()
            .items_center()
            .input_style(move |s| {
                let s = if stepper { s.text_center() } else { s.text_left() };
                s.flex_1()
                    .min_w(space::S0)
                    .h_full()
                    .pl(move || if look == NumberFieldVariant::Currency { space::S1_5 } else { pad() })
                    .pr(pad)
                    .font_family(move || entry_type(size.get()).font)
                    .text_size(move || entry_type(size.get()).size)
                    .tabular_nums()
                    .text_color(color::foreground)
            })
            .increment_button_class(Some(step_states()))
            .decrement_button_class(Some(step_states()))
            .increment_button_style(move |s| step(s, true))
            .decrement_button_style(move |s| step(s, false))
            .controls_style(move |s| match (spin, touch) {
                (true, true) => s.h_full().flex_row_reverse().w(size::TOUCH_MIN * 2.0 + stroke::BORDER).border_l(stroke::BORDER).border_color(color::input),
                (true, false) => s.h_full().w(space::S6).border_l(stroke::BORDER).border_color(color::input),
                _ => s.hidden(),
            })
            .increment_button(glyph(if stepper { IconGlyph::Plus } else { IconGlyph::ChevronUp }))
            .decrement_button(glyph(if stepper { IconGlyph::Minus } else { IconGlyph::ChevronDown }));
        match look {
            NumberFieldVariant::Currency => input.prefix(sign().pl(pad)).into_element(),
            NumberFieldVariant::Percent => input.suffix(sign().pr(pad)).into_element(),
            NumberFieldVariant::Unit => input.suffix(units()).into_element(),
            NumberFieldVariant::Spin | NumberFieldVariant::Stepper => input.into_element(),
        }
    });
    // The step buttons stand inside the border, so on touch screens the box is taller by it.
    let rim = move || if touch && matches!(variant.get(), NumberFieldVariant::Spin | NumberFieldVariant::Stepper) { stroke::BORDER * 2.0 } else { space::S0 };
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(field_box(view(), size, Prop::from(false), disabled).h(move || touch_height(field_height(size.get())) + rim()).px(|| space::S0).overflow_hidden().child(field))
        .child(dynamic(move || props.hint.with(|h| says(h)).then(|| hint_line(text(props.hint), Prop::from(false)))))
}
