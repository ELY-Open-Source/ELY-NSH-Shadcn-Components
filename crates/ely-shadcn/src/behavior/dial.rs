//! A value in `min..=max` moved by a drag on the UI thread and by WAI-ARIA's slider keys (Knob, Fader); a drag can be read back while it lasts.

use nsh_core::{
    AccessibilityActionDef, AccessibilityValue,
    element::{LinkedSignal, Spring, linked_signal},
    keymap::When,
    prelude::*,
};

use crate::{motion, tokens::motion as timing};

/// Arrows step once, pages ten steps; arrows and pages repeat while held.
const KEYS: &[(&str, bool, Nudge)] = &[
    ("right", true, Nudge::Steps(1.0)),
    ("up", true, Nudge::Steps(1.0)),
    ("left", true, Nudge::Steps(-1.0)),
    ("down", true, Nudge::Steps(-1.0)),
    ("pageup", true, Nudge::Steps(10.0)),
    ("pagedown", true, Nudge::Steps(-10.0)),
    ("home", false, Nudge::Min),
    ("end", false, Nudge::Max),
];

/// Steps between `min` and `max` when a dial takes no step of its own.
const FINE: f64 = 100.0;

/// How far from where it began a drag may end, in points, to have moved nothing.
const STILL: f32 = 0.01;

/// The spring onto a detent after a drag: the finger's speed is not carried over, so that it lands where it was let go.
const LANDING: Spring = Spring { velocity: Some(0.0), ..timing::SNAP };

#[derive(Debug, Clone, Copy)]
pub(crate) enum Nudge {
    Steps(f64),
    Min,
    Max,
}

/// Where a dial stands: `travel` is the drag along `span` points; vertical dials have `max` at 0, others `min`.
#[derive(Clone, Copy)]
pub struct Dial {
    /// Moved natively by the drag; views bind it (or nodes of it) to show the value.
    pub travel: AnimatedValue,
    /// The drag length of the whole range, in points.
    pub span: Prop<f32>,
    min: Prop<f32>,
    max: Prop<f32>,
    step: Prop<f32>,
    vertical: bool,
    /// The value as of the last drag end, key or prop change.
    held: LinkedSignal<f32>,
    /// Where the travel is while a drag that is followed lasts.
    live: Signal<Option<f32>>,
}

/// `number` as the decimal it was written as: 0.05, not 0.05000000074505806.
pub(crate) fn decimal(number: f32) -> f64 {
    number.to_string().parse().unwrap_or(f64::from(number))
}

/// The values of a dial, in `f64`: a range and a step may be more than an `f32` holds.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Scale {
    min: f64,
    max: f64,
    /// 0: continuous.
    step: f64,
}

impl Scale {
    pub(crate) fn new(min: f64, max: f64, step: f64) -> Scale {
        Scale { min, max, step: if step > 0.0 && step.is_finite() { step } else { 0.0 } }
    }

    /// How far the lowest value with `by` added or taken may be off, by rounding alone.
    fn slack(self, by: f64) -> f64 {
        2.0 * f64::EPSILON * (self.min.abs() + by.abs())
    }

    /// The last detent, from 0: the whole number of steps nearest to the range, half a step counting as one; none without a step.
    fn last(self) -> Option<f64> {
        (self.step > 0.0).then(|| ((self.max - self.min + self.slack(self.max)) / self.step).round().max(0.0))
    }

    /// The value of detent `k`, written with no more decimals than the lowest value and the step have, held to the range; what rounding leaves of a zero inside it is zero.
    fn detent(self, k: f64) -> f64 {
        let exact = self.min + k * self.step;
        let places = [self.min, self.step].map(|n| n.to_string().split_once('.').map_or(0, |(_, places)| places.len()));
        let zero = self.min < 0.0 && self.max >= 0.0 && exact.abs() <= self.slack(k * self.step);
        let written = if zero { 0.0 } else { format!("{exact:.*}", places[0].max(places[1])).parse().unwrap_or(exact) };
        written.max(self.min).min(self.max) + 0.0
    }

    /// The detent nearest to `held` of those up to `last`, the upper one of two as near.
    fn nearest(self, held: f64, last: f64) -> f64 {
        let below = ((held - self.min) / self.step).floor().max(0.0).min(last);
        let above = (below + 1.0).min(last);
        if self.detent(above) - held <= held - self.detent(below) { above } else { below }
    }

