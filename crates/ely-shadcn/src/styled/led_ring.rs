//! 0323 LedRing: a value in a ring of lights around its reading, as one light, a filling arc or an arc spreading from the top.

use nsh_core::{element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    motion::{animate, state_transition},
    styled::{
        knob::{SWING, spot},
        look::ringed,
        text::{resized, typeset},
    },
    tokens::{TypeStyle, color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of an [`LedRing`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LedRingVariant {
    /// A middle in the card color.
    #[default]
    Default,
    /// A middle in the primary color.
    Filled,
}

/// The props of [`LedRing`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LedRingProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the three modes: single, fill, spread; the chosen one stands under the reading, except in the small size.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The value, 0 to 1; the ring keeps what the arrow keys chose until the app sets another.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The mode: 0 one light at the value, 1 all lights up to it, 2 the lights spread from the top as far as it says.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The reading: `{value}` is the value in percent.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LedRingVariant>,
    /// The ring: 64, 96 or 128 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`LedRing`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LedRingEvent {
    /// An arrow key moved the value by a light: the value.
    #[args(value)]
    Change(f32),
    /// A press went on to the next mode: its index.
    #[args(index)]
    Mode(u32),
}

/// The lights of the ring.
const LIGHTS: usize = 15;

/// The modes there are.
const MODES: u32 = 3;

/// The side of a light, and the room between the ring and its middle.
const LIGHT: Points = space::S1_5;
const GAP: Points = space::S1;

/// The side of the ring at `size`.
fn ring(size: Size) -> Points {
    match size {
        Size::Small => space::S16,
        Size::Default => space::S16 + space::S8,
        Size::Large => space::S16 * 2.0,
    }
}

/// The type of the reading at `size`.
fn figure(size: Size) -> TypeStyle {
    match size {
        Size::Small => TypeStyle { weight: text::LABEL.weight, ..text::CAPTION },
        Size::Default => text::TITLE,
        Size::Large => text::STAT,
    }
}

/// The values over which light `i` comes on in `mode`, and how strongly it shines at each.
fn shine(mode: u32, i: usize) -> (Vec<f32>, Vec<f32>) {
    let last = (LIGHTS - 1) as f32;
    let (step, at) = (1.0 / last, i as f32 / last);
    match mode {
        0 => (vec![at - step, at, at + step], vec![0.0, 1.0, 0.0]),
        1 => (vec![at - step, at], vec![0.0, 1.0]),
        _ => {
            let reach = (at * 2.0 - 1.0).abs();
            (vec![reach - step * 2.0, reach], vec![0.0, 1.0])
        }
    }
}

/// A press goes on to the next mode; the arrow keys move the value by one light.
#[component]
pub fn LedRing(props: LedRingProps, cx: Scope<LedRingEvent>) -> impl IntoElement {
    let size = props.size;
    let filled = move || props.variant.get() == LedRingVariant::Filled;
    let at = linked_signal(move || props.value.get().max(0.0).min(1.0));
    let mode = linked_signal(move || props.mode.get() % MODES);
    let level = animated_value(at.get_untracked());
    effect(move || animate(&level, at.get(), motion::SLOW, motion::OUT));
    let nudge = move |by: f32| {
        let last = (LIGHTS - 1) as f32;
        let to = ((at.get() * last).round() + by).clamp(0.0, last) / last;
        at.set(to);
        cx.emit(LedRingEvent::Change(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, by) in [("up", 1.0), ("right", 1.0), ("down", -1.0), ("left", -1.0)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| nudge(by));
        }
    });
    let name = move || props.modes.with(|m| m.get(mode.get() as usize).cloned().unwrap_or_default());
    let reading = move || SharedString::from(props.readout.with(|r| r.replace("{value}", &format!("{:.0}", at.get() * 100.0))));
    let lights = dynamic(move || {
        let (whole, mode) = (ring(size.get()).0, mode.get());
        let light = move |i: usize| {
            let (x, y) = spot(whole / 2.0, (whole - LIGHT.0) / 2.0, SWING * (2.0 * i as f32 / (LIGHTS - 1) as f32 - 1.0));
            let (values, strengths) = shine(mode, i);
            let dot = |side: Points| view().absolute().left(px(x) - side / 2.0).top(px(y) - side / 2.0).size(side).rounded(radius::FULL);
            [dot(space::S1).bg(color::input), dot(LIGHT).bg(color::primary).bind_opacity(&level.interpolate(&values, &strengths))]
        };
        (0..LIGHTS).flat_map(light).collect::<Vec<_>>()
    });
    let words = dynamic(move || {
        (size.get() != Size::Small && !name().is_empty()).then(|| {
            typeset(text(name).number_of_lines(1), text::CAPTION).text_color(move || if filled() { color::primary_foreground().opacity(opacity::HOVER) } else { color::muted_foreground() })
        })
    });
    let middle = view()
        .size(move || ring(size.get()) - (LIGHT + GAP) * 2.0)
        .items_center()
        .justify_center()
        .rounded(radius::FULL)
        .border(stroke::BORDER)
        .border_color(move || if filled() { color::primary() } else { color::border() })
        .bg(move || if filled() { color::primary() } else { color::card() })
        .shadow(shadow::SM)
        .group_hover(move |s| s.bg(move || if filled() { color::primary().opacity(opacity::HOVER) } else { color::accent() }))
        .group_focus_visible(ringed)
        .child(resized(text(reading).number_of_lines(1), move || figure(size.get())).tabular_nums().text_color(move || if filled() { color::primary_foreground() } else { color::card_foreground() }))
        .child(words);
    view()
        .group()
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(move || {
            let parts = [props.label.get(), name(), reading()];
            SharedString::from(parts.iter().filter(|p| !p.is_empty()).map(|p| p.as_ref()).collect::<Vec<&str>>().join(" "))
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || {
            mode.set((mode.get() + 1) % MODES);
            cx.emit(LedRingEvent::Mode(mode.get()));
        })
        .cursor(Cursor::Pointer)
        .size(move || ring(size.get()))
        .min_w(crate::adaptive::touch_min())
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(radius::FULL)
        .child(lights)
        .child(state_transition(middle))
}
