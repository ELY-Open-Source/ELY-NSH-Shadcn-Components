//! 0240 PlaybackSpeed: playback rates from 0.5× to 2× in quarter steps, as segments or a ruler a reticle slides along; the readout tags 1× with the normal word (reference image 2 segment rows, image 4 tape counters).

use nsh_base::{SliderThumbContext, SliderValue};
use nsh_core::{PointerEvents, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        badge::{BadgeVariant, badge},
        segmented_control::segmented_control,
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`PlaybackSpeed`]; `segments` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PlaybackSpeedVariant {
    /// One segment per rate.
    #[default]
    Segments,
    /// The rates printed along a ruler, a reticle on the chosen one.
    Ruler,
}

/// The props of [`PlaybackSpeed`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PlaybackSpeedProps {
    /// The caption; screen readers name the control by it.
    pub label: Prop<SharedString>,
    /// The rate.
    #[prop(default = 1.0)]
    pub value: Prop<f64>,
    /// The word the readout shows at 1×.
    #[prop(default)]
    pub normal: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PlaybackSpeedVariant>,
    /// The segment height or ruler length.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PlaybackSpeed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaybackSpeedEvent {
    /// Another rate was chosen.
    #[args(value)]
    Change(f64),
}

/// The slowest rate, the fastest and the step between rates.
const RATES: (f64, f64, f64) = (0.5, 2.0, 0.25);

/// The rates offered, slowest first.
fn rates() -> Vec<f64> {
    let (low, high, step) = RATES;
    (0..=((high - low) / step).round() as usize).map(|i| low + step * i as f64).collect()
}

/// `rate` with the multiplication sign, trailing zeros dropped.
fn times(rate: f64) -> SharedString {
    let digits = format!("{rate:.2}");
    SharedString::from(format!("{}×", digits.trim_end_matches('0').trim_end_matches('.')))
}

/// The ruler length at `size`.
fn length(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 3.0,
        Size::Default => space::S16 * 4.0,
        Size::Large => space::S16 * 5.0,
    }
}

/// Segments the arrow keys walk, or a ruler a drag and the arrow keys step a quarter at a time.
#[component]
pub fn PlaybackSpeed(props: PlaybackSpeedProps, cx: Scope<PlaybackSpeedEvent>) -> impl IntoElement {
    let rate = signal(props.value.get_untracked());
    effect(move || rate.set(props.value.get()));
    let pick = move |next: f64| {
        rate.set(next);
        cx.emit(PlaybackSpeedEvent::Change(next));
    };
    let head = view()
        .flex_row()
        .items_end()
        .justify_between()
        .gap(space::S2)
        .child(typeset(text(props.label), text::LABEL).text_color(color::muted_foreground))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .child(view().style_when(move || (rate.get() - 1.0).abs() > f64::EPSILON, |s| s.hidden()).child(badge().label(props.normal).variant(BadgeVariant::Secondary).size(Size::Small)))
                .child(typeset(text(move || times(rate.get())), text::LABEL).text_color(color::primary)),
        );
    let body = dynamic(move || {
        let ruled = props.variant.get() == PlaybackSpeedVariant::Ruler;
        let segments = segmented_control()
                .label(props.label)
                .items(rates().into_iter().map(times).collect::<Vec<_>>())
                .value(move || rates().iter().position(|r| (r - rate.get()).abs() < RATES.2 / 2.0).unwrap_or(2) as u32)
                .size(props.size)
                .on_change(move |i: &u32| pick(rates()[*i as usize]));
        let marks = view()
            .absolute()
            .left(space::S0)
            .right(space::S0)
            .top(touch_height(space::S10) / 2.0)
            .flex_row()
            .justify_between()
            .pointer_events(PointerEvents::None)
            .children(rates().into_iter().map(|r| {
                let whole = r.fract() == 0.0;
                view()
                    .w(space::S0)
                    .items_center()
                    .gap(space::S1)
                    .child(view().w(stroke::BORDER).h(if whole { space::S3 } else { space::S2 }).bg(move || if whole { color::foreground() } else { color::muted_foreground() }))
                    .child(typeset(text(times(r)), text::CAPTION).whitespace_nowrap().text_color(move || if (rate.get() - r).abs() < f64::EPSILON { color::primary() } else { color::muted_foreground() }))
            }).collect::<Vec<_>>());
        let ruler = view()
            .relative()
            .w(length(props.size.get()))
            .pb(space::S4)
            .child(marks)
            .child(
                nsh_base::slider()
                    .value(move || Some(SliderValue::Single(rate.get())))
                    .min(RATES.0)
                    .max(RATES.1)
                    .step(RATES.2)
                    .accessibility_label(move || Some(props.label.get()))
                    .on_change(move |next: &SliderValue| pick(next.end()))
                    .w_full()
                    .track_style(|s| s.w_full().h(touch_height(space::S10)).justify_center())
                    .indicator_style(|s| s.h(stroke::BORDER).w_full().bg(color::border))
                    .range_style(|s| s.bg(color::foreground))
                    .thumb_style(|s| state_transition(s.w(space::S10).h(space::S6).rounded(radius::SM).border(stroke::BORDER).items_center().justify_center()))
                    .thumb_class(Some(SharedString::from("bg-card border-foreground data-dragging:border-primary focus-visible:border-ring")))
                    .render_thumb(move |_: &SliderThumbContext| view().size_full().items_center().justify_center().child(typeset(text(move || times(rate.get())), text::CAPTION).text_color(color::primary))),
            );
        if ruled { ruler.into_element() } else { segments.into_element() }
    });
    view().gap(space::S2).child(head).child(body)
}
