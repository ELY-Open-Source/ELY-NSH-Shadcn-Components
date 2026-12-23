//! 0348 FilterCurve: what a filter lets through from low to high; a handle moves the cutoff and the resonance, as do two knobs.

use nsh_core::{TransformKind, canvas::LineJoin, keymap::When, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        envelope_editor::handle,
        form::frame,
        knob::{knob, paint},
        lfo_shape::dial,
        look::{named, raised},
        scrubber::THUMB,
        segmented_control::segmented_control,
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`FilterCurve`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FilterCurveVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`FilterCurve`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterCurveProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The filter type names: low pass, high pass, band pass, notch.
    #[prop(default)]
    pub types: Prop<Vec<SharedString>>,
    /// The type in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The cutoff as a share of the log axis from 20 Hz to 20 kHz, and the resonance, each 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The names of the cutoff knob and the resonance knob, and the readout with `{freq}` and `{q}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FilterCurveVariant>,
    /// The screen height: 96, 128 or 192 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`FilterCurve`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterCurveEvent {
    /// Another type was chosen.
    #[args(index)]
    Type(u32),
    /// The cutoff in hertz and the Q changed.
    #[args(hertz, q)]
    Change(f32, f32),
}

/// The axis ends in hertz.
const LOW: f32 = 20.0;
const HIGH: f32 = 20000.0;
/// The top and bottom of the screen in decibels.
const CEILING: f32 = 18.0;
const FLOOR: f32 = -36.0;
/// One arrow-key step of the cutoff share and of the resonance.
const NUDGE: f32 = 1.0 / 64.0;

/// Hertz at share `x` of the log axis.
fn hertz(x: f32) -> f32 {
    LOW * (HIGH / LOW).powf(x)
}

/// The Q of resonance `r`.
fn quality(r: f32) -> f32 {
    0.707 + r * 9.3
}

/// The gain in decibels of type `kind` with cutoff 1 at frequency ratio `ratio` and quality `q`.
fn response(kind: u32, ratio: f32, q: f32) -> f32 {
    let r2 = ratio * ratio;
    let den = ((1.0 - r2).powi(2) + (ratio / q).powi(2)).sqrt().max(f32::EPSILON);
    let gain = match kind {
        0 => 1.0 / den,
        1 => r2 / den,
        2 => (ratio / q) / den,
        _ => (1.0 - r2).abs() / den,
    };
    (20.0 * gain.max(1e-4).log10()).clamp(FLOOR, CEILING)
}

