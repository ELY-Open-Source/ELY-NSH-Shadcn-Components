//! 0242 Scrubber: a timeline to seek along, with the time played, the time left and how much has loaded.

use nsh_base::{SliderThumbContext, SliderValue};
use nsh_core::{TransformKind, element::{StyleRefinement, linked_signal}, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::animate,
    styled::{look::says, text::typeset},
    tokens::{color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`Scrubber`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ScrubberVariant {
    /// One track between the times.
    #[default]
    Default,
    /// The track cut where each chapter starts, the current one named over it.
    Chapters,
}

/// The props of [`Scrubber`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrubberProps {
    /// What screen readers call the track.
    pub label: Prop<SharedString>,
    /// The position, in seconds.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The length, in seconds; without one, as in a live stream, the time reads and the track takes no seek.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// How far it has loaded, in seconds.
    #[prop(default)]
    pub buffered: Prop<f64>,
    /// Where each chapter starts, in seconds, in order.
    #[prop(default)]
    pub marks: Prop<Vec<f64>>,
    /// Each chapter's name, in the same order.
    #[prop(default)]
    pub chapters: Prop<Vec<SharedString>>,
    /// The word screen readers say before the loaded time; empty says nothing.
    #[prop(default)]
    pub buffer_label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ScrubberVariant>,
}

/// What a [`Scrubber`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrubberEvent {
    /// A drag, a press or a key moved the position: the seconds asked for.
    #[args(value)]
    Seek(f64),
}

/// `value` held between `least` and `most`; what is not a number is `otherwise`.
pub(crate) fn within(value: f64, least: f64, most: f64, otherwise: f64) -> f64 {
    if value.is_nan() { otherwise } else { value.clamp(least, most) }
}

