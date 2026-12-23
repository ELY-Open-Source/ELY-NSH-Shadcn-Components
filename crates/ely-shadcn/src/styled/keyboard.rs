//! 0333 Keyboard: a two-octave playable keyboard; a key sinks and lights while held, sustain keeps released notes lit, and an octave shift slides the keys in from its side (reference image 3 key strips, image 2 lamps).

use std::time::Duration;

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        piano_roll::note_name,
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Keyboard`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyboardVariant {
    /// Bone keys with ink sharps.
    #[default]
    Paper,
    /// Ink keys with accent light.
    Ink,
}

/// The props of [`Keyboard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyboardProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The octave of the lowest C, 0 to 8.
    #[prop(default = 4)]
    pub value: Prop<u32>,
    /// The octave readout with `{n}`, the octave down and up names, and the sustain legend.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyboardVariant>,
    /// The key height: 64, 96 or 128 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Keyboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyboardEvent {
    /// A key went down.
    #[args(pitch)]
    NoteOn(u32),
    /// A key came up, or sustain let it go.
    #[args(pitch)]
    NoteOff(u32),
    /// The octave keys moved the keyboard.
    #[args(octave)]
    Octave(u32),
    /// Sustain turned on or off.
    #[args(on)]
    Sustain(bool),
}

/// Semitones across the keys.
const SPAN: u32 = 24;
/// Computer keys mapped to semitones from the lowest C.
const TYPED: [&str; 13] = ["a", "w", "s", "e", "d", "f", "t", "g", "y", "h", "u", "j", "k"];

fn sharp(semitone: u32) -> bool {
    matches!(semitone % 12, 1 | 3 | 6 | 8 | 10)
}

/// The white key index left of a sharp, or of a white key itself.
fn white_index(semitone: u32) -> u32 {
    const WHITE: [u32; 12] = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6];
    semitone / 12 * 7 + WHITE[(semitone % 12) as usize]
}

