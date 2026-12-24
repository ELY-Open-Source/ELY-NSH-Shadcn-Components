//! 0315 TransportKey: the transport of a recorder, rewind, stop, play or pause, forward, record and loop in a row.

use nsh_core::{
    element::{element_ref, linked_signal},
    keymap::When,
    prelude::*,
};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, icon},
        look::{either, named, raised, says},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`TransportKey`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TransportKeyVariant {
    /// Separate buttons, each with its name under it.
    #[default]
    Default,
    /// The buttons joined in one border, without names.
    Strip,
}

/// The props of [`TransportKey`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TransportKeyProps {
    /// The buttons' names, a button without one is not there: play, pause, stop, record, rewind, forward, loop, then what screen readers call the record button while it is armed.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// It is playing; the transport keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TransportKeyVariant>,
    /// The buttons' height: 36, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TransportKey`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransportKeyEvent {
    /// Play was pressed while it stood.
    Play,
    /// Pause was pressed while it played.
    Pause,
    /// Stop was pressed.
    Stop,
    /// Record was armed or disarmed: whether it is armed.
    #[args(on)]
    Record(bool),
    /// Rewind was pressed.
    Rewind,
    /// Forward was pressed.
    Forward,
    /// Loop was turned on or off: whether it is on.
    #[args(on)]
    Loop(bool),
}

/// How a button of the transport stands.
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Off,
    /// Shaded and outlined: loop.
    On,
    /// Filled: play.
    Running,
    /// Tinted and outlined in the error color: record.
    Armed,
}

/// A button of the transport: its glyph, its name, what screen readers call it and how it stands.
#[derive(Clone, Copy)]
struct Part {
    glyph: Prop<IconGlyph>,
    name: Prop<SharedString>,
    spoken: Prop<SharedString>,
    state: Prop<State>,
}

/// The height of a button at `size`.
fn tall(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL,
        Size::Default => size::CONTROL_LARGE,
        Size::Large => space::S12,
    }
}

/// How faint the mark of an armed record button gets as it pulses.
const FAINT: f32 = 0.4;

/// `part` as a button, joined to its neighbors in a `strip` or over its name, nothing without one; `mark` is how strongly its glyph shows.
fn control(part: Part, strip: bool, size: Prop<Size>, mark: AnimatedValue, press: impl Fn() + Copy + 'static) -> AnyElement {
    named(
        move || part.name.get(),
        move || {
            let state = move || part.state.get();
            let button = nsh_base::button()
                .selected(move || state() != State::Off)
                .accessibility_label(move || Some(part.spoken.get()))
                .on_press(press)
                .items_center()
                .justify_center()
                .h(move || touch_height(tall(size.get())))
                .w(move || touch_height(tall(size.get()) + space::S2));
            let button = face(button, move || match (state(), strip) {
                (State::Running, _) => ButtonVariant::Default,
                (_, true) => ButtonVariant::Ghost,
                (_, false) => ButtonVariant::Outline,
            })
            .style_when(move || state() == State::On, |s| s.bg(color::accent).border_color(color::primary))
            .style_when(move || state() == State::Armed, |s| s.bg(|| color::destructive().opacity(opacity::TINT)).border_color(color::destructive).text_color(color::destructive))
            .child(view().bind_opacity(&mark).child(icon().glyph(part.glyph)));
            if strip {
                return view().flex_shrink(1.0).min_w(touch_min()).child(button.max_w(relative(1.0)));
            }
            let name = typeset(text(part.name).number_of_lines(1), text::CAPTION).text_color(move || if state() == State::Off { color::muted_foreground() } else { color::foreground() });
            view().items_center().gap(space::S1_5).min_w(space::S12 + space::S2).child(button).child(name)
        },
    )
}