/// `value` to the hundredth that is read out.
pub(crate) fn hundredths(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// `seconds` as minutes:seconds, hours in front past the hour; no time at all is 0.
pub(crate) fn clock(seconds: f64) -> String {
    let s = if seconds.is_finite() { seconds.max(0.0).round() as u64 } else { 0 };
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
}

/// The longest clip a timer runs, a day in seconds.
const DAY: f32 = 86400.0;

/// `seconds` as a clip's length: none for no number, a day at most.
pub(crate) fn clip(seconds: f32) -> f32 {
    seconds.max(0.0).min(DAY)
}

/// Where `at` stands in `length`: inside it where it is known, and at the start when it is no number of seconds.
pub(crate) fn placed(at: f64, length: f64) -> f64 {
    if length.is_finite() && length > 0.0 {
        within(at, 0.0, length, 0.0)
    } else if at.is_finite() {
        at.max(0.0)
    } else {
        0.0
    }
}

/// The whole seconds played at `at` of `length`, and those left: they change together and add up to the length, where it is known.
pub(crate) fn elapsed_and_left(at: f64, length: f64) -> (f64, f64) {
    let at = placed(at, length);
    let played = at.floor();
    if !length.is_finite() || length <= 0.0 {
        return (played, 0.0);
    }
    (played, if at >= length { 0.0 } else { length.ceil() - played })
}

/// The height of a media track, and the side of its thumb.
pub(crate) const RAIL: Points = space::S1;
pub(crate) const THUMB: Points = px(space::S3.0 + space::S0_5.0);

/// The indicator, inside which the range and the thumb are placed: the track's length.
pub(crate) fn rail(style: StyleRefinement) -> StyleRefinement {
    style.w_full().h(RAIL)
}

/// The played part of a media track.
pub(crate) fn played(style: StyleRefinement) -> StyleRefinement {
    style.rounded(radius::FULL).bg(color::primary)
}

/// The round thumb of a media track.
pub(crate) fn thumb(style: StyleRefinement) -> StyleRefinement {
    style.size(THUMB).rounded(radius::FULL).border(stroke::BORDER).border_color(color::primary).bg(color::primary_foreground).shadow(shadow::SM)
}

/// The soft ring around that thumb under a pointer, dragged or with the keyboard focus.
pub(crate) fn thumb_states() -> SharedString {
    let ring = format!("ring-[{}px]", stroke::RING.0);
    format!("ring-ring/{} hover:{ring} data-dragging:{ring} focus-visible:{ring}", opacity::RING * 100.0).into()
}

/// The ground of a media track, behind the slider that fills it.
pub(crate) fn ground() -> View {
    view().absolute().left(space::S0).right(space::S0).h(RAIL).rounded(radius::FULL).bg(color::muted)
}

/// Arrows step a second, Home and End jump to the ends; the time shows over the thumb while it is dragged.
#[component]
pub fn Scrubber(props: ScrubberProps, cx: Scope<ScrubberEvent>) -> impl IntoElement {
    let at = linked_signal(move || props.value.get());
    let dragging = signal(false);
    let length = move || Some(props.duration.get()).filter(|d| d.is_finite()).unwrap_or(0.0).max(0.0);
    let now = move || placed(at.get(), length());
    effect(move || {
        if length() <= 0.0 {
            dragging.set(false);
        }
    });
    let buffered = move || placed(props.buffered.get(), length());
    let share = move |seconds: f64| if length() > 0.0 { within(seconds / length(), 0.0, 1.0, 0.0) as f32 } else { 0.0 };
    let cut = move || props.variant.get() == ScrubberVariant::Chapters && length() > 0.0;
    let loaded = animated_value(untracked(|| share(buffered())));
    effect(move || animate(&loaded, share(buffered()), motion::SLOW, motion::OUT));
    let name = move || {
        let chapter = props.marks.with(|m| m.iter().rposition(|start| *start <= now()));
        chapter.and_then(|i| props.chapters.with(|c| c.get(i).cloned())).unwrap_or_default()
    };
    let times = move || elapsed_and_left(now(), length());
    let time = |words: Text| typeset(words.number_of_lines(1), text::CAPTION).tabular_nums().text_color(color::muted_foreground);
    let buffer = view()
        .absolute()
        .left(space::S0)
        .right(space::S0)
        .h(RAIL)
        .rounded(radius::FULL)
        .overflow_hidden()
        .accessible(move || props.buffer_label.with(|l| says(l)))
        .label(move || SharedString::from(format!("{} {}", props.buffer_label.get(), clock(buffered()))))
        .child(view().size_full().origin_left().bg(|| color::muted_foreground().opacity(opacity::RING)).bind_transform(TransformKind::ScaleX, &loaded));
    let gaps = dynamic(move || {
        let starts = if cut() { props.marks.get() } else { vec![] };
        let gap = |start: f64| view().absolute().top(space::S0).bottom(space::S0).left(relative(share(start))).ml(-stroke::LINE / 2.0).w(stroke::LINE).bg(color::background);
        view().absolute().left(space::S0).right(space::S0).h(RAIL).pointer_events(PointerEvents::None).children(starts.into_iter().filter(|start| *start > 0.0 && *start < length()).map(gap).collect::<Vec<_>>())
    });
    let tag = move |_: &SliderThumbContext| {
        let lift = animated_value(0.0);
        effect(move || animate(&lift, if dragging.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        view().size_full().items_center().child(
            typeset(text(move || SharedString::from(clock(times().0))), text::CAPTION)
                .absolute()
                .bottom(space::S6)
                .whitespace_nowrap()
                .tabular_nums()
                .px(space::S2)
                .py(space::S1)
                .rounded(radius::MD)
                .bg(color::foreground)
                .text_color(color::background)
                .bind_opacity(&lift)
                .bind_transform(TransformKind::TranslateY, &lift.interpolate(&[0.0, 1.0], &[space::S1.0, 0.0])),
        )
    };
    let slider = nsh_base::slider()
        .value(move || Some(SliderValue::Single(now().min(length()))))
        .min(0.0)
        .max(move || length().max(f64::EPSILON))
        .step(1.0)
        .disabled(move || length() <= 0.0)
        .accessibility_label(move || Some(props.label.get()))
        .on_change(move |next: &SliderValue| {
            let seconds = next.end();
            dragging.set(true);
            at.set(seconds);
            cx.emit(ScrubberEvent::Seek(seconds));
        })
        .on_change_end(move |_: &SliderValue| dragging.set(false))
        .w_full()
        .track_style(|s| s.w_full().h(touch_height(space::S5)).justify_center())
        .indicator_style(rail)
        .range_style(played)
        .thumb_style(thumb)
        .thumb_class(Some(thumb_states()))
        .render_thumb(tag);
    let track = view().flex_1().justify_center().child(ground()).child(buffer).child(gaps).child(slider);
    view()
        .w_full()
        .gap(space::S1)
        .child(dynamic(move || (cut() && props.chapters.with(|c| c.iter().any(|c| says(c)))).then(|| {
            // Its room stays in a chapter without a name, so that the track does not move.
            view().min_h(text::LABEL.line_height).child(when(move || says(&name()), move || typeset(text(name).number_of_lines(1), text::LABEL).text_color(color::foreground)))
        })))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S3)
                .child(time(text(move || SharedString::from(clock(times().0)))))
                .child(track)
                .child(time(text(move || SharedString::from(format!("-{}", clock(times().1)))))),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ODD: [f64; 9] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, -0.0, 0.4, 59.6, 3600.0, 1e300];

    #[test]
    fn a_share_is_always_a_share() {
        for value in ODD {
            assert!((0.0..=1.0).contains(&within(value, 0.0, 1.0, 0.0)), "{value}");
        }
    }

    #[test]
    fn no_time_reads_as_zero() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -5.0] {
            assert_eq!(clock(value), "00:00", "{value}");
        }
        assert_eq!(clock(3661.0), "1:01:01");
    }

    #[test]
    fn played_and_left_add_up() {
        for at in ODD {
            for length in ODD {
                let (played, left) = elapsed_and_left(at, length);
                assert!(played.is_finite() && played >= 0.0 && left.is_finite() && left >= 0.0, "{at} of {length}: {played}, {left}");
                if length.is_finite() && length > 0.0 {
                    assert!(played <= length && played + left <= length.ceil(), "{at} of {length}: {played}, {left}");
                }
            }
        }
        assert_eq!(elapsed_and_left(90.0, 60.0), (60.0, 0.0));
        assert_eq!(elapsed_and_left(12.5, 60.0), (12.0, 48.0));
    }
}
