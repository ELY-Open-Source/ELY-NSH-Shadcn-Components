//! 0051 Slider: a ruled rail with a vermilion fill, an ink thumb and a value tag riding it; stepped, vertical and two-thumb looks (reference image 3 0051 PRECISION LINEAR SLIDERS, 0052 DUAL-THUMB RANGE SLIDER).

use nsh_base::{SliderThumbContext, SliderValue};
use nsh_core::{geometry::Axis, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        number_field::NumberRange,
        text_field::caption,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`Slider`]; `bar` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SliderVariant {
    /// A thick fill under a ruler, a tall ink thumb with its value tag (image 3 72%).
    #[default]
    Bar,
    /// A hairline with a node per step, numbered under it (image 3 LEVEL: 04 / 07).
    Steps,
    /// Alias 0053 VerticalSlider: the bar standing up, the ruler at its left.
    Vertical,
    /// Alias 0052 RangeSlider: two square thumbs pointing at the band between them (image 3 20 Hz – 350 Hz).
    Range,
}

/// The props of [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// The heading above the slider, shown upper case; screen readers name the thumb (a range's end thumb) by it.
    pub label: Prop<SharedString>,
    /// The value, or a range's low and high ends; the slider keeps where it was dragged until the app sets another.
    #[prop(default)]
    pub value: Prop<Vec<f64>>,
    /// The bounds and step.
    #[prop(default)]
    pub range: Prop<NumberRange>,
    /// The thumb tag: `{value}` is the thumb's number.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// What screen readers call a range's low and high thumbs.
    #[prop(default)]
    pub thumbs: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SliderVariant>,
    /// The rail weight and thumb size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No dragging or keys; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Slider`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// A drag, press or key moved a thumb: the value, or a range's two ends.
    Change(Vec<f64>),
}

/// Ruler ticks: one per twentieth, every fifth long and numbered.
const TICKS: usize = 20;

/// A thumb's colors: ink, the ring with the keyboard focus, vermilion while dragged, gray while disabled.
fn thumb_states() -> String {
    format!("bg-foreground focus-visible:border-[{}px] focus-visible:border-ring data-dragging:bg-primary disabled:bg-muted-foreground", stroke::BORDER.0)
}

/// The most step nodes drawn; finer steps show the ruler instead.
const NODES: usize = 24;

/// The rail weight and the thumb's long side at `size`.
fn weight(size: Size) -> (Points, Points) {
    match size {
        Size::Small => (space::S1, space::S4),
        Size::Default => (space::S2, space::S6),
        Size::Large => (space::S3, space::S8),
    }
}

/// The track length of a vertical slider at `size`: 128, 160 or 224 pt.
fn length(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 2.0,
        Size::Default => space::S16 * 2.0 + space::S8,
        Size::Large => space::S16 * 3.0 + space::S8,
    }
}

/// `value` as text with as many decimals as `step` has.
fn number(value: f64, step: f64) -> String {
    let decimals = if step <= 0.0 || step.fract() == 0.0 { 0 } else { (-step.abs().log10().floor()) as usize };
    format!("{value:.decimals$}")
}

