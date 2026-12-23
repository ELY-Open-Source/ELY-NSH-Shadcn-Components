//! A value in `min..=max` moved by a drag on the UI thread and by WAI-ARIA's slider keys (Knob, Fader).

use nsh_core::{AccessibilityActionDef, AccessibilityValue, keymap::When, prelude::*};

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
    pub span: Signal<f32>,
    min: Prop<f32>,
    max: Prop<f32>,
    step: Prop<f32>,
    vertical: bool,
    /// The value as of the last drag end, key or prop change.
    pub value: Signal<f32>,
}

impl Dial {
    /// A dial over `min..=max` in steps of `step` (0: continuous) that follows `value`, dragged along `vertical` or the other axis.
    pub fn new(
        value: Prop<f32>,
        min: Prop<f32>,
        max: Prop<f32>,
        step: Prop<f32>,
        span: f32,
        vertical: bool,
    ) -> Dial {
        let dial = Dial {
            travel: animated_value(0.0),
            span: signal(span),
            min,
            max,
            step,
            vertical,
            value: signal(value.get_untracked()),
        };
        effect(move || dial.show(value.get()));
        dial
    }

    /// `value` clamped to the range and snapped to the step.
    fn snap(self, value: f32) -> f32 {
        let (min, max, step) = (
            self.min.get_untracked(),
            self.max.get_untracked(),
            self.step.get_untracked(),
        );
        let value = value.clamp(min, max);
        if step > 0.0 {
            (min + ((value - min) / step).round() * step).min(max)
        } else {
            value
        }
    }

    /// The travel that shows `value`.
    fn travel_of(self, value: f32) -> f32 {
        let (min, max) = (self.min.get_untracked(), self.max.get_untracked());
        let fraction = if max > min {
            (value - min) / (max - min)
        } else {
            0.0
        };
        (if self.vertical {
            1.0 - fraction
        } else {
            fraction
        }) * self.span.get()
    }

    /// Takes `value` and moves the travel there at once.
    fn show(self, value: f32) {
        let value = self.snap(value);
        self.value.set(value);
        self.travel.set(self.travel_of(value));
    }

    /// The value a drag that ended at `travel` picks.
    fn at_travel(self, travel: f32) -> f32 {
        let (min, max, span) = (
            self.min.get_untracked(),
            self.max.get_untracked(),
            self.span.get_untracked(),
        );
        let along = if span > 0.0 {
            (travel / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let fraction = if self.vertical { 1.0 - along } else { along };
        self.snap(min + fraction * (max - min))
    }

    /// Changes the drag length (a fader laid out anew), keeping the value.
    pub fn resize(self, span: f32) {
        self.span.set(span);
        self.travel.set(self.travel_of(self.value.get_untracked()));
    }

    /// Settles a drag that ended at `travel` on its value and reports it.
    fn release(self, travel: f32, changed: impl Fn(f32)) {
        let value = self.at_travel(travel);
        self.value.set(value);
        self.travel.set(self.travel_of(value));
        changed(value);
    }

    /// Moves by `nudge`, animated (R4: OUT over FAST), and reports the value.
    fn nudge(self, nudge: Nudge, changed: impl Fn(f32)) {
        let (min, max, step) = (
            self.min.get_untracked(),
            self.max.get_untracked(),
            self.step.get_untracked(),
        );
        let step = if step > 0.0 { step } else { (max - min) / FINE };
        let value = self.snap(match nudge {
            Nudge::Steps(n) => self.value.get_untracked() + n * step,
            Nudge::Min => min,
            Nudge::Max => max,
        });
        self.value.set(value);
        motion::animate(
            &self.travel,
            self.travel_of(value),
            timing::FAST,
            timing::OUT,
        );
        changed(value);
    }

    /// What screen readers say: the range, the value and `text` of it.
    fn spoken(self, text: impl Fn(f32) -> String) -> AccessibilityValue {
        let now = self.value.get();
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
        let action = |name: &str| AccessibilityActionDef {
            name: name.into(),
            label: None,
        };
        let vertical = self.vertical;
        let (x, y) = if vertical {
            (None, Some(&self.travel))
        } else {
            (Some(&self.travel), None)
        };
        element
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
            .accessibility_actions(vec![action("increment"), action("decrement")])
            .on_accessibility_action(move |name: &str| match name {
                "increment" => self.nudge(Nudge::Steps(1.0), changed),
                "decrement" => self.nudge(Nudge::Steps(-1.0), changed),
                _ => {}
            })
            .pan_values(x, y)
            .on_pan_end(move |e: &PanEvent| {
                let ended = if vertical { e.value_y } else { e.value_x };
                self.release(ended.expect("a dial's pan binds its travel"), changed);
            })
    }
}
