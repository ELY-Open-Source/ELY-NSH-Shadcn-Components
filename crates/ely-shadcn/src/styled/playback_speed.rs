//! 0240 PlaybackSpeed: how fast to play, from half to twice the speed in quarter steps.

use nsh_base::SliderValue;
use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        scrubber::{THUMB, ground, hundredths, played, rail, thumb, thumb_states, within},
        look::says,
        segmented_control::segmented_control,
        text::{measure, typeset},
        text_field::caption,
    },
    tokens::{color, space, text},
};

/// The look of a [`PlaybackSpeed`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PlaybackSpeedVariant {
    /// A segment for each rate.
    #[default]
    Default,
    /// A track with the rates under it.
    Slider,
}

/// The props of [`PlaybackSpeed`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PlaybackSpeedProps {
    /// The label; screen readers name the control by it.
    pub label: Prop<SharedString>,
    /// The rate, 0.5 to 2, read to the hundredth, one that is not offered choosing no segment; the control keeps the one chosen until the app sets another.
    #[prop(default = 1.0)]
    pub value: Prop<f64>,
    /// The word shown beside the rate at 1×.
    #[prop(default)]
    pub normal: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PlaybackSpeedVariant>,
    /// The height of the segments, 32, 36 or 40 pt, or the length of the track, 192, 256 or 320 pt.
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

/// The length of the track at `size`.
fn length(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 3.0,
        Size::Default => space::S16 * 4.0,
        Size::Large => space::S16 * 5.0,
    }
}

/// The arrow keys go from rate to rate.
#[component]
pub fn PlaybackSpeed(props: PlaybackSpeedProps, cx: Scope<PlaybackSpeedEvent>) -> impl IntoElement {
    let rate = linked_signal(move || hundredths(within(props.value.get(), RATES.0, RATES.1, 1.0)));
    let pick = move |next: f64| {
        rate.set(next);
        cx.emit(PlaybackSpeedEvent::Change(next));
    };
    let readout = move || {
        view()
            .flex_row()
            .max_w(relative(0.5))
            .gap(space::S1_5)
            .child(dynamic(move || (rate.get() == 1.0 && props.normal.with(|n| says(n))).then(|| typeset(text(props.normal).number_of_lines(1), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground))))
            .child(typeset(text(move || times(rate.get())).number_of_lines(1), text::LABEL).tabular_nums().text_color(color::foreground))
    };
    let segments = move || {
        let control = segmented_control()
            .label(props.label)
            .items(rates().into_iter().map(times).collect::<Vec<_>>())
            // A rate that is not offered chooses none of them.
            .value(move || rates().into_iter().position(|r| rate.get() == r).map_or(u32::MAX, |i| i as u32))
            .size(props.size)
            .on_change(move |i: &u32| pick(rates()[*i as usize]));
        // The segments bring the label; the rate stands across from it, over their end, or under them where both do not fit.
        let room = signal(f32::MAX);
        let words = move || props.label.with(|l| measure(l, text::LABEL)) + props.normal.with(|n| measure(n, text::BODY)) + measure(&times(RATES.0 + RATES.2), text::LABEL);
        let over = computed(move || words() + (space::S4 + space::S1_5).0 <= room.get());
        view()
            .relative()
            .self_start()
            .max_w(relative(1.0))
            .gap(space::S2)
            .on_layout(move |frame: &Bounds<Points>| room.set(frame.size.width.0))
            .child(control)
            .child(readout().style_when(move || over.get(), |s| s.absolute().top(space::S0).right(space::S0)))
    };
    let slider = move || {
        let control = nsh_base::slider()
            .value(move || Some(SliderValue::Single(rate.get())))
            .min(RATES.0)
            .max(RATES.1)
            .step(RATES.2)
            .accessibility_label(move || Some(props.label.get()))
            .on_change(move |next: &SliderValue| pick(next.end()))
            .w_full()
            // The thumb's middle stands on the first and the last rate.
            .track_style(|s| s.w_full().h(touch_height(space::S5)).justify_center().px(THUMB / 2.0))
            .indicator_style(rail)
            .range_style(|s| played(s).ml(-THUMB / 2.0))
            .thumb_style(thumb)
            .thumb_class(Some(thumb_states()));
        let mark = move |r: f64| {
            let share = ((r - RATES.0) / (RATES.1 - RATES.0)) as f32;
            let tone = move || if rate.get() == r { color::foreground() } else { color::muted_foreground() };
            view().absolute().left(relative(share)).w(space::S0).items_center().child(typeset(text(times(r)), text::CAPTION).whitespace_nowrap().tabular_nums().text_color(tone))
        };
        view()
            .w(move || length(props.size.get()))
            .max_w(relative(1.0))
            .gap(space::S1)
            .child(view().flex_row().justify_between().gap(space::S4).pb(space::S1).child(caption(text(props.label).number_of_lines(1)).flex_shrink(1.0)).child(readout()))
            .child(view().justify_center().child(ground()).child(control))
            .child(view().h(text::CAPTION.line_height).mx(THUMB / 2.0).children(rates().into_iter().map(mark)))
    };
    dynamic(move || match props.variant.get() {
        PlaybackSpeedVariant::Default => segments(),
        PlaybackSpeedVariant::Slider => slider(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rate_is_offered_when_it_reads_as_one() {
        for value in [0.5, 0.7449, 0.749, 0.75, 0.996, 1.004, 1.006, 1.1, 1.996, 2.0] {
            let rate = hundredths(value);
            for offered in rates() {
                assert_eq!(rate == offered, times(value) == times(offered), "{value} and {offered}");
            }
        }
    }
}