/// Six buttons; while one has the focus, P plays or pauses, R arms record and L turns loop on or off.
#[component]
pub fn TransportKey(props: TransportKeyProps, cx: Scope<TransportKeyEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let running = linked_signal(move || props.playing.get());
    let (armed, looping) = (signal(false), signal(false));
    let (still, pulse) = (animated_value(1.0), animated_value(1.0));
    effect(move || {
        if armed.get() && !reduce_motion() {
            pulse.keyframes([Keyframe::new(1.0), Keyframe::new(FAINT), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            pulse.set(1.0);
        }
    });
    let play = move || {
        running.set(!running.get());
        cx.emit(if running.get() { TransportKeyEvent::Play } else { TransportKeyEvent::Pause });
    };
    let stop = move || {
        running.set(false);
        cx.emit(TransportKeyEvent::Stop);
    };
    let record = move || {
        armed.set(!armed.get());
        cx.emit(TransportKeyEvent::Record(armed.get()));
    };
    let turn = move || {
        looping.set(!looping.get());
        cx.emit(TransportKeyEvent::Loop(looping.get()));
    };
    // A button that goes takes what it turned on with it.
    effect(move || {
        let gone = [3, 6].map(|i| word(i).is_empty());
        untracked(|| {
            if gone[0] && armed.get() {
                record();
            }
            if gone[1] && looping.get() {
                turn();
            }
        });
    });
    // The other name stands in for the one that is missing, so that what plays can be paused.
    let player = Prop::bind(move || if running.get() { either(word(1), || word(0)) } else { either(word(0), || word(1)) });
    let (row, within) = (element_ref(), signal(false));
    row.on_focus_in(move || within.set(true));
    row.on_focus_out(move || within.set(false));
    effect(move || {
        if !within.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        if says(&player.get()) {
            on_key_with("p", keys, move |_| play());
        }
        if says(&word(3)) {
            on_key_with("r", keys, move |_| record());
        }
        if says(&word(6)) {
            on_key_with("l", keys, move |_| turn());
        }
    });
    let plain = move |glyph: IconGlyph, i: usize| {
        let name = Prop::bind(move || word(i));
        Part { glyph: Prop::from(glyph), name, spoken: name, state: Prop::from(State::Off) }
    };
    let lit = |on: Signal<bool>, state: State| Prop::bind(move || if on.get() { state } else { State::Off });
    let player = Part {
        glyph: Prop::bind(move || if running.get() { IconGlyph::Pause } else { IconGlyph::Play }),
        name: player,
        spoken: player,
        state: Prop::bind(move || if running.get() { State::Running } else { State::Off }),
    };
    let recorder = Part { spoken: Prop::bind(move || if armed.get() && !word(7).is_empty() { word(7) } else { word(3) }), state: lit(armed, State::Armed), ..plain(IconGlyph::Record, 3) };
    let looper = Part { state: lit(looping, State::On), ..plain(IconGlyph::Loop, 6) };
    let buttons = dynamic(move || {
        let strip = props.variant.get() == TransportKeyVariant::Strip;
        let row = view()
            .flex_row()
            .child(control(plain(IconGlyph::Previous, 4), strip, props.size, still, move || cx.emit(TransportKeyEvent::Rewind)))
            .child(control(plain(IconGlyph::Stop, 2), strip, props.size, still, stop))
            .child(control(player, strip, props.size, still, play))
            .child(control(plain(IconGlyph::Next, 5), strip, props.size, still, move || cx.emit(TransportKeyEvent::Forward)))
            .child(control(recorder, strip, props.size, pulse, record))
            .child(control(looper, strip, props.size, still, turn));
        if strip { row.gap(space::S0_5).p(space::S1).rounded(radius::LG).border(stroke::BORDER).border_color(color::input).bg(raised).shadow(shadow::XS) } else { row.flex_wrap().gap(space::S2) }
    });
    // Hugs the buttons in a column without leaving the middle of a row.
    view().items_start().child(view().element_ref(&row).max_w(relative(1.0)).child(buttons))
}