    /// `value` held to the range and moved by `by` steps, onto a detent where there are any; one that is not a number is the lowest.
    pub(crate) fn moved(self, value: f64, by: f64) -> f64 {
        let held = value.max(self.min).min(self.max);
        match self.last() {
            Some(last) => self.detent((self.nearest(held, last) + by).max(0.0).min(last)),
            None => (held + by / FINE * (self.max - self.min)).max(self.min).min(self.max),
        }
    }

    /// `value` moved by `nudge`.
    pub(crate) fn nudged(self, value: f64, nudge: Nudge) -> f64 {
        match nudge {
            Nudge::Steps(n) => self.moved(value, n),
            Nudge::Min => self.moved(self.min, 0.0),
            Nudge::Max => self.moved(self.max, 0.0),
        }
    }

    /// Where each detent stands in the range, 0 to 1, if there are up to `most` steps between them.
    fn shares(self, most: f64) -> Option<Vec<f32>> {
        self.last().filter(|last| *last <= most).map(|last| (0..=last as u32).map(|k| self.share(self.detent(k.into())) as f32).collect())
    }

    /// Where `value` stands in the range, 0 to 1.
    fn share(self, value: f64) -> f64 {
        if self.max > self.min { (value - self.min) / (self.max - self.min) } else { 0.0 }
    }
}

/// Reads where `travel` is, `from` now, into `live` on every frame until `live` is emptied.
pub fn follow(travel: AnimatedValue, live: Signal<Option<f32>>, from: f32) {
    let idle = live.with_untracked(Option::is_none);
    live.set(Some(from));
    if idle {
        read(travel, live);
    }
}

fn read(travel: AnimatedValue, live: Signal<Option<f32>>) {
    request_animation_frame(move |_| {
        spawn(async move {
            let at = travel.value().await;
            if live.with_untracked(Option::is_some) {
                live.set(Some(at));
                read(travel, live);
            }
        });
    });
}

/// `element` with the increment and decrement actions of screen readers, which call `by` with 1 or -1.
pub(crate) fn steps<E: Interactive + Accessible>(element: E, by: impl Fn(f32) + 'static) -> E {
    let action = |name: &str| AccessibilityActionDef { name: name.into(), label: None };
    element.accessibility_actions(vec![action("increment"), action("decrement")]).on_accessibility_action(move |name: &str| match name {
        "increment" => by(1.0),
        "decrement" => by(-1.0),
        _ => {}
    })
}

impl Dial {
    /// A dial over `min..=max` in steps of `step` (0: continuous) that follows `value`, dragged along `vertical` or the other axis.
    pub fn new(
        value: Prop<f32>,
        min: Prop<f32>,
        max: Prop<f32>,
        step: Prop<f32>,
        span: impl Into<Prop<f32>>,
        vertical: bool,
    ) -> Dial {
        let dial = Dial {
            travel: animated_value(0.0),
            span: span.into(),
            min,
            max,
            step,
            vertical,
            held: linked_signal(move || value.get()),
            live: signal(None),
        };
        let place = move || (dial.place(dial.value()), dial.span.get());
        let last = stored(untracked(place));
        dial.travel.set(last.get().0);
        effect(move || {
            let now = place();
            let before = last.replace(now);
            if now.1 != before.1 {
                dial.travel.set(now.0);
            } else if now.0 != before.0 {
                motion::spring(&dial.travel, now.0, timing::SNAP);
            }
        });
        dial
    }

    fn scale(self) -> Scale {
        Scale::new(decimal(self.min.get()), decimal(self.max.get()), decimal(self.step.get()))
    }

    /// Where each detent stands in the range, 0 to 1, if there are up to `most` steps between them.
    pub(crate) fn detents(self, most: f64) -> Option<Vec<f32>> {
        self.scale().shares(most)
    }

    /// The travel that shows `value`.
    fn place(self, value: f32) -> f32 {
        let share = self.scale().share(decimal(value)) as f32;
        (if self.vertical { 1.0 - share } else { share }) * self.span.get()
    }

    /// The value a drag at `travel` points to; back where it began, the one it rests on.
    fn at(self, travel: f32) -> f32 {
        let span = self.span.get();
        if span <= 0.0 || (travel - self.place(self.value())).abs() < STILL {
            return self.value();
        }
        let (scale, along) = (self.scale(), f64::from((travel / span).clamp(0.0, 1.0)));
        scale.moved(scale.min + (if self.vertical { 1.0 - along } else { along }) * (scale.max - scale.min), 0.0) as f32
    }

