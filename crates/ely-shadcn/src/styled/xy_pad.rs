//! 0310 XYPad: a square field for two values at once, a puck that jumps under the finger and springs back to the middle unless held.

use nsh_core::{TransformKind, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    behavior::dial::follow,
    motion::{spring, state_transition},
    styled::{
        knob::paint,
        look::{either, named, ringed, says},
        text::{fill, typeset},
        touch_strip::hold,
    },
    tokens::{color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of an [`XYPad`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum XYPadVariant {
    /// A field in the card color.
    #[default]
    Default,
    /// A field in the primary color.
    Filled,
}

/// The props of [`XYPad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct XYPadProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the X and the Y axis, the line under the field with `{x}` and `{y}`, then the hold button's name (empty: no button).
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The position, X then Y, each 0 to 1, Y rising upwards; a missing one is 0.5. The pad keeps what was touched until the app sets another.
    #[prop(default)]
    pub value: Prop<Vec<f32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<XYPadVariant>,
    /// The field: 128, 192 or 256 pt square.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What an [`XYPad`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum XYPadEvent {
    /// The finger lifted, or a key moved the puck: the position it settled on.
    #[args(x, y)]
    Change(f32, f32),
}

/// The even parts the grid divides each axis into.
const PARTS: usize = 4;

/// How far an arrow key moves the puck.
const NUDGE: f32 = 0.05;

/// The middle of an axis, where the puck rests.
const MIDDLE: f32 = 0.5;

/// The side of the puck.
const PUCK: Points = space::S5;

/// The side of the field at `size`.
fn field(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 2.0,
        Size::Default => space::S16 * 3.0,
        Size::Large => space::S16 * 4.0,
    }
}

/// A touch or a drag moves the puck, the readout following; the arrow keys nudge it by 5%.
#[component]
pub fn XYPad(props: XYPadProps, cx: Scope<XYPadEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    // The field inside its border.
    let side = move || (field(props.size.get()) - stroke::BORDER * 2.0).0;
    let at = linked_signal(move || {
        let axis = |i: usize| props.value.with(|v| v.get(i).copied()).unwrap_or(MIDDLE).max(0.0).min(1.0);
        (axis(0), axis(1))
    });
    let (x, y) = (animated_value(0.0), animated_value(0.0));
    let last = stored(0.0_f32);
    effect(move || {
        let ((to_x, to_y), side) = (at.get(), side());
        let same = last.replace(side) == side;
        for (axis, to) in [(&x, to_x * side), (&y, (1.0 - to_y) * side)] {
            if same { spring(axis, to, motion::SNAP) } else { axis.set(to) }
        }
    });
    let (held, panned) = (signal(false), stored(false));
    let (live_x, live_y) = (signal(None::<f32>), signal(None::<f32>));
    let share = move |to: f32| (to / side()).max(0.0).min(1.0);
    let settle = move |to_x: f32, to_y: f32| {
        let v = if held.get() { (share(to_x), 1.0 - share(to_y)) } else { (MIDDLE, MIDDLE) };
        live_x.set(None);
        live_y.set(None);
        at.set(v);
        spring(&x, v.0 * side(), motion::GENTLE);
        spring(&y, (1.0 - v.1) * side(), motion::GENTLE);
        cx.emit(XYPadEvent::Change(v.0, v.1));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, by_x, by_y) in [("right", NUDGE, 0.0), ("left", -NUDGE, 0.0), ("up", 0.0, NUDGE), ("down", 0.0, -NUDGE)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| {
                let v = ((at.get().0 + by_x).clamp(0.0, 1.0), (at.get().1 + by_y).clamp(0.0, 1.0));
                at.set(v);
                cx.emit(XYPadEvent::Change(v.0, v.1));
            });
        }
    });
    let filled = move || props.variant.get() == XYPadVariant::Filled;
    let (tone, ground) = (move || if filled() { color::primary_foreground() } else { color::primary() }, move || if filled() { color::primary() } else { color::card() });
    let grid = canvas(move || {
        let (side, line) = (side(), if filled() { tone().opacity(opacity::ERROR_RING) } else { color::border() });
        (1..PARTS).fold(Painter::new().stroke_color(paint(line)).line_width(stroke::BORDER.0), |p, i| {
            let at = side * i as f32 / PARTS as f32;
            p.begin_path().move_to(at, 0.0).line_to(at, side).move_to(0.0, at).line_to(side, at).stroke()
        })
    });
    let marks = dynamic(move || {
        let side = side();
        let within = |v: AnimatedValue, shift: f32| v.interpolate(&[0.0, side], &[-shift, side - shift]);
        let hair = || view().absolute().top(space::S0).left(space::S0).bg(move || tone().opacity(opacity::RING));
        let puck = view()
            .absolute()
            .top(space::S0)
            .left(space::S0)
            .size(PUCK)
            .rounded(radius::FULL)
            .border(stroke::RING)
            .border_color(ground)
            .bg(tone)
            .shadow(shadow::MD)
            .bind_translate_x(&within(x, PUCK.0 / 2.0))
            .bind_translate_y(&within(y, PUCK.0 / 2.0));
        view()
            .absolute()
            .inset(space::S0)
            .child(hair().bottom(space::S0).w(stroke::BORDER).bind_transform(TransformKind::TranslateX, &within(x, stroke::BORDER.0 / 2.0)))
            .child(hair().right(space::S0).h(stroke::BORDER).bind_transform(TransformKind::TranslateY, &within(y, stroke::BORDER.0 / 2.0)))
            .child(puck)
    });
    let axis = move |i: usize| view().absolute().max_w(relative(0.75)).child(named(move || word(i), move || typeset(text(move || word(i)).number_of_lines(1), text::CAPTION).text_color(move || if filled() { tone() } else { color::muted_foreground() })));
    let line = move |v: (f32, f32)| fill(&word(2), &[("x", &format!("{:.2}", v.0)), ("y", &format!("{:.2}", v.1))]);
    let shown = move || (live_x.get().map_or_else(|| at.get().0, share), live_y.get().map_or_else(|| at.get().1, |to| 1.0 - share(to)));
    let pad = state_transition(view())
        .size(move || field(props.size.get()))
        .min_w(touch_min())
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(move || if filled() { color::primary() } else { color::input() })
        .bg(ground)
        .shadow(shadow::XS)
        .overflow_hidden()
        .cursor(Cursor::Crosshair)
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { text: Some(either(line(at.get()), || format!("{:.2} {:.2}", at.get().0, at.get().1).into()).to_string().into()), ..Default::default() }))
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .focus_visible(ringed)
        .on_press_down(move |e: &PressEvent| {
            panned.replace(false);
            for (axis, live, to) in [(x, live_x, e.position.x.0), (y, live_y, e.position.y.0)] {
                axis.set(to);
                follow(axis, live, to);
            }
        })
        .on_press_up(move |e: &PressEvent| {
            if !panned.get() {
                settle(e.position.x.0, e.position.y.0);
            }
        })
        .pan_values(Some(&x), Some(&y))
        .on_pan_start(move |_: &PanEvent| {
            panned.replace(true);
        })
        .on_pan_end(move |e: &PanEvent| settle(e.value_x.expect("an XY pad's pan binds X"), e.value_y.expect("an XY pad's pan binds Y")))
        .child(grid.absolute().inset(space::S0))
        .child(axis(1).left(space::S2).top(space::S1_5))
        .child(axis(0).right(space::S2).bottom(space::S1_5))
        .child(marks);
    let readout = dynamic(move || (!word(2).is_empty()).then(|| typeset(text(move || line(shown())).number_of_lines(1), text::BODY).max_w(relative(1.0)).tabular_nums().text_color(color::foreground)));
    let foot = view().flex_row().flex_wrap().items_center().justify_between().gap(space::S2).style_when(move || word(2).is_empty() && word(3).is_empty(), |s| s.hidden()).child(readout).child(hold(move || word(3), held));
    // Hugs the field in a column without leaving the middle of a row.
    view().items_start().child(view().w(move || field(props.size.get())).gap(space::S3).child(pad).child(foot))
}