/// A keyboard: a press plays a key until release; with focus, the keys A to K play the lowest octave.
#[component]
pub fn Keyboard(props: KeyboardProps, cx: Scope<KeyboardEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0,
        Size::Default => space::S9.0 * 1.5,
        Size::Large => space::S9.0 * 2.0,
    };
    let ink = move || props.variant.get() == KeyboardVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let octave = signal(props.value.get_untracked().min(8));
    effect(move || octave.set(props.value.get().min(8)));
    let (held, sustained, sustain, wide) = (signal(Vec::<u32>::new()), signal(Vec::<u32>::new()), signal(false), signal(0.0f32));
    let base = move || (octave.get() + 1) * 12;
    let down = move |pitch: u32| {
        held.update(|h| h.push(pitch));
        sustained.update(|s| s.retain(|&p| p != pitch));
        cx.emit(KeyboardEvent::NoteOn(pitch));
    };
    let up = move |pitch: u32| {
        held.update(|h| h.retain(|&p| p != pitch));
        if sustain.get_untracked() {
            sustained.update(|s| s.push(pitch));
        } else {
            cx.emit(KeyboardEvent::NoteOff(pitch));
        }
    };
    let pedal = move || {
        let on = !sustain.get_untracked();
        sustain.set(on);
        if !on {
            for pitch in sustained.get_untracked() {
                cx.emit(KeyboardEvent::NoteOff(pitch));
            }
            sustained.set(Vec::new());
        }
        cx.emit(KeyboardEvent::Sustain(on));
    };
    let slide = animated_value(0.0);
    let shift = move |by: i32| {
        let to = (octave.get_untracked() as i32 + by).clamp(0, 8) as u32;
        if to == octave.get_untracked() {
            return;
        }
        octave.set(to);
        if !reduce_motion() {
            slide.set(by as f32);
            animate(&slide, 0.0, motion::SLOW, motion::OUT);
        }
        cx.emit(KeyboardEvent::Octave(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        for (semitone, key) in TYPED.iter().enumerate() {
            on_key_with(key, keys.clone(), move |_| {
                let pitch = untracked(base) + semitone as u32;
                down(pitch);
                set_timeout(Duration::from_millis(motion::SLOW as u64), move || up(pitch));
            });
        }
        on_key_with("z", keys.clone(), move |_| shift(-1));
        on_key_with("x", keys.clone(), move |_| shift(1));
    });
    let whites = (0..SPAN).filter(|&s| !sharp(s)).count() as f32 + 1.0;
    let key = move |semitone: u32| {
        let pitch = move || base() + semitone;
        let lit = move || held.with(|h| h.contains(&pitch())) || sustained.with(|s| s.contains(&pitch()));
        let sink = animated_value(0.0);
        effect(move || animate(&sink, if lit() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        let black = sharp(semitone);
        let unit = move || wide.get() / whites;
        view()
            .role(AccessibilityRole::Button)
            .accessible(true)
            .label(move || SharedString::from(note_name(pitch())))
            .accessibility_state(move || AccessibilityState { selected: lit(), ..AccessibilityState::default() })
            .on_press_down(move |_: &PressEvent| down(pitch()))
            .on_press_up(move |_: &PressEvent| up(pitch()))
            .on_press(move |e: &PressEvent| {
                if e.clicks == 0 {
                    let at = pitch();
                    down(at);
                    set_timeout(Duration::from_millis(motion::SLOW as u64), move || up(at));
                }
            })
            .absolute()
            .top(space::S0)
            .left(move || px(if black { (white_index(semitone) as f32 + 1.0) * unit() - unit() * 0.3 } else { white_index(semitone) as f32 * unit() }))
            .w(move || px(if black { unit() * 0.6 } else { unit() - stroke::HAIRLINE.0 }))
            .h(move || px(if black { tall() * 0.6 } else { tall() }))
            .z_index(if black { 1 } else { 0 })
            .overflow_hidden()
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .bg(move || if black { color::foreground() } else if ink() { color::inverse() } else { color::card() })
            .bind_transform(TransformKind::TranslateY, &sink.interpolate(&[0.0, 1.0], &[0.0, stroke::BORDER.0]))
            .child(view().absolute().inset(space::S0).bg(move || if ink() { color::inverse_accent() } else { color::accent() }).bind_opacity(&sink))
            .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(space::S1).bg(move || if black { color::muted_foreground() } else { color::hatch() }).bind_opacity(&sink.interpolate(&[0.0, 1.0], &[1.0, 0.0])))
    };
    let bed = move || {
        view()
            .absolute()
            .inset(space::S0)
            .bind_transform(TransformKind::TranslateX, &slide.interpolate(&[-1.0, 1.0], &[-space::S6.0, space::S6.0]))
            .bind_opacity(&slide.interpolate(&[-1.0, 0.0, 1.0], &[0.0, 1.0, 0.0]))
            .children((0..=SPAN).map(key))
            .into_element()
    };
    let shift_key = move |by: i32, glyph: IconGlyph| {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(word(if by < 0 { 1 } else { 2 })))
            .on_press(move || shift(by))
            .items_center()
            .justify_center()
            .size(touch_height(size::CONTROL_SMALL))
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .text_color(color::foreground)
            .child(icon().glyph(glyph).size(Size::Small))
    };
    let hold = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(3)))
        .selected(sustain)
        .on_press(pedal)
        .flex_row()
        .items_center()
        .gap(space::S1)
        .px(space::S2)
        .h(touch_height(size::CONTROL_SMALL))
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().size(space::S2).rounded(radius::PILL).bg(move || if sustain.get() { color::signal() } else { color::led_off() }))
        .child(typeset(text(move || word(3)), text::MICRO).text_color(color::foreground));
    view()
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(shift_key(-1, IconGlyph::Minus))
                .child(typeset(text(move || word(0).replace("{n}", &octave.get().to_string())), text::LABEL).text_color(color::foreground))
                .child(shift_key(1, IconGlyph::Plus))
                .child(view().flex_1())
                .child(hold),
        )
        .child(
            state_transition(view())
                .role(AccessibilityRole::Group)
                .focusable(true)
                .label(props.label)
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .relative()
                .w_full()
                .h(move || px(tall()))
                .overflow_hidden()
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(color::foreground)
                .focus_visible(|s| s.border_color(color::ring))
                .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
                .child(dynamic(bed)),
        )
}
