//! 0333 Keyboard: piano keys to play, two octaves wide or one where there is little room, with buttons to move an octave and to sustain.

use std::time::Duration;

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::{animate, state_transition},
    styled::{
        icon::IconGlyph,
        icon_button::icon_button,
        look::{named, ringed, says},
        piano_roll::{SHARP, note_name, sharp},
        qr_code::{dark, light},
        text::{fill, typeset},
        toggle_button::{ToggleButtonVariant, toggle_button},
    },
    tokens::{color, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`Keyboard`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KeyboardVariant {
    /// Plain keys.
    #[default]
    Default,
    /// Each natural key with its note's name.
    Named,
}

/// The props of [`Keyboard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyboardProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The octave of the lowest C, 0 to 8.
    #[prop(default = 4)]
    pub value: Prop<u32>,
    /// The octave readout with `{n}`, the names of the buttons an octave down and up, and the sustain button's.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KeyboardVariant>,
    /// The length of the keys: 64, 96 or 128 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Keyboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KeyboardEvent {
    /// A key went down.
    #[args(pitch)]
    NoteOn(u32),
    /// The last key held at a pitch came up, or sustain let it go; each key down says `NoteOn`.
    #[args(pitch)]
    NoteOff(u32),
    /// The octave buttons moved the keyboard.
    #[args(octave)]
    Octave(u32),
    /// Sustain turned on or off.
    #[args(on)]
    Sustain(bool),
}

/// Semitones in an octave.
const OCTAVE: u32 = 12;

/// The highest octave of the lowest C.
const TOP: u32 = 8;

/// Computer keys mapped to semitones from the lowest C.
const TYPED: [&str; 13] = ["a", "w", "s", "e", "d", "f", "t", "g", "y", "h", "u", "j", "k"];

/// The natural key left of a sharp, or a natural key itself, counted from the lowest C.
fn natural(semitone: u32) -> u32 {
    const AT: [u32; OCTAVE as usize] = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6];
    semitone / OCTAVE * 7 + AT[(semitone % OCTAVE) as usize]
}

/// The color of a key that sounds, the same in both modes, as the keys are.
pub(crate) fn sounding() -> AdaptiveColor {
    let tone = color::chart_1().light;
    AdaptiveColor { light: tone, dark: tone }
}

