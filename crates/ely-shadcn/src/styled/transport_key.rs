//! 0315 TransportKey: the hardware transport row, rewind, stop, play/pause, forward, record and loop keys; play lights while running, an armed record lamp blinks and loop latches (reference image 2 PLAY/REC keys, image 4 transport keys).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`TransportKey`]; `keys` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TransportKeyVariant {
    /// Separate framed keys with legends under each.
    #[default]
    Keys,
    /// One framed strip split by rules, no legends.
    Strip,
}

/// The props of [`TransportKey`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TransportKeyProps {
    /// Play, pause, stop, record, rewind, forward, loop, then what screen readers say for an armed record key.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether the transport is running.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TransportKeyVariant>,
    /// The key height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TransportKey`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransportKeyEvent {
    /// Play was pressed while stopped.
    Play,
    /// Pause was pressed while running.
    Pause,
    /// Stop was pressed.
    Stop,
    /// Record was armed or disarmed.
    #[args(on)]
    Record(bool),
    /// Rewind was pressed.
    Rewind,
    /// Forward was pressed.
    Forward,
    /// Loop was latched or released.
    #[args(on)]
    Loop(bool),
}

/// Transport keys: with a key focused, P plays or pauses, R arms record and L latches loop.
#[component]
pub fn TransportKey(props: TransportKeyProps, cx: Scope<TransportKeyEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let running = signal(props.playing.get_untracked());
    effect(move || running.set(props.playing.get()));
    let (armed, looping) = (signal(false), signal(false));
    let blink = animated_value(1.0);
    effect(move || {
        if armed.get() && !reduce_motion() {
            blink.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, 0.15), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            blink.set(1.0);
        }
    });
    let toggle_play = move || {
        let on = !running.get_untracked();
        running.set(on);
        cx.emit(if on { TransportKeyEvent::Play } else { TransportKeyEvent::Pause });
    };
    let arm = move || {
        armed.set(!armed.get_untracked());
        cx.emit(TransportKeyEvent::Record(armed.get_untracked()));
    };
    let latch = move || {
        looping.set(!looping.get_untracked());
        cx.emit(TransportKeyEvent::Loop(looping.get_untracked()));
    };
    let focused = signal(0_u32);
    effect(move || {
        if focused.get() == 0 {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("p", keys.clone(), move |_| toggle_play());
        on_key_with("r", keys.clone(), move |_| arm());
        on_key_with("l", keys.clone(), move |_| latch());
    });
    let strip = move || props.variant.get() == TransportKeyVariant::Strip;
    let tall = move || match props.size.get() {
        Size::Small => size::CONTROL,
        Size::Default => size::CONTROL_LARGE,
        Size::Large => space::S8,
    };
    let rule = move || view().w(stroke::BORDER).self_stretch().bg(color::foreground).style_when(move || !strip(), |s| s.hidden());
    let record = view()
        .relative()
        .child(key(|| IconGlyph::Record, move || if armed.get() { word(7) } else { word(3) }, move || armed.get(), arm, strip, tall, focused))
        .child(view().absolute().top(space::S1).right(space::S1).size(space::S1).rounded(radius::PILL).bg(move || if armed.get() { color::destructive() } else { color::led_off() }).bind_opacity(&blink));
    let lamp = view().absolute().top(space::S1).right(space::S1).size(space::S1).rounded(radius::PILL).bg(move || if looping.get() { color::signal() } else { color::led_off() });
    view()
        .flex_row()
        .flex_wrap()
        .items_start()
        .gap(move || if strip() { space::S0 } else { space::S2 })
        .border(move || if strip() { stroke::BORDER } else { space::S0 })
        .border_color(color::foreground)
        .rounded(move || if strip() { radius::MICRO } else { radius::NONE })
        .self_start()
        .overflow_hidden()
        .child(key(|| IconGlyph::Previous, move || word(4), || false, move || cx.emit(TransportKeyEvent::Rewind), strip, tall, focused))
        .child(rule())
        .child(key(
            || IconGlyph::Stop,
            move || word(2),
            || false,
            move || {
                running.set(false);
                cx.emit(TransportKeyEvent::Stop);
            },
            strip,
            tall,
            focused,
        ))
        .child(rule())
        .child(key(move || if running.get() { IconGlyph::Pause } else { IconGlyph::Play }, move || if running.get() { word(1) } else { word(0) }, move || running.get(), toggle_play, strip, tall, focused))
        .child(rule())
        .child(key(|| IconGlyph::Next, move || word(5), || false, move || cx.emit(TransportKeyEvent::Forward), strip, tall, focused))
        .child(rule())
        .child(record)
        .child(rule())
        .child(view().relative().child(key(|| IconGlyph::Loop, move || word(6), move || looping.get(), latch, strip, tall, focused)).child(lamp))
}

#[allow(clippy::too_many_arguments)]
fn key(
    glyph: impl Fn() -> IconGlyph + Copy + 'static,
    name: impl Fn() -> SharedString + Copy + 'static,
    lit: impl Fn() -> bool + Copy + 'static,
    press: impl Fn() + Copy + 'static,
    strip: impl Fn() -> bool + Copy + 'static,
    tall: impl Fn() -> Points + Copy + 'static,
    focused: Signal<u32>,
) -> View {
    let dip = animated_value(1.0);
    let body = state_transition(view())
        .role(AccessibilityRole::Button)
        .focusable(true)
        .on_focus(move || focused.set(focused.get_untracked() + 1))
        .on_blur(move || focused.set(focused.get_untracked().saturating_sub(1)))
        .label(name)
        .accessibility_state(move || AccessibilityState { selected: lit(), ..AccessibilityState::default() })
        .on_press(move || {
            if !reduce_motion() {
                dip.keyframes([Keyframe::new(1.0), Keyframe::new(0.94), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
            press();
        })
        .relative()
        .items_center()
        .justify_center()
        .min_w(move || tall() + space::S3)
        .h(move || touch_height(tall()))
        .rounded(move || if strip() { radius::NONE } else { radius::MICRO })
        .border(move || if strip() { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .bg(move || if lit() { color::foreground() } else { color::card() })
        .text_color(move || if lit() { color::background() } else { color::foreground() })
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .bind_transform(TransformKind::Scale, &dip)
        .child(icon().glyph(glyph).size(Size::Default));
    view()
        .items_center()
        .gap(space::S1)
        .child(body)
        .child(typeset(text(name), text::MICRO).uppercase().text_color(color::muted_foreground).style_when(strip, |s| s.hidden()))
}