/// The whole curve follows the handle sideways and takes its new peak as the handle is let go; with the focus, the arrows move it.
#[component]
pub fn FilterCurve(props: FilterCurveProps, cx: Scope<FilterCurveEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S16.0 + space::S8.0,
        Size::Default => space::S16.0 * 2.0,
        Size::Large => space::S16.0 * 3.0,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (kind, cutoff, reso, wide) = (signal(0u32), signal(0.5f32), signal(0.2f32), signal(0.0f32));
    effect(move || kind.set(props.value.get()));
    effect(move || {
        let v = props.values.get();
        cutoff.set(v.first().copied().filter(|v| v.is_finite()).unwrap_or(0.5).clamp(0.0, 1.0));
        reso.set(v.get(1).copied().filter(|v| v.is_finite()).unwrap_or(0.2).clamp(0.0, 1.0));
    });
    let y_of = move |db: f32| (CEILING - db) / (CEILING - FLOOR) * tall();
    let (node_x, node_y, settle) = (animated_value(0.0), animated_value(0.0), animated_value(1.0));
    effect(move || {
        animate(&node_x, cutoff.get() * wide.get(), motion::FAST, motion::OUT);
        animate(&node_y, (1.0 - reso.get()) * tall(), motion::FAST, motion::OUT);
    });
    let commit = move |c: f32, r: f32| {
        let (c, r) = (c.clamp(0.0, 1.0), r.clamp(0.0, 1.0));
        cutoff.set(c);
        reso.set(r);
        settle.set(0.92);
        animate(&settle, 1.0, motion::SLOW, motion::OUT);
        cx.emit(FilterCurveEvent::Change(hertz(c), quality(r)));
    };
    let grid = canvas(move || {
        let (w, h) = (wide.get(), tall());
        let p = Painter::new().stroke_color(paint(color::border())).line_width(stroke::BORDER.0).begin_path();
        let p = [100.0f32, 1000.0, 10000.0].into_iter().map(|hz| (hz / LOW).ln() / (HIGH / LOW).ln() * w).fold(p, |p, x| p.move_to(x, 0.0).line_to(x, h));
        [0.0, FLOOR / 2.0].into_iter().map(y_of).fold(p, |p, y| p.move_to(0.0, y).line_to(w, y)).stroke()
    })
    .absolute()
    .inset(space::S0);
    let curve = move || {
        let w = wide.get();
        let (k, q, h) = (kind.get(), quality(reso.get()), tall());
        let span = (HIGH / LOW).ln();
        canvas(move || {
            let steps = w.max(2.0) as usize * 2;
            let at = |s: usize| {
                let x = s as f32 / steps as f32 * w * 2.0;
                (x, y_of(response(k, ((x - w) / w * span).exp(), q)))
            };
            let along = |p: Painter| (0..=steps).fold(p, |p, s| p.line_to(at(s).0, at(s).1));
            let p = Painter::new().fill_color(paint(color::primary().opacity(opacity::TINT))).begin_path().move_to(0.0, h);
            let p = along(p).line_to(w * 2.0, h).close_path().fill();
            along(p.stroke_color(paint(color::primary())).line_width(stroke::LINE.0).line_join(LineJoin::Round).begin_path().move_to(0.0, at(0).1)).stroke()
        })
        .absolute()
        .top(space::S0)
        .left(px(-w))
        .w(px(w * 2.0))
        .h(px(h))
        .origin_bottom()
        .bind_transform(TransformKind::TranslateX, &node_x)
        .bind_transform(TransformKind::ScaleY, &settle)
        .into_element()
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys, move |_| commit(cutoff.get_untracked() + NUDGE, reso.get_untracked()));
        on_key_with("left", keys, move |_| commit(cutoff.get_untracked() - NUDGE, reso.get_untracked()));
        on_key_with("up", keys, move |_| commit(cutoff.get_untracked(), reso.get_untracked() + NUDGE * 4.0));
        on_key_with("down", keys, move |_| commit(cutoff.get_untracked(), reso.get_untracked() - NUDGE * 4.0));
    });
    let readout = move || {
        let hz = hertz(cutoff.get());
        let freq = format!("{hz:.0}");
        fill(&word(2), &[("freq", &freq), ("q", &format!("{:.2}", quality(reso.get())))])
    };
    let node = handle(color::primary)
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(LOW), max: Some(HIGH), now: Some(hertz(cutoff.get())), text: Some(readout().as_ref().into()), ..Default::default() }))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .left(stroke::BORDER - THUMB / 2.0)
        .top(stroke::BORDER - THUMB / 2.0)
        .bind_transform(TransformKind::TranslateX, &node_x)
        .bind_transform(TransformKind::TranslateY, &node_y)
        .pan_values(Some(&node_x), Some(&node_y))
        .on_pan_end(move |e: &PanEvent| {
            let (x, y) = (e.value_x.expect("the cutoff node's pan binds X"), e.value_y.expect("the cutoff node's pan binds Y"));
            commit(x / wide.get_untracked().max(1.0), 1.0 - y / tall());
        });
    let plot = view()
        .relative()
        .h(move || px(tall()) + stroke::BORDER * 2.0)
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(raised)
        .on_layout(move |b: &Bounds<Points>| wide.set((b.size.width - stroke::BORDER * 2.0).0))
        .child(grid)
        .child(dynamic(curve))
        .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::BORDER).bg(|| color::primary().opacity(opacity::LOW)).bind_transform(TransformKind::TranslateX, &node_x));
    let types = move || segmented_control().label(props.label).items(props.types).value(move || kind.get()).size(Size::Small).on_change(move |i: &u32| {
        kind.set(*i);
        settle.set(0.0);
        animate(&settle, 1.0, motion::SLOW, motion::OUT);
        cx.emit(FilterCurveEvent::Type(*i));
    });
    let turn = |value: Signal<f32>| knob().value(move || value.get()).step(NUDGE);
    let dials = view()
        .flex_row()
        .gap(space::S6)
        .child(named(move || word(0), move || dial(turn(cutoff).on_change(move |v: &f32| commit(*v, reso.get_untracked())), move || word(0))))
        .child(named(move || word(1), move || dial(turn(reso).on_change(move |v: &f32| commit(cutoff.get_untracked(), *v)), move || word(1))));
    let figures = typeset(text(readout), text::BODY).tabular_nums().text_color(color::muted_foreground);
    frame(view(), move || props.variant.get() == FilterCurveVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S4)
        .child(when(move || !props.types.with(Vec::is_empty), types))
        .child(view().relative().child(plot).child(node))
        .child(view().flex_row().flex_wrap().items_center().justify_between().gap(space::S4).child(dials).child(figures))
}
