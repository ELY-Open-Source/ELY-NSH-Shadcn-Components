//! 0310 XYPad: a square field where the puck jumps under the finger and follows it with crosshairs on both axes; on release it springs back to center unless held (reference image 5 graticules, image 4 LCD readouts).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`XYPad`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum XYPadVariant {
    /// A bone field ruled in hairlines.
    #[default]
    Grid,
    /// An ink field with signal crosshairs.
    Scope,
}

/// The props of [`XYPad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct XYPadProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The X axis name, the Y axis name, the readout with `{x}` and `{y}`, then the hold key's name.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The position: X then Y, each in `0..=1`, Y rising upward.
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

fn field(size: Size) -> f32 {
    match size {
        Size::Small => 2.0 * space::S9.0,
        Size::Default => 3.0 * space::S9.0,
        Size::Large => 4.0 * space::S9.0,
    }
}

/// Grid lines across each axis.
const LINES: u32 = 8;

/// An XY pad: the puck and crosshairs move natively; arrows nudge by 5%.
#[component]
pub fn XYPad(props: XYPadProps, cx: Scope<XYPadEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let side = move || field(props.size.get());
    let (x, y) = (animated_value(0.0), animated_value(0.0));
    let at = signal((0.5_f32, 0.5_f32));
    effect(move || at.set(props.value.with(|v| (v.first().copied().unwrap_or(0.5), v.get(1).copied().unwrap_or(0.5)))));
    effect(move || {
        let ((vx, vy), s) = (at.get(), side());
        x.set(vx * s);
        y.set((1.0 - vy) * s);
    });
    let (held, panned) = (signal(false), signal(false));
    let settle = move |px_: f32, py_: f32| {
        let s = side();
        let mut v = ((px_ / s).clamp(0.0, 1.0), (1.0 - py_ / s).clamp(0.0, 1.0));
        if !held.get_untracked() {
            v = (0.5, 0.5);
        }
        animate(&x, v.0 * s, motion::SLOW, motion::OUT);
        animate(&y, (1.0 - v.1) * s, motion::SLOW, motion::OUT);
        at.set(v);
        cx.emit(XYPadEvent::Change(v.0, v.1));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for (key, dx, dy) in [("right", 0.05, 0.0), ("left", -0.05, 0.0), ("up", 0.0, 0.05), ("down", 0.0, -0.05)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| {
                let (vx, vy) = at.get_untracked();
                let v = ((vx + dx).clamp(0.0, 1.0), (vy + dy).clamp(0.0, 1.0));
                at.set(v);
                cx.emit(XYPadEvent::Change(v.0, v.1));
            });
        }
    });
    let scope = move || props.variant.get() == XYPadVariant::Scope;
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let grid = canvas(move || {
        let s = side();
        let line = if scope() { color::inverse_line() } else { color::border() };
        let mut p = Painter::new().stroke_color(paint(line)).line_width(stroke::HAIRLINE.0);
        for i in 1..LINES {
            let at = s * i as f32 / LINES as f32;
            p = p.begin_path().move_to(at, 0.0).line_to(at, s).move_to(0.0, at).line_to(s, at).stroke();
        }
        p.stroke_color(paint(if scope() { color::inverse_foreground() } else { color::foreground() })).line_width(stroke::BORDER.0).begin_path().move_to(s / 2.0, s / 2.0 - space::S2.0).line_to(s / 2.0, s / 2.0 + space::S2.0).move_to(s / 2.0 - space::S2.0, s / 2.0).line_to(s / 2.0 + space::S2.0, s / 2.0).stroke()
    })
    .absolute()
    .inset(space::S0);
    let hair = move || if scope() { color::signal() } else { color::accent() };
    let marks = move || {
        let s = side();
        let puck = space::S5.0;
        let clamp = |v: AnimatedValue, shift: f32| v.interpolate(&[0.0, s], &[-shift, s - shift]);
        view()
            .absolute()
            .inset(space::S0)
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::HAIRLINE).bg(hair).bind_transform(TransformKind::TranslateX, &clamp(x, 0.0)))
            .child(view().absolute().left(space::S0).right(space::S0).top(space::S0).h(stroke::HAIRLINE).bg(hair).bind_transform(TransformKind::TranslateY, &clamp(y, 0.0)))
            .child(
                view()
                    .absolute()
                    .left(space::S0)
                    .top(space::S0)
                    .size(px(puck))
                    .rounded(radius::PILL)
                    .border(stroke::BORDER)
                    .border_color(color::foreground)
                    .bg(hair)
                    .bind_transform(TransformKind::TranslateX, &clamp(x, puck / 2.0))
                    .bind_transform(TransformKind::TranslateY, &clamp(y, puck / 2.0)),
            )
            .into_element()
    };
    let pad = view()
        .relative()
        .size(move || px(side()))
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if scope() { color::inverse() } else { color::card() })
        .overflow_hidden()
        .hit_slop(move || touch_slop(nsh_core::Size::new(px(side()), px(side()))))
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_value(move || {
            let (vx, vy) = at.get();
            Some(nsh_core::AccessibilityValue { min: None, max: None, now: None, text: Some(word(2).replace("{x}", &format!("{vx:.2}")).replace("{y}", &format!("{vy:.2}")).into()), ..Default::default() })
        })
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .focus(|s| s.border_color(color::ring))
        .on_press_down(move |e: &PressEvent| {
            panned.set(false);
            x.set(e.position.x.0);
            y.set(e.position.y.0);
        })
        .on_press_up(move |e: &PressEvent| {
            if !panned.get_untracked() {
                settle(e.position.x.0, e.position.y.0);
            }
        })
        .pan_values(Some(&x), Some(&y))
        .on_pan_start(move |_: &PanEvent| panned.set(true))
        .on_pan_end(move |e: &PanEvent| settle(e.value_x.expect("an XY pad's pan binds X"), e.value_y.expect("an XY pad's pan binds Y")))
        .child(grid)
        .child(dynamic(marks))
        .child(typeset(text(move || word(1)), text::MICRO).uppercase().absolute().left(space::S1).top(space::S1).text_color(move || if scope() { color::inverse_line() } else { color::muted_foreground() }))
        .child(typeset(text(move || word(0)), text::MICRO).uppercase().absolute().right(space::S1).bottom(space::S1).text_color(move || if scope() { color::inverse_line() } else { color::muted_foreground() }));
    let hold = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(3)))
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
        .child(typeset(text(move || word(3)), text::MICRO).uppercase().text_color(color::foreground));
    view()
        .gap(space::S2)
        .child(pad)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(typeset(text(move || {
                    let (vx, vy) = at.get();
                    word(2).replace("{x}", &format!("{vx:.2}")).replace("{y}", &format!("{vy:.2}"))
                }), text::LABEL).flex_1().text_color(color::foreground))
                .child(hold),
        )
}