/// A drag on the rail or a thumb moves it natively; arrows, Page Up / Down, Home and End step it; the tag follows its thumb.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let value = signal(props.value.get_untracked());
    effect(move || value.set(props.value.get()));
    let ink = move || if disabled.get() { color::muted_foreground() } else { color::foreground() };
    let fill = move || if disabled.get() { color::muted_foreground() } else { color::primary() };
    let micro = text::CAPTION;
    let tag = move |start: bool| {
        SharedString::from(value.with(|v| {
            let at = if start { v.first() } else { v.last() }.copied().unwrap_or_default();
            props.format.with(|f| f.replace("{value}", &number(at, props.range.with(|r| r.step))))
        }))
    };
    let body = dynamic(move || {
        let look = variant.get();
        let at = size.get();
        let (rail, thumb) = weight(at);
        let upright = look == SliderVariant::Vertical;
        let two = look == SliderVariant::Range;
        let nodes = props.range.with(|r| if r.step > 0.0 { ((r.max - r.min) / r.step).round() as usize + 1 } else { 0 });
        let stepped = look == SliderVariant::Steps && (2..=NODES).contains(&nodes);
        let scale = move |numbered: bool| {
            let marks = (0..=TICKS).map(move |i| {
                let long = i % 5 == 0;
                let tick = view().bg(move || if long { ink() } else { color::muted_foreground() });
                if upright { tick.h(stroke::BORDER).w(if long { space::S2 } else { space::S1 }) } else { tick.w(stroke::BORDER).h(if long { space::S2 } else { space::S1 }) }
            });
            let labels = (0..=4).rev().map(move |q| {
                let q = if upright { q } else { 4 - q };
                text(move || props.range.with(|r| number(r.min + (r.max - r.min) * q as f64 / 4.0, r.step)))
                    .font_family(micro.font)
                    .font_weight(FontWeight(micro.weight))
                    .text_size(micro.size)
                    .line_height(micro.line_height)
                    .text_color(color::muted_foreground)
            });
            let row = |v: View| if upright { v.h_full().justify_between().items_end() } else { v.w_full().flex_row().justify_between().items_end() };
            let ruler = row(view()).children(marks.collect::<Vec<_>>());
            if upright { view().flex_row().gap(space::S1).h_full().child(row(view()).children(labels.collect::<Vec<_>>())).child(ruler) } else { view().gap(space::S0).child(numbered.then(|| row(view()).children(labels.collect::<Vec<_>>()))).child(ruler) }
        };
        let dots = move || {
            view().w_full().flex_row().justify_between().children((0..nodes).map(move |i| {
                let past = move || value.with(|v| v.last().copied().unwrap_or_default()) >= props.range.with(|r| r.min + r.step * i as f64);
                state_transition(view()).size(space::S2).rounded(radius::FULL).bg(move || if past() { fill() } else { color::card() }).border(stroke::BORDER).border_color(ink)
            }).collect::<Vec<_>>())
        };
        let steps = move || {
            view().w_full().flex_row().justify_between().children((0..nodes).map(move |i| {
                let here = move || props.range.with(|r| ((value.with(|v| v.last().copied().unwrap_or_default()) - r.min) / r.step).round() as usize) == i;
                text(format!("{:02}", i + 1))
                    .font_family(micro.font)
                    .font_weight(FontWeight(micro.weight))
                    .text_size(micro.size)
                    .line_height(micro.line_height)
                    .text_color(move || if here() { ink() } else { color::muted_foreground() })
            }).collect::<Vec<_>>())
        };
        let control = nsh_base::slider()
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
            .when(upright, |s| s.h(length(at)))
            .track_style(move |s| if upright { s.h_full().w(touch_height(space::S10)).items_center() } else { s.w_full().h(touch_height(space::S10)).justify_center() })
            .indicator_style(move |s| {
                let s = if upright { s.w(rail).h_full() } else { s.h(if stepped { stroke::BORDER } else { rail }).w_full() };
                s.bg(color::muted).border(stroke::BORDER).border_color(color::border)
            })
            .range_style(move |s| s.bg(move || if stepped { ink() } else { fill() }))
            .thumb_style(move |s| {
                let s = if two {
                    s.size(thumb).rounded(radius::SM).border(stroke::BORDER).border_color(ink).bg(color::card).items_center().justify_center()
                } else if stepped {
                    s.size(space::S4).rounded(radius::FULL)
                } else if upright {
                    s.w(thumb).h(space::S2).rounded(radius::SM)
                } else {
                    s.w(space::S2).h(thumb).rounded(radius::SM)
                };
                state_transition(s)
            })
            .thumb_class(Some(SharedString::from(thumb_states())))
            .render_thumb(move |thumb_at: &SliderThumbContext| {
                let start = thumb_at.start;
                let label = text(move || tag(start))
                    .absolute()
                    .whitespace_nowrap()
                    .px(space::S1)
                    .bg(ink)
                    .rounded(radius::SM)
                    .font_family(micro.font)
                    .font_weight(FontWeight(micro.weight))
                    .text_size(micro.size)
                    .line_height(micro.line_height)
                    .text_color(color::background);
                let placed = if upright { label.left(space::S8).top(space::S0) } else { label.top(thumb + space::S1).left(-space::S2) };
                view()
                    .size_full()
                    .items_center()
                    .justify_center()
                    .child(two.then(|| icon().glyph(IconGlyph::Play).size(Size::Small).rotate(Radians(if start { std::f32::consts::PI } else { 0.0 }))))
                    .child(props.format.with(|f| !f.is_empty()).then_some(placed))
            });
        if upright {
            view().flex_row().gap(space::S2).h(length(at)).child(scale(true)).child(control).into_element()
        } else if stepped {
            view().gap(space::S1).child(view().relative().child(view().absolute().left(space::S0).right(space::S0).top(touch_height(space::S10) / 2.0 - space::S1).child(dots())).child(control)).child(steps()).into_element()
        } else {
            view().gap(space::S0).child(scale(true)).child(control).child(view().h(if two { space::S0 } else { space::S4 })).into_element()
        }
    });
    view().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(body)
}
