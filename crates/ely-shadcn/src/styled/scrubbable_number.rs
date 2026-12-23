//! 0058 ScrubbableNumber: a large readout dragged sideways, its ruler sliding under a fixed caret, with step arrows either side (reference image 3 0058 BIDIRECTIONAL SCRUB NUMBERS).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    behavior::dial::Dial,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        number_field::NumberRange,
        radio_group::hint,
        text_field::caption,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The props of [`ScrubbableNumber`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrubbableNumberProps {
    /// The heading above the readout, shown upper case; screen readers name the control by it.
    pub label: Prop<SharedString>,
    /// A line under the ruler; empty shows nothing.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The number; the control keeps where it was dragged until the app sets another.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The bounds and step.
    #[prop(default)]
    pub range: Prop<NumberRange>,
    /// The readout: `{value}` is the number.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// The readout type: 28, 20 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No dragging or stepping; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ScrubbableNumber`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrubbableNumberEvent {
    /// A drag ended, a key or an arrow stepped it: the number.
    Change(f64),
}

/// The drag length of the whole range and the ruler window width, in points.
const SPAN: f32 = space::S2.0 * TICKS as f32;

/// Ruler ticks: one per step of `space::S2` along the span, every fourth long.
const TICKS: usize = 32;

/// A drag on the readout scrubs it on the UI thread, the ruler following the pointer; Left / Right, Page Up / Down, Home and End step it.
#[component]
pub fn ScrubbableNumber(props: ScrubbableNumberProps, cx: Scope<ScrubbableNumberEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let number = signal(props.value.get_untracked());
    effect(move || number.set(props.value.get()));
    let bound = move |pick: fn(&NumberRange) -> f64| Prop::from(computed(move || props.range.with(pick) as f32));
    let dial = Dial::new(Prop::from(computed(move || number.get() as f32)), bound(|r| r.min), bound(|r| r.max), bound(|r| r.step), SPAN, false);
    let slide = dial.travel.interpolate(&[0.0, SPAN], &[0.0, -SPAN]);
    let ink = move || if disabled.get() { color::muted_foreground() } else { color::foreground() };
    let face = move || match size.get() {
        Size::Small => text::H3,
        Size::Default => text::STAT,
        Size::Large => text::STAT_LARGE,
    };
    let decimals = move || props.range.with(|r| if r.step <= 0.0 || r.step.fract() == 0.0 { 0 } else { (-r.step.abs().log10().floor()) as usize });
    let shown = move || {
        let v = dial.value.get() as f64;
        SharedString::from(props.format.with(|f| f.replace("{value}", &format!("{v:.*}", decimals()))))
    };
    let take = move |v: f64| {
        let v = props.range.with(|r| {
            let snapped = if r.step > 0.0 { r.min + ((v - r.min) / r.step).round() * r.step } else { v };
            snapped.clamp(r.min, r.max)
        });
        number.set(v);
        cx.emit(ScrubbableNumberEvent::Change(v));
    };
    let arrow = move |up: bool| {
        state_transition(view())
            .accessibility_elements_hidden(true)
            .focusable(false)
            .disabled(disabled)
            .on_press(move || take(dial.value.get_untracked() as f64 + props.range.with(|r| if up { r.step } else { -r.step })))
            .hit_slop(touch_slop(nsh_core::Size::new(space::S8, space::S8)))
            .size(space::S8)
            .items_center()
            .justify_center()
            .rounded(radius::SM)
            .text_color(ink)
            .hover(|s| s.bg(color::muted))
            .active(|s| s.bg(color::primary).text_color(color::primary_foreground))
            .child(icon().glyph(IconGlyph::Play).size(Size::Small).rotate(Radians(if up { 0.0 } else { std::f32::consts::PI })))
    };
    let ticks = (0..=TICKS).map(move |i| {
        let long = i % 4 == 0;
        view().w(stroke::BORDER).h(if long { space::S3 } else { space::S2 }).bg(move || if long { ink() } else { color::muted_foreground() })
    });
    let scrub = view()
        .w(px(SPAN))
        .items_center()
        .gap(space::S1)
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(AdaptiveColor::TRANSPARENT)
        .focus(|s| s.border_color(color::ring))
        .hit_slop(touch_slop(nsh_core::Size::new(px(SPAN), space::S16)))
        .child(
            text(shown)
                .number_of_lines(1)
                .font_family(move || face().font)
                .font_weight(FontWeight(text::STAT.weight))
                .text_size(move || face().size)
                .line_height(move || face().line_height)
                .text_color(ink),
        )
        .child(
            view()
                .w_full()
                .h(space::S4)
                .overflow_hidden()
                .child(view().absolute().left(px(SPAN / 2.0)).bottom(space::S0).w(px(SPAN)).flex_row().justify_between().items_end().bind_translate_x(&slide).children(ticks.collect::<Vec<_>>()))
                .child(view().absolute().left(px(SPAN / 2.0) - stroke::BORDER).top(space::S0).bottom(space::S0).w(stroke::BORDER).bg(move || if disabled.get() { color::muted_foreground() } else { color::primary() })),
        );
    view()
        .gap(space::S2)
        .items_start()
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(arrow(false))
                .child(dial.control(scrub, props.label, disabled, move |v| format!("{v:.*}", decimals()), move |v| take(v as f64)))
                .child(arrow(true)),
        )
        .child(dynamic(move || (!props.hint.with(|h| h.is_empty())).then(|| hint(text(props.hint)))))
}
