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
const FINE: f32 = 100.0;

/// The spring onto a detent after a drag: the finger's speed is not carried over, so that it lands where it was let go.
const LANDING: Spring = Spring { velocity: Some(0.0), ..timing::SNAP };

#[derive(Debug, Clone, Copy)]
enum Nudge {
    Steps(f32),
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
fn decimal(number: f32) -> f64 {
    number.to_string().parse().unwrap_or(f64::from(number))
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

    /// `value` held to the range and snapped to the step; one that is not a number is the lowest.
    fn snap(self, value: f32) -> f32 {
        let (min, max, step) = (self.min.get(), self.max.get(), self.step.get());
        let held = value.max(min).min(max);
        if step > 0.0 {
            let steps = f64::from(((held - min) / step).round());
            ((decimal(min) + steps * decimal(step)) as f32).min(max)
        } else {
            held
        }
    }

    /// The travel that shows `value`.
    fn place(self, value: f32) -> f32 {
        let (min, max) = (self.min.get(), self.max.get());
        let share = if max > min { (value - min) / (max - min) } else { 0.0 };
        (if self.vertical { 1.0 - share } else { share }) * self.span.get()
    }

    /// The value a drag at `travel` points to.
    fn at(self, travel: f32) -> f32 {
        let (min, max, span) = (self.min.get(), self.max.get(), self.span.get());
        if span <= 0.0 {
            return self.value();
        }
        let along = (travel / span).clamp(0.0, 1.0);
        self.snap(min + (if self.vertical { 1.0 - along } else { along }) * (max - min))
    }

    /// The value it rests on: as of the last drag end, key or prop change, held to the range as it is now.
    pub fn value(self) -> f32 {
        self.snap(self.held.get())
    }

    /// The value it shows: the one under the finger while a drag it follows lasts, else the one it rests on.
    pub fn shown(self) -> f32 {
        self.live.get().map_or_else(|| self.value(), |travel| self.at(travel))
    }

    /// Follows the drag that starts now with [`Dial::shown`]; for `on_pan_start`.
    pub fn follow(self) {
        follow(self.travel, self.live, self.place(self.value()));
    }

    /// Settles a drag that ended at `travel` on its value and reports it.
    fn release(self, travel: f32, changed: impl Fn(f32)) {
        let value = self.at(travel);
        let to = self.place(value);
        self.live.set(None);
        self.held.set(value);
        if self.step.get() > 0.0 && (0.0..=self.span.get()).contains(&travel) {
            motion::spring(&self.travel, to, LANDING);
        } else {
            self.travel.set(to);
        }
        changed(value);
    }

    /// Moves by `nudge` and reports the value.
    fn nudge(self, nudge: Nudge, changed: impl Fn(f32)) {
        let (min, max, step) = (self.min.get(), self.max.get(), self.step.get());
        let step = if step > 0.0 { step } else { (max - min) / FINE };
        let value = self.snap(match nudge {
            Nudge::Steps(n) => self.value() + n * step,
            Nudge::Min => min,
            Nudge::Max => max,
        });
        self.held.set(value);
        changed(value);
    }

    /// What screen readers say: the range, the value and `text` of it.
    fn spoken(self, text: impl Fn(f32) -> String) -> AccessibilityValue {
        let now = self.value();
        AccessibilityValue {
            min: Some(self.min.get()),
            max: Some(self.max.get()),
            now: Some(now),
            text: Some(text(now).into()),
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
                    move |_| self.nudge(nudge, changed),
                );
            }
        });
        let vertical = self.vertical;
        let (x, y) = if vertical {
            (None, Some(&self.travel))
        } else {
            (Some(&self.travel), None)
        };
        steps(element, move |by| self.nudge(Nudge::Steps(by), changed))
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
