//! 0051 Slider: a value picked along a thin track with a round thumb; stepped, upright and two-thumb looks.

use nsh_base::SliderValue;
use nsh_core::{geometry::Axis, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    styled::{look::{dimmed, says}, number_field::NumberRange, text::typeset, text_field::caption},
    tokens::{color, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`Slider`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SliderVariant {
    /// A track filled up to the thumb.
    #[default]
    Default,
    /// A tick and its value under the track at each step.
    Steps,
    /// Alias 0053 VerticalSlider: the track standing up, its label over it and its value under it.
    Vertical,
    /// Alias 0052 RangeSlider: two thumbs, the track filled between them.
    Range,
}

/// The props of [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// The label over the track; screen readers name the thumb (a range's end thumb) by it.
    pub label: Prop<SharedString>,
    /// The value, or a range's low and high ends; the slider keeps where it was dragged until the app sets another.
    #[prop(default)]
    pub value: Prop<Vec<f64>>,
    /// The bounds and step.
    #[prop(default)]
    pub range: Prop<NumberRange>,
    /// The readout across from the label: `{value}` is a thumb's number; empty shows none.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// What screen readers call a range's low and high thumbs.
    #[prop(default)]
    pub thumbs: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SliderVariant>,
    /// The track and thumb size: 4 and 14, 6 and 16, or 8 and 20 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No dragging or keys.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Slider`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// A drag, press or key moved a thumb: the value, or a range's two ends.
    Change(Vec<f64>),
}

/// The most ticks drawn; finer steps show none.
const TICKS: usize = 24;

/// Makes up for the rounding of `max - min` over a whole number of steps, as NSH's slider does.
const ROUNDING: f64 = 1e-9;

/// The most ticks with their value under them.
const NUMBERED: usize = 12;

/// The track's weight and the thumb's side at `size`.
fn weight(size: Size) -> (Points, Points) {
    match size {
        Size::Small => (space::S1, space::S3 + space::S0_5),
        Size::Default => (space::S1_5, space::S4),
        Size::Large => (space::S2, space::S5),
    }
}

/// The length of an upright slider at `size`: 128, 160 or 224 pt.
fn length(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 2.0,
        Size::Default => space::S16 * 2.0 + space::S8,
        Size::Large => space::S16 * 3.0 + space::S8,
    }
}

/// The soft ring around a thumb under a pointer, dragged or with the keyboard focus.
fn thumb_states() -> String {
    let ring = format!("ring-[{}px]", stroke::RING.0);
    format!("ring-ring/{} hover:{ring} data-dragging:{ring} focus-visible:{ring}", opacity::RING * 100.0)
}