    /// The value it rests on: as of the last drag end, key or prop change, held to the range as it is now.
    pub fn value(self) -> f32 {
        self.scale().moved(decimal(self.held.get()), 0.0) as f32
    }

    /// The value it shows: the one under the finger while a drag it follows lasts, else the one it rests on.
    pub fn shown(self) -> f32 {
        self.live.get().map_or_else(|| self.value(), |travel| self.at(travel))
    }

    /// Follows the drag that starts now with [`Dial::shown`]; for `on_pan_start`.
    pub fn follow(self) {
        follow(self.travel, self.live, self.place(self.value()));
    }

    /// Rests on `value` and reports it, if it is another.
    fn rest(self, value: f32, changed: impl Fn(f32)) {
        if value != self.value() {
            self.held.set(value);
            changed(value);
        }
    }

    /// Settles a drag that ended at `travel` on its value.
    fn release(self, travel: f32, changed: impl Fn(f32)) {
        let value = self.at(travel);
        let to = self.place(value);
        self.live.set(None);
        if self.step.get() > 0.0 && (0.0..=self.span.get()).contains(&travel) {
            motion::spring(&self.travel, to, LANDING);
        } else {
            self.travel.set(to);
        }
        self.rest(value, changed);
    }

    /// What screen readers say: the range, the value and `text` of it.
    fn spoken(self, text: impl Fn(f32) -> String) -> AccessibilityValue {
        let now = self.value();
        AccessibilityValue {
            min: Some(self.min.get()),
            max: Some(self.max.get()),
            now: Some(now),
            text: Some(text(now)).filter(|t| !t.trim().is_empty()).map(Into::into),
            ..Default::default()
        }
    }

    /// Makes `element` the dial's control named `label`: the drag, the keys while focused, the adjustable role; `changed` hears each new value.
    pub fn control<E: Interactive + Accessible + Styled>(
        self,
        element: E,
        label: Prop<SharedString>,
        disabled: Prop<bool>,
        text: impl Fn(f32) -> String + Copy + 'static,
        changed: impl Fn(f32) + Copy + 'static,
    ) -> E {
        self.control_by(element, label, disabled, text, move |nudge| self.rest(self.scale().nudged(decimal(self.value()), nudge) as f32, changed), changed)
    }

