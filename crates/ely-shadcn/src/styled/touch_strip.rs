//! 0309 TouchStrip: a ribbon that takes the finger where it lands and follows its slide; cells light from the center for pitch bend or from the left for mod, pitch springs back to center on release unless held (reference image 2 LED rows, image 4 fader slots).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`TouchStrip`]; `cells` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TouchStripVariant {
    /// A row of lamp cells.
    #[default]
    Cells,
    /// An ink ribbon with a signal marker.
    Ribbon,
}

/// The props of [`TouchStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TouchStripProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The mode names: pitch bend, then mod.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The hold key's name, then the readout with `{value}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The position, in `0..=1`.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The mode: 0 pitch bend, 1 mod.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TouchStripVariant>,
}

/// What a [`TouchStrip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TouchStripEvent {
    /// The finger lifted, or a key moved it: the position it settled on.
    Change(f32),
    /// Another mode was chosen.
    #[args(index)]
    Mode(u32),
}

/// Lamp cells along the strip.
const CELLS: usize = 24;

/// A touch strip: the touch point moves natively; arrows nudge by 2%.
#[component]
pub fn TouchStrip(props: TouchStripProps, cx: Scope<TouchStripEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let long = signal(space::S9.0 * 4.0);
    let x = animated_value(0.0);
    let (at, mode, held, panned) = (signal(props.value.get_untracked()), signal(props.mode.get_untracked()), signal(false), signal(false));
    effect(move || at.set(props.value.get()));
    effect(move || mode.set(props.mode.get()));
    effect(move || x.set(at.get() * long.get()));
    let bend = move || mode.get() == 0;
    let settle = move |to: f32| {
        let len = long.get_untracked();
        let mut v = if len > 0.0 { (to / len).clamp(0.0, 1.0) } else { 0.0 };
        if mode.get_untracked() == 0 && !held.get_untracked() {
            v = 0.5;
        }
        at.set(v);
        animate(&x, v * len, motion::SLOW, motion::OUT);
        cx.emit(TouchStripEvent::Change(v));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, by) in [("right", 0.02), ("left", -0.02)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| {
                let v = (at.get_untracked() + by).clamp(0.0, 1.0);
                at.set(v);
                cx.emit(TouchStripEvent::Change(v));
            });
        }
    });
    let ribbon = move || props.variant.get() == TouchStripVariant::Ribbon;
    let cells = move || {
        let len = long.get();
        let step = len / CELLS as f32;
        let center = bend();
        view()
            .absolute()
            .inset(space::S1)
            .flex_row()
            .gap(stroke::HAIRLINE)
            .children((0..CELLS).map(|i| {
                let mid = (i as f32 + 0.5) * step;
                let lit = if center && mid < len / 2.0 { x.interpolate(&[mid, mid + step], &[1.0, 0.15]) } else { x.interpolate(&[mid - step, mid], &[0.15, 1.0]) };
                view().flex_1().h_full().bg(color::accent).bind_opacity(&lit)
            }))
            .style_when(ribbon, |s| s.hidden())
            .into_element()
    };
    let strip = view()
        .relative()
        .w_full()
        .h(touch_height(size::CONTROL_LARGE))
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ribbon() { color::inverse() } else { color::led_off() })
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| long.set(b.size.width.0))
        .hit_slop(move || touch_slop(nsh_core::Size::new(px(long.get()), touch_height(size::CONTROL_LARGE))))
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(0.0), max: Some(1.0), now: Some(at.get()), text: None, ..Default::default() }))
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .focus(|s| s.border_color(color::ring))
        .on_press_down(move |e: &PressEvent| {
            panned.set(false);
            x.set(e.position.x.0);
        })
        .on_press_up(move |e: &PressEvent| {
            if !panned.get_untracked() {
                settle(e.position.x.0);
            }
        })
        .pan_values(Some(&x), None)
        .on_pan_start(move |_: &PanEvent| panned.set(true))
        .on_pan_end(move |e: &PanEvent| settle(e.value_x.expect("a touch strip's pan binds its position")))
        .child(dynamic(cells))
        .child(view().absolute().top(space::S0).bottom(space::S0).left(move || px(long.get() / 2.0)).w(stroke::HAIRLINE).bg(color::foreground).style_when(move || !bend(), |s| s.hidden()))
        .child(dynamic(move || {
            let len = long.get();
            view()
                .absolute()
                .top(space::S0)
                .bottom(space::S0)
                .left(space::S0)
                .w(stroke::FOCUS)
                .bg(move || if ribbon() { color::signal() } else { color::foreground() })
                .bind_transform(TransformKind::TranslateX, &x.interpolate(&[0.0, len], &[0.0, len]))
                .into_element()
        }));
    let key = move |i: u32| {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(props.modes.with(|m| m.get(i as usize).cloned().unwrap_or_default())))
            .selected(move || mode.get() == i)
            .on_press(move || {
                mode.set(i);
                cx.emit(TouchStripEvent::Mode(i));
                if i == 0 && !held.get_untracked() {
                    settle(long.get_untracked() / 2.0);
                }
            })
            .h(touch_height(size::CONTROL_SMALL))
            .px(space::S2)
            .justify_center()
            .rounded(radius::MICRO)
            .bg(move || if mode.get() == i { color::foreground() } else { color::card() })
            .text_color(move || if mode.get() == i { color::background() } else { color::foreground() })
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(typeset(text(move || props.modes.with(|m| m.get(i as usize).cloned().unwrap_or_default())), text::MICRO).uppercase())
    };
    let hold = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(0)))
        .selected(held)
        .on_press(move || held.set(!held.get_untracked()))
        .flex_row()
        .items_center()
        .gap(space::S1)
        .h(touch_height(size::CONTROL_SMALL))
        .px(space::S2)
        .rounded(radius::MICRO)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().size(space::S1).bg(move || if held.get() { color::signal() } else { color::led_off() }))
        .child(typeset(text(move || word(0)), text::MICRO).uppercase().text_color(color::foreground));
    let shown = move || if bend() { format!("{:+.0}", at.get() * 200.0 - 100.0) } else { format!("{:.0}", at.get() * 100.0) };
    view()
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(key(0))
                .child(key(1))
                .child(view().flex_1())
                .child(typeset(text(move || word(1).replace("{value}", &shown())), text::READOUT).text_size(text::LABEL.size).line_height(text::LABEL.line_height).text_color(color::foreground))
                .child(hold),
        )
        .child(strip)
}