/// A drag on the track or a thumb moves it natively; arrows, Page Up / Down, Home and End step it.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let value = signal(props.value.get_untracked());
    effect(move || value.set(props.value.get()));
    let upright = move || variant.get() == SliderVariant::Vertical;
    let reading = move || {
        let shown = |v: f64| props.format.with(|f| f.replace("{value}", &props.range.with(|r| r.show(v))));
        SharedString::from(value.with(|v| match (variant.get(), v.as_slice()) {
            (SliderVariant::Range, [low, high, ..]) => format!("{} – {}", shown(*low), shown(*high)),
            (_, [one, ..]) => shown(*one),
            _ => shown(props.range.with(|r| r.min)),
        }))
    };
    let control = dynamic(move || {
        let look = variant.get();
        let (rail, thumb) = weight(size.get());
        let (upright, two) = (look == SliderVariant::Vertical, look == SliderVariant::Range);
        // The values run between the thumb's centers at either end, so that a thumb never hangs over the track's ends.
        let end = thumb / 2.0;
        let slider = nsh_base::slider()
            .value(move || {
                Some(value.with(|v| match (two, v.as_slice()) {
                    (true, [low, high, ..]) => SliderValue::Range(*low, *high),
                    (_, [one, ..]) => SliderValue::Single(*one),
                    _ => SliderValue::Single(props.range.with(|r| r.min)),
                }))
            })
            .min(move || props.range.get().min)
            .max(move || props.range.get().max)
            .step(move || props.range.get().step)
            .axis(if upright { Axis::Vertical } else { Axis::Horizontal })
            .disabled(disabled)
            .accessibility_label(move || Some(if two { props.thumbs.with(|t| t.get(1).cloned()).unwrap_or_else(|| props.label.get()) } else { props.label.get() }))
            .start_accessibility_label(move || props.thumbs.with(|t| t.first().cloned()))
            .on_change(move |next: &SliderValue| {
                let picked = match *next {
                    SliderValue::Single(v) => vec![v],
                    SliderValue::Range(low, high) => vec![low, high],
                };
                value.set(picked.clone());
                cx.emit(SliderEvent::Change(picked));
            })
            .when(upright, |s| s.h_full())
            .track_style(move |s| if upright { s.h_full().w(touch_height(space::S5)).items_center().py(end) } else { s.w_full().h(touch_height(space::S5)).justify_center().px(end) })
            .indicator_style(move |s| if upright { s.w(rail).h_full() } else { s.h(rail).w_full() })
            .range_style(move |s| match (two, upright) {
                (true, _) => s,
                (_, true) => s.mb(-end).rounded_b(radius::FULL),
                _ => s.ml(-end).rounded_l(radius::FULL),
            }
            .bg(color::primary))
            .thumb_style(move |s| s.size(thumb).rounded(radius::FULL).border(stroke::BORDER).border_color(color::primary).bg(color::primary_foreground).shadow(shadow::SM))
            .thumb_class(Some(SharedString::from(thumb_states())));
        let ground = view().absolute().rounded(radius::FULL).bg(color::muted);
        let ground = if upright { ground.top(space::S0).bottom(space::S0).w(rail) } else { ground.left(space::S0).right(space::S0).h(rail) };
        view().style_when(upright, |s| s.h(length(size.get())).items_center()).style_when(!upright, |s| s.justify_center()).child(ground).child(slider)
    });
    let ticks = dynamic(move || {
        let count = props.range.with(|r| if r.step > 0.0 { ((r.max - r.min) / r.step + ROUNDING).floor() as usize + 1 } else { 0 });
        (variant.get() == SliderVariant::Steps && (2..=TICKS).contains(&count)).then(|| {
            let marks = (0..count).map(move |i| {
                let at = props.range.with(|r| (r.min + r.step * i as f64).min(r.max));
                let here = move || props.range.with(|r| (value.with(|v| v.first().copied()).unwrap_or(r.min) - at).abs() < r.step / 2.0);
                view()
                    .absolute()
                    .left(relative(props.range.with(|r| (at - r.min) / (r.max - r.min)) as f32))
                    .w(space::S0)
                    .items_center()
                    .gap(space::S1)
                    .child(view().w(stroke::BORDER).h(space::S1).bg(color::input))
                    .child((i % count.div_ceil(NUMBERED) == 0).then(|| {
                        typeset(text(props.range.with(|r| r.show(at))), text::CAPTION).whitespace_nowrap().tabular_nums().text_color(move || if here() { color::foreground() } else { color::muted_foreground() })
                    }))
            });
            view().h(space::S1 * 2.0 + text::CAPTION.line_height).mx(weight(size.get()).1 / 2.0).children(marks.collect::<Vec<_>>())
        })
    });
    let readout = move || props.format.with(|f| says(f)).then(|| typeset(text(reading).number_of_lines(1), text::BODY).tabular_nums().text_color(color::muted_foreground));
    let slider = view().gap(space::S1).style_when(move || disabled.get(), dimmed).child(control).child(ticks);
    view()
        .gap(space::S2)
        .min_w(touch_min())
        .style_when(upright, |s| s.items_center().self_start())
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S4)
                .child(caption(text(props.label).number_of_lines(1)).flex_shrink(1.0))
                .child(dynamic(move || if upright() { None } else { readout() })),
        )
        .child(slider)
        .child(dynamic(move || if upright() { readout() } else { None }))
}
