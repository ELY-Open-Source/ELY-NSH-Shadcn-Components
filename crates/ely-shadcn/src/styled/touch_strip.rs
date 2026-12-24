//! 0309 TouchStrip: a ribbon that takes the finger where it lands and follows it, for pitch bend around its middle or modulation from its left.

use nsh_core::{AccessibilityActionDef, TransformKind, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min, touch_slop},
    behavior::dial::follow,
    motion::{spring, state_transition},
    styled::{
        button::{ButtonVariant, face, height},
        crossfader::{choice, choosable, mode},
        fader_bank::signed,
        icon::{IconGlyph, icon},
        look::{named, raised, ringed, says},
        text::{measure, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`TouchStrip`]; `cells` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TouchStripVariant {
    /// A row of bars that light up to the finger.
    #[default]
    Cells,
    /// A smooth ribbon, tinted up to the finger.
    Ribbon,
}

/// The props of [`TouchStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TouchStripProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The modes' names: pitch bend, then modulation; empty shows no choice.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The hold button's name (empty: no button), then the readout: `{value}` runs from -100 to 100 in pitch bend, from 0 to 100 in modulation.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The position, 0 to 1; the strip keeps what was touched until the app sets another.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The mode: 0 pitch bend, back to the middle when let go unless held; 1 modulation.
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
    /// Another mode was chosen: its index.
    #[args(index)]
    Mode(u32),
}

/// The modes there are.
const MODES: usize = 2;

/// The bars along the strip.
const BARS: usize = 48;

/// How far an arrow key moves the position.
const NUDGE: f32 = 0.02;

/// The middle of the strip, where pitch bend rests.
const MIDDLE: f32 = 0.5;

/// A small toggle that keeps a value when the finger lifts, shaded and outlined while on; nothing without a name.
pub(crate) fn hold(name: impl Fn() -> SharedString + 'static, held: Signal<bool>) -> impl IntoElement {
    let name = computed(name);
    // A button that goes takes its hold with it.
    effect(move || {
        if name.with(|n| !says(n)) {
            held.set(false);
        }
    });
    dynamic(move || {
        name.with(|n| says(n)).then(|| {
            let toggle = nsh_base::toggle()
                .pressed(held)
                .accessibility_label(move || Some(name.get()))
                .hit_slop(touch_slop(nsh_core::Size::new(size::TOUCH_MIN, height(Size::Small))))
                .min_w(touch_min())
                .on_change(move |next: &bool| held.set(*next))
                .flex_row()
                .items_center()
                .justify_center()
                .gap(space::S1_5)
                .h(height(Size::Small))
                .max_w(relative(1.0))
                .px(space::S2_5);
            face(toggle, || ButtonVariant::Outline)
                .style_when(move || held.get(), |s| s.bg(color::accent).border_color(color::primary))
                .child(icon().glyph(IconGlyph::Lock).size(Size::Small))
                .child(
                    typeset(text(name).number_of_lines(1), text::BODY)
                        .basis(move || px(name.with(|n| measure(n, text::LABEL))))
                        .flex_shrink(1.0)
                        .min_w(space::S0)
                        .style_when(move || held.get(), |s| s.font_weight(FontWeight(text::LABEL.weight))),
                )
        })
    })
}