    /// [`Dial::control`] whose keys and screen reader actions call `nudged`, for a value an `f32` does not hold.
    pub(crate) fn control_by<E: Interactive + Accessible + Styled>(
        self,
        element: E,
        label: Prop<SharedString>,
        disabled: Prop<bool>,
        text: impl Fn(f32) -> String + Copy + 'static,
        nudged: impl Fn(Nudge) + Copy + 'static,
        changed: impl Fn(f32) + Copy + 'static,
    ) -> E {
        let focused = signal(false);
        effect(move || {
            if !focused.get() || disabled.get() {
                return;
            }
            for &(keystroke, repeat, nudge) in KEYS {
                on_key_with(
                    keystroke,
                    KeyOptions {
                        when: When::NotEditing,
                        repeat,
                        ..KeyOptions::default()
                    },
                    move |_| nudged(nudge),
                );
            }
        });
        let vertical = self.vertical;
        let (x, y) = if vertical {
            (None, Some(&self.travel))
        } else {
            (Some(&self.travel), None)
        };
        steps(element, move |by| nudged(Nudge::Steps(by.into())))
            .disabled(disabled)
            .pointer_events(move || {
                if disabled.get() {
                    PointerEvents::None
                } else {
                    PointerEvents::Auto
                }
            })
            .focusable(move || !disabled.get())
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(label)
            .accessibility_value(move || Some(self.spoken(text)))
            .pan_values(x, y)
            .on_pan_end(move |e: &PanEvent| {
                let ended = if vertical { e.value_y } else { e.value_x };
                self.release(ended.expect("a dial's pan binds its travel"), changed);
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{Nudge, Scale, decimal};

    /// The scale of a dial's own numbers.
    fn scale(min: f32, max: f32, step: f32) -> Scale {
        Scale::new(decimal(min), decimal(max), decimal(step))
    }

    /// The lowest, the highest and the step of ranges with detents: plain ones, ones no whole number of steps long, huge ones, empty ones.
    const RANGES: [(f32, f32, f32); 17] = [(-3e23, 0.0, 5e22), (-0.3, 0.0, 0.1), (1.0, 1e16, 1.0), (0.0, 0.7, 0.2), (-3e23, 3e23, 5e22), (0.0, 1.0, 0.7), (0.0, 1.0, 0.01), (-0.3, 0.3, 0.1), (0.0, 1.0, 0.4), (0.0, 1.0, 0.3), (-60.0, 6.0, 0.5), (-3e38, 3e38, 5e37), (-1e8, 1e8, 0.1), (0.0, 1.0, 5.0), (2.0, 2.0, 0.1), (3.0, 1.0, 0.5), (0.1, 0.7, 0.05)];

    #[test]
    fn detents_stay_and_steps_move_by_whole_ones() {
        for (min, max, step) in RANGES {
            let (scale, name) = (scale(min, max, step), format!("{min}..{max} by {step}"));
            let last = scale.last().unwrap();
            let middle = (last / 2.0).round();
            let ks = (0..200).map(f64::from).chain((-100..100).map(|i| middle + f64::from(i))).filter(|k| (0.0..=last).contains(k));
            for k in ks {
                let at = |k: f64| scale.detent(k.max(0.0).min(last)) as f32;
                let value = at(k);
                // Detents an `f32` cannot tell apart are one.
                if (k > 0.0 && at(k - 1.0) == value) || (k < last && at(k + 1.0) == value) {
                    continue;
                }
                let moved = |by: f64| scale.moved(decimal(value), by) as f32;
                assert!(value <= max && value.to_bits() != (-0.0_f32).to_bits(), "{name}: {value:?}");
                for by in [0.0, 1.0, -1.0, 10.0, -10.0] {
                    assert_eq!(moved(by), at(k + by), "{name}: {by} from {value:?}");
                }
            }
        }
        assert_eq!(scale(-0.3, 0.3, 0.1).detent(3.0), 0.0);
        assert_eq!(scale(-3e38, 3e38, 5e37).last(), Some(12.0));
    }

    /// Detents rise with their number, start at the lowest value and stay in the range, and moving by nothing twice is moving once.
    #[test]
    fn every_result_is_in_the_range() {
        for (min, max, step) in RANGES.into_iter().filter(|r| r.0 <= r.1).chain([(-1.0, -0.1, 1.0), (-0.3, -0.05, 0.1), (0.1, 0.9, 1.0), (-2.0, 0.5, 1.0)]) {
            let (scale, name) = (scale(min, max, step), format!("{min}..{max} by {step}"));
            let last = scale.last().unwrap();
            assert_eq!(scale.detent(0.0), scale.min, "{name}");
            let detents: Vec<f64> = (0..=200).map(|k| scale.detent(f64::from(k).min(last))).chain([scale.detent(last)]).collect();
            assert!(detents.windows(2).all(|d| d[0] <= d[1]), "{name}: {detents:?}");
            for v in detents.into_iter().chain([f64::NEG_INFINITY, f64::INFINITY, scale.min, scale.max, 0.0]) {
                let once = scale.moved(v, 0.0);
                assert!((scale.min..=scale.max).contains(&once), "{name}: {v} gives {once}");
                assert_eq!(scale.moved(once, 0.0), once, "{name}: {v}");
            }
        }
    }

    #[test]
    fn the_end_of_a_range_up_to_zero_is_zero() {
        assert_eq!(scale(-3e23, 0.0, 5e22).nudged(-3e23, Nudge::Max), 0.0);
    }

    #[test]
    fn a_page_of_a_huge_range_is_a_tenth_of_it() {
        assert_eq!(Scale::new(0.0, 2e307, 0.0).nudged(0.0, Nudge::Steps(10.0)), 2e306);
    }

    #[test]
    fn a_detent_is_shown_where_it_is() {
        let shares = |min, max, step| scale(min, max, step).shares(12.0);
        assert_eq!(shares(0.0, 1.0, 0.7), Some(vec![0.0, 0.7]));
        assert_eq!(shares(0.0, 0.7, 0.2).map(|s| (s.len(), s[4])), Some((5, 1.0)));
        assert_eq!((shares(0.0, 1.0, 0.0), shares(0.0, 1.0, 0.01)), (None, None));
    }

    #[test]
    fn a_step_that_is_none_leaves_a_dial_continuous() {
        for step in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            let scale = scale(0.0, 2.0, step);
            assert_eq!((scale.last(), scale.moved(0.123, 0.0), scale.moved(1.0, 1.0), scale.moved(f64::NAN, 0.0)), (None, 0.123, 1.02, 0.0), "{step}");
        }
    }
}
