//! 0302 EndlessEncoder: a dial without end stops that steps through a list, one item a click, and starts over past either end.

use nsh_core::{AccessibilityActionDef, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    behavior::dial::follow,
    motion::spring,
    styled::{
        knob::{cap, face, paint, pointer, spot},
        look::{named, nearest, says, told},
        text::typeset,
    },
    tokens::{color, motion, radius, space, text},
};

/// The look of an [`EndlessEncoder`]; `ring` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum EndlessEncoderVariant {
    /// A ring of lights around the cap, the one it points at lit.
    #[default]
    Ring,
    /// The cap alone.
    Bare,
}

/// The props of [`EndlessEncoder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EndlessEncoderProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The items it steps through.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The chosen item's index; the dial keeps what was turned to until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The line under the dial: `{value}` is the chosen item; empty shows none.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<EndlessEncoderVariant>,
    /// The cap: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`EndlessEncoder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EndlessEncoderEvent {
    /// A drag ended or a key stepped on another item: its index.
    #[args(index)]
    Change(u32),
}

/// The clicks of a full turn, each with its light.
const CLICKS: usize = 16;

/// The angle from one click to the next, in degrees.
const CLICK: f32 = 360.0 / CLICKS as f32;

/// The drag from one click to the next.
const DETENT: f32 = space::S4.0;

/// The width of the track that shows where in the list the chosen item is.
const TRACK: f32 = space::S12.0 * 2.0;

/// How strongly the light at click `i` shines while the dial stands at `turn`, 0 to 360 degrees: fully on its click, not at all from the next.
fn glow(turn: &nsh_core::element::AnimatedNode, i: usize) -> nsh_core::element::AnimatedNode {
    let at = i as f32 * CLICK;
    if i == 0 { turn.interpolate(&[0.0, CLICK, 360.0 - CLICK, 360.0], &[1.0, 0.0, 0.0, 1.0]) } else { turn.interpolate(&[at - CLICK, at, at + CLICK], &[0.0, 1.0, 0.0]) }
}

/// A drag up or down turns the cap; let go, it settles on the nearest click. The arrow keys step once.
#[component]
pub fn EndlessEncoder(props: EndlessEncoderProps, cx: Scope<EndlessEncoderEvent>) -> impl IntoElement {
    let travel = animated_value(0.0);
    let (rest, live) = (stored(0.0_f32), signal(None::<f32>));
    let at = linked_signal(move || props.value.get());
    let offered = told(props.items);
    let count = move || offered.with(Vec::len);
    let onward = move |clicks: i64| {
        let count = count().max(1) as i64;
        (offered.with(|o| nearest(o, at.get() as usize)) as i64 + clicks).rem_euclid(count) as usize
    };
    let clicks = move |to: f32| ((rest.get() - to) / DETENT).round() as i64;
    let shown = move || onward(live.get().map_or(0, clicks));
    let name = move |k: usize| offered.with(|o| o.get(k).and_then(|&i| props.items.with(|l| l.get(i).cloned()))).unwrap_or_default();
    let step = move |by: i64| {
        let next = onward(by);
        rest.replace(rest.get() - by as f32 * DETENT);
        spring(&travel, rest.get(), motion::SNAP);
        if by != 0 && count() > 0 {
            let item = offered.with(|o| o[next]) as u32;
            at.set(item);
            cx.emit(EndlessEncoderEvent::Change(item));
        }
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, by) in [("up", 1), ("right", 1), ("down", -1), ("left", -1)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| step(by));
        }
    });
    let turn = travel.mul(-CLICK / DETENT);
    let side = move || face(props.size.get());
    let whole = move || side() + space::S4 * 2.0;
    let lights = canvas(move || {
        if props.variant.get() == EndlessEncoderVariant::Bare {
            return Painter::new();
        }
        let (mid, r, round) = (whole().0 / 2.0, side().0 / 2.0 + space::S2_5.0, turn.modulo(360.0));
        let dot = |p: Painter, i: usize, size: Points| {
            let (x, y) = spot(mid, r, i as f32 * CLICK);
            p.begin_path().arc(x, y, size.0 / 2.0, 0.0, std::f32::consts::TAU).fill()
        };
        let p = (0..CLICKS).fold(Painter::new().fill_color(paint(color::input())), |p, i| dot(p, i, space::S1));
        (0..CLICKS).fold(p.fill_color(paint(color::primary())), |p, i| dot(p.global_alpha(&glow(&round, i)), i, space::S1_5))
    })
    .absolute()
    .inset(space::S0);
    let action = |name: &str| AccessibilityActionDef { name: name.into(), label: None };
    let dial = view()
        .group()
        .size(whole)
        .min_w(touch_min())
        .items_center()
        .justify_center()
        .rounded(radius::FULL)
        .cursor(Cursor::NsResize)
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { text: Some(name(onward(0)).to_string()).filter(|t| says(t)).map(Into::into), ..Default::default() }))
        .accessibility_actions(vec![action("increment"), action("decrement")])
        .on_accessibility_action(move |name: &str| match name {
            "increment" => step(1),
            "decrement" => step(-1),
            _ => {}
        })
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .pan_values(None, Some(&travel))
        .on_pan_start(move |_: &PanEvent| follow(travel, live, rest.get()))
        .on_pan_end(move |e: &PanEvent| {
            live.set(None);
            step(clicks(e.value_y.expect("an encoder's pan binds its travel")));
        })
        .child(lights)
        .child(cap(side, || false).child(pointer(&turn, || false)));
    let mark = move || if count() > 0 { (TRACK / count() as f32).max(space::S2.0) } else { 0.0 };
    let place = view().w(px(TRACK)).h(space::S1).rounded(radius::FULL).bg(color::muted).child(
        view()
            .h_full()
            .w(move || px(mark()))
            .rounded(radius::FULL)
            .bg(color::primary)
            .translate_x(move || px((TRACK - mark()) * shown() as f32 / count().saturating_sub(1).max(1) as f32))
            .transition_transform()
            .ease_spring(motion::SNAP),
    );
    let line = move || SharedString::from(props.readout.with(|r| r.replace("{value}", &name(shown()))));
    let readout = named(line, move || typeset(text(line).number_of_lines(1), text::LABEL).text_color(color::foreground));
    // Hugs the dial in a column without leaving the middle of a row.
    view().items_start().child(view().items_center().gap(space::S2).child(dial).child(readout).child(place))
}
