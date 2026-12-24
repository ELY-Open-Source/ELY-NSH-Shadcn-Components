//! 0280 CallControls: the buttons of a call: microphone, camera, screen, more, and the one that leaves, with how long it lasts.

use std::time::Duration;

use nsh_core::prelude::*;

use crate::{
    IconGlyph, Size, icon,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        button::{ButtonVariant, face, height},
        look::{card, named, ringed, says},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, shadow, space, text},
};

/// The look of a [`CallControls`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CallControlsVariant {
    /// A bar as wide as its container: the time, the buttons in the middle, and the one that leaves.
    #[default]
    Default,
    /// A pill that floats over the video; short of room its buttons wrap.
    Floating,
}

/// The props of [`CallControls`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CallControlsProps {
    /// What screen readers call the controls.
    pub label: Prop<SharedString>,
    /// The words: mute, unmute, camera off, camera on, share the screen, stop sharing, leave, more, live. A button without its word is left out.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CallControlsVariant>,
    /// The side of a button: 36, 32 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`CallControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CallControlsEvent {
    /// The microphone was muted (`true`) or opened (`false`).
    #[args(on)]
    Mute(bool),
    /// The camera was turned off (`true`) or on (`false`).
    #[args(on)]
    Camera(bool),
    /// Sharing the screen started (`true`) or stopped (`false`).
    #[args(on)]
    Share(bool),
    /// The button that leaves was pressed.
    End,
    /// The button for more was pressed.
    More,
}

/// `seconds` as `m:ss`, or as `h:mm:ss` from an hour on.
fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// The glyphs of a switch, off and on, and the places of its words.
struct Toggle {
    glyphs: [IconGlyph; 2],
    words: [usize; 2],
    /// Whether being on is a thing to notice: what is off then is off for the others too.
    alarms: bool,
    event: fn(bool) -> CallControlsEvent,
}

/// The time runs while they show; a bar too narrow for one line sets it over the buttons.
#[component]
pub fn CallControls(props: CallControlsProps, cx: Scope<CallControlsEvent>) -> impl IntoElement {
    let floating = move || props.variant.get() == CallControlsVariant::Floating;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let elapsed = signal(0u64);
    set_interval(Duration::from_millis(motion::TICK as u64), move || elapsed.update(|s| *s += 1));
    let beat = animated_value(1.0);
    if !reduce_motion() {
        beat.keyframes([Keyframe::new(1.0), Keyframe::new(opacity::LOW), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
    }
    let side = move || touch_height(height(props.size.get()));
    let round = move |element: nsh_base::ButtonElement| state_transition(element).size(side).items_center().justify_center().rounded(radius::FULL).focus_visible(ringed);
    let (muted, dark, sharing) = (signal(false), signal(false), signal(false));
    let toggle = move |state: Signal<bool>, Toggle { glyphs, words, alarms, event }: Toggle| {
        // Without the word for being on it keeps the one for off: what was turned on can be turned off again.
        let name = move || Some(word(words[usize::from(state.get())])).filter(|w| says(w)).unwrap_or_else(|| word(words[0]));
        named(
            name,
            move || {
                round(nsh_base::button())
                    .accessibility_label(move || Some(name()))
                    .selected(move || state.get())
                    .on_press(move || {
                        let next = !state.get_untracked();
                        state.set(next);
                        cx.emit(event(next));
                    })
                    .bg(move || match (state.get(), alarms) {
                        (false, _) => color::secondary(),
                        (true, true) => color::destructive().opacity(opacity::TINT),
                        (true, false) => color::primary(),
                    })
                    .text_color(move || match (state.get(), alarms) {
                        (false, _) => color::secondary_foreground(),
                        (true, true) => color::destructive(),
                        (true, false) => color::primary_foreground(),
                    })
                    .hover(|s| s.opacity(opacity::HOVER))
                    .child(icon().glyph(move || glyphs[usize::from(state.get())]).size(Size::Small))
            },
        )
    };
    let more = move || {
        named(
            move || word(7),
            move || {
                round(nsh_base::button())
                    .accessibility_label(move || Some(word(7)))
                    .on_press(move || cx.emit(CallControlsEvent::More))
                    .text_color(color::foreground)
                    .hover(|s| s.bg(color::accent))
                    .child(icon().glyph(IconGlyph::More).size(Size::Small))
            },
        )
    };
    let end = move || {
        named(
            move || word(6),
            move || {
                let leave = nsh_base::button().accessibility_label(move || Some(word(6))).on_press(move || cx.emit(CallControlsEvent::End)).flex_row().items_center().justify_center().gap(space::S2).h(side).min_w(side).max_w(relative(1.0));
                face(leave, || ButtonVariant::Destructive)
                    .rounded(|| radius::FULL)
                    .px(move || if floating() { space::S0 } else { space::S4 })
                    .child(icon().glyph(IconGlyph::Hangup).size(Size::Small))
                    .child(when(move || !floating(), move || text(move || word(6)).number_of_lines(1).flex_shrink(1.0)))
            },
        )
    };
    let live = move || {
        view()
            .max_w(relative(1.0))
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(view().size(space::S2).flex_shrink_0().rounded(radius::FULL).bg(color::destructive).bind_opacity(&beat))
            .child(when(move || says(&word(8)), move || typeset(text(move || word(8)).number_of_lines(1), text::LABEL).flex_shrink(1.0).text_color(color::foreground)))
            .child(typeset(text(move || SharedString::from(clock(elapsed.get()))).number_of_lines(1), text::BODY).flex_shrink_0().tabular_nums().text_color(color::muted_foreground))
    };
    let (room, parts) = (signal(0.0_f32), signal([0.0_f32; 3]));
    let fold = move || {
        let need = parts.with(|p| p.iter().sum::<f32>()) + space::S3.0 * 2.0 + space::S4.0 * 2.0;
        room.get() > 0.0 && room.get() < need
    };
    let measure = move |i: usize| {
        move |b: &Bounds<Points>| {
            if !fold() {
                parts.update(|p| p[i] = b.size.width.0);
            }
        }
    };
    let buttons = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(toggle(muted, Toggle { glyphs: [IconGlyph::Mic, IconGlyph::MicOff], words: [0, 1], alarms: true, event: CallControlsEvent::Mute }))
            .child(toggle(dark, Toggle { glyphs: [IconGlyph::Camera, IconGlyph::CameraOff], words: [2, 3], alarms: true, event: CallControlsEvent::Camera }))
            .child(toggle(sharing, Toggle { glyphs: [IconGlyph::Screen, IconGlyph::Screen], words: [4, 5], alarms: false, event: CallControlsEvent::Share }))
            .child(more())
    };
    view().accessible(true).role(AccessibilityRole::Toolbar).label(props.label).child(dynamic(move || {
        if floating() {
            card(view()).flex_row().flex_wrap().items_center().justify_center().gap(space::S3).max_w(relative(1.0)).self_center().pl(space::S4).pr(space::S2).py(space::S2).rounded(|| radius::FULL).shadow(shadow::LG).child(live()).child(buttons()).child(end()).into_element()
        } else {
            card(view())
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S3)
                .w_full()
                .px(space::S4)
                .py(space::S3)
                .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
                .style_when(fold, |s| s.flex_wrap())
                .child(live().on_layout(measure(0)).style_when(fold, |s| s.w_full()))
                .child(buttons().on_layout(measure(1)))
                .child(view().max_w(relative(1.0)).on_layout(measure(2)).child(end()))
                .into_element()
        }
    }))
}