/// A key sounds from press to release, or as long as sustain holds it; with the focus, the keys A to K play the lowest octave, Z and X move it.
#[component]
pub fn Keyboard(props: KeyboardProps, cx: Scope<KeyboardEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S16,
        Size::Default => space::S16 * 1.5,
        Size::Large => space::S16 * 2.0,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let octave = signal(props.value.get_untracked().min(TOP));
    effect(move || octave.set(props.value.get().min(TOP)));
    let (held, sustained, sustain, wide) = (signal(Vec::<u32>::new()), signal(Vec::<u32>::new()), signal(false), signal(0.0f32));
    let base = move || (octave.get() + 1) * OCTAVE;
    let down = move |pitch: u32| {
        held.update(|h| h.push(pitch));
        sustained.update(|s| s.retain(|&p| p != pitch));
        cx.emit(KeyboardEvent::NoteOn(pitch));
    };
    let up = move |pitch: u32| {
        held.update(|h| _ = h.iter().position(|&p| p == pitch).map(|at| h.swap_remove(at)));
        if held.with_untracked(|h| h.contains(&pitch)) {
            return;
        }
        if sustain.get_untracked() {
            sustained.update(|s| s.push(pitch));
        } else {
            cx.emit(KeyboardEvent::NoteOff(pitch));
        }
    };
    // The component's, not the caller's: a note ends though the focus or the key that started it is gone.
    let owner = Owner::current();
    let strike = move |pitch: u32| {
        down(pitch);
        owner.run(|| set_timeout(Duration::from_millis(motion::SLOW as u64), move || up(pitch)));
    };
    let pedal = move |on: bool| {
        sustain.set(on);
        if !on {
            for pitch in sustained.get_untracked() {
                cx.emit(KeyboardEvent::NoteOff(pitch));
            }
            sustained.set(Vec::new());
        }
        cx.emit(KeyboardEvent::Sustain(on));
    };
    // Without its button nothing could let go of what it holds.
    effect(move || {
        if word(3).is_empty() && sustain.get_untracked() {
            untracked(move || pedal(false));
        }
    });
    let slide = animated_value(0.0);
    let shift = move |by: i32| {
        let to = (octave.get_untracked() as i32 + by).clamp(0, TOP as i32) as u32;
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
            on_key_with(key, keys, move |_| strike(untracked(base) + semitone as u32));
        }
        on_key_with("z", keys, move |_| shift(-1));
        on_key_with("x", keys, move |_| shift(1));
    });
    // The naturals of two octaves up to the C above them, if each is as wide as a finger; else those of one.
    let naturals = |span: u32| (natural(span) + 1) as f32;
    let fits = computed(move || if wide.get() < touch_min().0 * naturals(OCTAVE * 2) { OCTAVE } else { OCTAVE * 2 });
    let span = signal(OCTAVE);
    // Other keys only once none is held: a key that goes takes the release of its note with it.
    effect(move || {
        let fits = fits.get();
        if held.with(Vec::is_empty) && span.get_untracked() != fits {
            span.set(fits);
        }
    });
    let key = move |semitone: u32| {
        let pitch = move || base() + semitone;
        let lit = move || held.with(|h| h.contains(&pitch())) || sustained.with(|s| s.contains(&pitch()));
        let pressed = signal(None::<u32>);
        let sink = animated_value(0.0);
        effect(move || animate(&sink, if lit() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        let black = sharp(semitone);
        let unit = move || wide.get() / naturals(span.get());
        let across = move || if black { unit() * SHARP } else { unit() - stroke::BORDER.0 };
        let along = move || if black { (tall().0 * SHARP).max(touch_min().0) } else { tall().0 };
        let label = move || {
            let on = !black && props.variant.get() == KeyboardVariant::Named;
            on.then(|| typeset(text(move || SharedString::from(note_name(pitch()))).number_of_lines(1), text::CAPTION).absolute().left(space::S0).right(space::S0).bottom(space::S2).text_center().text_color(move || if lit() { light() } else { dark() }))
        };
        view()
            .role(AccessibilityRole::Button)
            .accessible(true)
            .label(move || SharedString::from(note_name(pitch())))
            .accessibility_state(move || AccessibilityState { selected: lit(), ..AccessibilityState::default() })
            .on_press_down(move |_: &PressEvent| {
                pressed.set(Some(pitch()));
                down(pitch());
            })
            .on_press_up(move |_: &PressEvent| {
                if let Some(at) = pressed.get_untracked() {
                    pressed.set(None);
                    up(at);
                }
            })
            .on_press(move |e: &PressEvent| {
                if e.clicks == 0 {
                    strike(pitch());
                }
            })
            .hit_slop(move || {
                let slop = touch_slop(nsh_core::Size::new(px(across().floor()), px(along().floor())));
                let both = slop.left + slop.right;
                // The keys at the ends grow inward, as past them may be no screen.
                match semitone {
                    0 => EdgeInsets { left: space::S0, right: both, ..slop },
                    last if last == span.get() => EdgeInsets { left: both, right: space::S0, ..slop },
                    _ => slop,
                }
            })
            .absolute()
            .top(space::S0)
            .left(move || px((natural(semitone) as f32 + if black { 1.0 - SHARP / 2.0 } else { 0.0 }) * unit()))
            .w(move || px(across()))
            .h(move || px(along()))
            .z_index(if black { 1 } else { 0 })
            .overflow_hidden()
            .rounded_b(if black { radius::CHECK } else { radius::SM })
            .bg(if black { dark } else { light })
            .when(black, |v| v.shadow(shadow::MD))
            .bind_transform(TransformKind::TranslateY, &sink.interpolate(&[0.0, 1.0], &[0.0, stroke::LINE.0]))
            .child(view().absolute().inset(space::S0).bg(sounding).bind_opacity(&sink))
            .child(dynamic(label))
    };
    let bed = move || {
        view()
            .absolute()
            .inset(space::S0)
            .bind_transform(TransformKind::TranslateX, &slide.interpolate(&[-1.0, 1.0], &[-space::S8.0, space::S8.0]))
            .bind_opacity(&slide.interpolate(&[-1.0, 0.0, 1.0], &[0.0, 1.0, 0.0]))
            .children((0..=span.get()).map(key))
            .into_element()
    };
    let mover = move |by: i32, glyph: IconGlyph| {
        let end = if by < 0 { 0 } else { TOP };
        let name = move || word(if by < 0 { 1 } else { 2 });
        named(name, move || icon_button().glyph(glyph).label(name).size(Size::Small).disabled(move || octave.get() == end).on_press(move || shift(by)))
    };
    let reading = move || fill(&word(0), &[("n", &octave.get().to_string())]);
    let readout = named(reading, move || typeset(text(reading).number_of_lines(1), text::LABEL).flex_shrink(1.0).tabular_nums().text_color(color::foreground));
    let hold = move || toggle_button().label(move || word(3)).pressed(move || sustain.get()).variant(ToggleButtonVariant::Outline).size(Size::Small).on_change(move |on: &bool| pedal(*on));
    let head = view().flex_row().flex_wrap().items_center().gap(space::S3).child(view().flex_row().flex_grow(1.0).flex_shrink(1.0).items_center().gap(space::S3).child(mover(-1, IconGlyph::Minus)).child(readout).child(mover(1, IconGlyph::Plus))).child(named(move || word(3), hold));
    let keys = state_transition(view())
        .role(AccessibilityRole::Group)
        .focusable(true)
        .label(props.label)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .relative()
        .w_full()
        .h(move || tall() + stroke::BORDER * 2.0)
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::border)
        .shadow(shadow::XS)
        .focus_visible(ringed)
        .on_layout(move |b: &Bounds<Points>| wide.set((b.size.width - stroke::BORDER).0))
        .child(dynamic(bed));
    view().w_full().gap(space::S3).child(head).child(keys)
}
