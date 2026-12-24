//! 0329 ClockDisplay: a clock in seven-segment digits that runs on by itself, in 24 or 12 hours, and says whether a time server keeps it.

use std::time::Duration;

use nsh_core::{element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        look::{ringed, says},
        segment_display::{digits, screen, tall, tones},
        stat_card::spoken,
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, opacity, space, text},
};

/// The look of a [`ClockDisplay`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ClockDisplayVariant {
    /// Digits in the primary color on a card.
    #[default]
    Default,
    /// Light digits on a face in the primary color.
    Filled,
}

/// The props of [`ClockDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ClockDisplayProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The time in seconds after midnight; the clock runs on from it.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The names of the 24-hour and the 12-hour mode.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The mode: 0 24 hours, 1 12 hours; the clock keeps what was pressed until the app sets another.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The words for the morning, the afternoon and the time server.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// A time server keeps the clock.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ClockDisplayVariant>,
    /// The digits' height: 24, 40 or 64 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ClockDisplay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClockDisplayEvent {
    /// A press or the M key switched the mode: its index.
    #[args(index)]
    Mode(u32),
}

/// The seconds of a day.
const DAY: u64 = 86_400;

/// How faint a colon gets between two seconds.
const FAINT: f32 = 0.2;

/// A press switches between 24 and 12 hours, as M does while it has the focus; the words drop under the digits where there is no room beside them.
#[component]
pub fn ClockDisplay(props: ClockDisplayProps, cx: Scope<ClockDisplayEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    // Counted from when it was set, not tick by tick, so that a sleeping page does not lose time.
    let set = computed(move || (u64::from(props.value.get()), nsh_core::time::now()));
    let tick = signal(0_u32);
    set_interval(Duration::from_millis(motion::TICK as u64), move || tick.update(|t| *t = t.wrapping_add(1)));
    let now = computed(move || {
        tick.get();
        let (from, at) = set.get();
        (from + nsh_core::time::now().duration_since(at).as_secs()) % DAY
    });
    let twelve = linked_signal(move || props.mode.get() % 2 == 1);
    let flip = move || {
        twelve.set(!twelve.get());
        cx.emit(ClockDisplayEvent::Mode(twelve.get().into()));
    };
    let focused = signal(false);
    effect(move || {
        if focused.get() {
            on_key_with("m", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| flip());
        }
    });
    let shown = move || {
        let (hour, rest) = (now.get() / 3600, now.get() % 3600);
        format!("{:02}:{:02}:{:02}", if twelve.get() { (hour + 11) % 12 + 1 } else { hour }, rest / 60, rest % 60)
    };
    let half = move || if twelve.get() { word(if now.get() >= DAY / 2 { 1 } else { 0 }) } else { SharedString::default() };
    let mode = move || props.modes.with(|m| m.get(usize::from(twelve.get())).filter(|w| says(w)).cloned().unwrap_or_default());
    let colon = animated_value(1.0);
    effect(move || {
        if reduce_motion() {
            colon.set(1.0);
        } else {
            colon.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, FAINT), Keyframe::new(1.0)], KeyframeTiming::new(motion::TICK).easing(motion::steps(2)).infinite());
        }
    });
    let filled = move || props.variant.get() == ClockDisplayVariant::Filled;
    let quiet = move || if filled() { color::primary_foreground().opacity(opacity::HOVER) } else { color::muted_foreground() };
    let caption = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    let beside = move || if twelve.get() { half() } else { mode() };
    let period = typeset(text(beside).number_of_lines(1), caption).style_when(move || beside().is_empty(), |s| s.hidden()).text_color(move || if twelve.get() { tones(filled()).0 } else { quiet() });
    let server = dynamic(move || {
        (!word(2).is_empty()).then(|| {
            let kept = move || props.connected.get();
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .text_color(quiet)
                .child(icon().glyph(move || if kept() { IconGlyph::Check } else { IconGlyph::Close }).size(Size::Small))
                .child(typeset(text(move || word(2)).number_of_lines(1), text::CAPTION).flex_shrink(1.0).style_when(move || !kept(), |s| s.line_through()))
        })
    });
    let clock = state_transition(screen(filled))
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || SharedString::from(spoken([props.label.get(), shown().into(), half(), mode()])))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(flip)
        .cursor(Cursor::Pointer)
        .flex_row()
        .flex_wrap()
        .items_center()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .gap(space::S4)
        .min_h(touch_min())
        .px(space::S4)
        .py(space::S3)
        .hover(move |s| s.bg(move || if filled() { color::primary().opacity(opacity::HOVER) } else { color::accent() }))
        .focus_visible(ringed)
        .child(digits(shown, || 0, move || tall(props.size.get()), move || tones(filled()), colon))
        .child(view().max_w(relative(1.0)).gap(space::S1).style_when(move || beside().is_empty() && word(2).is_empty(), |s| s.hidden()).child(period).child(server));
    // Hugs the clock in a column without leaving the middle of a row.
    view().items_start().flex_shrink(1.0).min_h(auto()).child(clock)
}