/// A touch or a drag moves the position, the readout following; Left and Right nudge it by 2%.
#[component]
pub fn TouchStrip(props: TouchStripProps, cx: Scope<TouchStripEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let long = signal(0.0_f32);
    let at = linked_signal(move || props.value.get().max(0.0).min(1.0));
    let names = move || props.modes.with(|m| m.iter().take(MODES).cloned().collect::<Vec<_>>());
    let offered = computed(move || choosable(&names()));
    let mode = mode(props.mode, names, MODES);
    let bend = move || mode.get() == 0;
    let (held, panned, live) = (signal(false), stored(false), signal(None::<f32>));
    let x = animated_value(0.0);
    let last = stored(0.0_f32);
    effect(move || {
        let (to, long) = (at.get() * long.get(), long.get());
        if last.replace(long) == long { spring(&x, to, motion::SNAP) } else { x.set(to) }
    });
    let share = move |to: f32| if long.get() > 0.0 { (to / long.get()).max(0.0).min(1.0) } else { at.get() };
    let settle = move |to: f32| {
        let v = if bend() && !held.get() { MIDDLE } else { share(to) };
        live.set(None);
        at.set(v);
        spring(&x, v * long.get(), motion::GENTLE);
        cx.emit(TouchStripEvent::Change(v));
    };
    let nudge = move |by: f32| {
        let v = (at.get() + by).clamp(0.0, 1.0);
        at.set(v);
        cx.emit(TouchStripEvent::Change(v));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, by) in [("right", NUDGE), ("left", -NUDGE)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| nudge(by));
        }
    });
    let shown = move || {
        let v = live.get().map_or_else(|| at.get(), share);
        word(1).replace("{value}", &if bend() { signed(v * 200.0 - 100.0, 0) } else { format!("{:.0}", v * 100.0) })
    };
    let bars = move |long: f32, bend: bool| {
        let step = long / BARS as f32;
        view().absolute().inset(space::S0).flex_row().items_center().children((0..BARS).map(move |i| {
            let mid = (i as f32 + 0.5) * step;
            let lit = if bend && mid < long * MIDDLE { x.interpolate(&[mid, mid + step], &[1.0, 0.0]) } else { x.interpolate(&[mid - step, mid], &[0.0, 1.0]) };
            let bar = || view().w(stroke::LINE).h(space::S4).rounded(radius::FULL);
            view().flex_1().items_center().child(bar().bg(color::input).child(bar().absolute().inset(space::S0).bg(color::primary).bind_opacity(&lit)))
        }))
    };
    let tint = move |long: f32, bend: bool| {
        let fill = |from: f32, to: f32| view().absolute().top(space::S0).bottom(space::S0).left(relative(from)).w(relative(to - from)).bg(|| color::primary().opacity(opacity::TINT));
        let middle = long * MIDDLE;
        let ground = view().absolute().inset(space::S0);
        if bend {
            ground
                .child(fill(0.0, MIDDLE).origin_right().bind_transform(TransformKind::ScaleX, &x.interpolate(&[0.0, middle], &[1.0, 0.0])))
                .child(fill(MIDDLE, 1.0).origin_left().bind_transform(TransformKind::ScaleX, &x.interpolate(&[middle, long], &[0.0, 1.0])))
        } else {
            ground.child(fill(0.0, 1.0).origin_left().bind_transform(TransformKind::ScaleX, &x.interpolate(&[0.0, long], &[0.0, 1.0])))
        }
    };
    let inside = dynamic(move || {
        let (long, bend) = (long.get().max(1.0), bend());
        let ground = if props.variant.get() == TouchStripVariant::Ribbon { tint(long, bend) } else { bars(long, bend) };
        let middle = bend.then(|| view().absolute().top(space::S1).bottom(space::S1).left(relative(MIDDLE)).w(stroke::BORDER).bg(color::muted_foreground));
        let finger = view()
            .absolute()
            .top(space::S1)
            .bottom(space::S1)
            .left(-space::S0_5)
            .w(space::S1)
            .rounded(radius::FULL)
            .bg(color::primary)
            .bind_transform(TransformKind::TranslateX, &x.interpolate(&[0.0, long], &[space::S1.0, long - space::S1.0]));
        view().absolute().inset(space::S0).child(ground).child(middle).child(finger)
    });
    let action = |name: &str| AccessibilityActionDef { name: name.into(), label: None };
    let strip = state_transition(view())
        .h(touch_height(size::CONTROL_LARGE))
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::input)
        .bg(raised)
        .shadow(shadow::XS)
        .overflow_hidden()
        .cursor(Cursor::EwResize)
        .on_layout(move |b: &Bounds<Points>| long.set((b.size.width - stroke::BORDER * 2.0).0))
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(0.0), max: Some(1.0), now: Some(at.get()), text: Some(shown()).filter(|t| says(t)).map(Into::into), ..Default::default() }))
        .accessibility_actions(vec![action("increment"), action("decrement")])
        .on_accessibility_action(move |name: &str| match name {
            "increment" => nudge(NUDGE),
            "decrement" => nudge(-NUDGE),
            _ => {}
        })
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .focus_visible(ringed)
        .on_press_down(move |e: &PressEvent| {
            panned.replace(false);
            x.set(e.position.x.0);
            follow(x, live, e.position.x.0);
        })
        .on_press_up(move |e: &PressEvent| {
            if !panned.get() {
                settle(e.position.x.0);
            }
        })
        .pan_values(Some(&x), None)
        .on_pan_start(move |_: &PanEvent| {
            panned.replace(true);
        })
        .on_pan_end(move |e: &PanEvent| settle(e.value_x.expect("a touch strip's pan binds its position")))
        .child(inside);
    let pick = move |i: usize| {
        mode.set(i as u32);
        cx.emit(TouchStripEvent::Mode(i as u32));
        if i == 0 && !held.get() {
            settle(long.get() * MIDDLE);
        }
    };
    let modes = choice(move || props.label.get(), names, move || mode.get() as usize, pick);
    let readout = named(move || word(1), move || typeset(text(move || SharedString::from(shown())).number_of_lines(1), text::LABEL).max_w(relative(1.0)).tabular_nums().text_color(color::foreground));
    let head = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(space::S2)
        .style_when(move || !offered.get() && word(0).is_empty() && word(1).is_empty(), |s| s.hidden())
        .child(modes)
        .child(view().max_w(relative(1.0)).flex_row().flex_wrap().items_center().gap(space::S3).child(readout).child(hold(move || word(0), held)));
    view().w_full().gap(space::S3).child(head).child(strip)
}
