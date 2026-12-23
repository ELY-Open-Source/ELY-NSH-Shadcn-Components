//! 0348 FilterCurve: a two-pole response on a log axis; the cutoff node drags the whole curve sideways natively, since a cutoff move is a shift on a log axis, and a release redraws the resonance peak with a settle; type keys and two knobs set it exactly (reference image 5 graticule, image 4 knob row).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::{
        knob::{KnobVariant, knob},
        segmented_control::{SegmentedControlVariant, segmented_control},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`FilterCurve`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FilterCurveVariant {
    /// Bone screen, ink curve.
    #[default]
    Outline,
    /// Ink screen, accent curve.
    Inverse,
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
    /// The cutoff and resonance legends, and the readout with `{freq}` and `{q}`.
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

/// A filter display: drag the node, use its arrows, or turn the knobs; the type keys switch the response.
#[component]
pub fn FilterCurve(props: FilterCurveProps, cx: Scope<FilterCurveEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S9.0 + space::S6.0,
        Size::Default => space::S9.0 * 2.0,
        Size::Large => space::S9.0 * 3.0,
    };
    let inverse = move || props.variant.get() == FilterCurveVariant::Inverse;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (kind, cutoff, reso, wide) = (signal(0u32), signal(0.5f32), signal(0.2f32), signal(0.0f32));
    effect(move || kind.set(props.value.get()));
    effect(move || {
        let v = props.values.get();
        cutoff.set(v.first().copied().unwrap_or(0.5).clamp(0.0, 1.0));
        reso.set(v.get(1).copied().unwrap_or(0.2).clamp(0.0, 1.0));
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
    let line = move || if inverse() { color::inverse_accent() } else { color::foreground() };
    let grid = canvas(move || {
        let (w, h) = (wide.get(), tall());
        let tone = if inverse() { color::inverse_line() } else { color::border() };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(tone)).line_width(stroke::HAIRLINE.0).begin_path();
        for decade in [100.0f32, 1000.0, 10000.0] {
            let x = (decade / LOW).ln() / (HIGH / LOW).ln() * w;
            p = p.move_to(x, 0.0).line_to(x, h);
        }
        p = p.stroke().line_dash(&[space::S1, space::S1]).begin_path();
        let mut db = CEILING;
        while db >= FLOOR {
            let y = y_of(db);
            p = p.move_to(0.0, y).line_to(w, y);
            db -= CEILING;
        }
        p.stroke().line_dash(&[])
    })
    .absolute()
    .inset(space::S0);
    let curve = move || {
        let w = wide.get();
        let (k, q, h) = (kind.get(), quality(reso.get()), tall());
        let span = (HIGH / LOW).ln();
        canvas(move || {
            let steps = (w / stroke::BORDER.0).max(2.0) as usize * 2;
            let ratio = |x: f32| ((x - w) / w * span).exp();
            let mut p = Painter::new().fill_color(nsh_core::prelude::color(color::hatch())).begin_path().move_to(0.0, h).line_to(0.0, y_of(response(k, ratio(0.0), q)));
            for s in 1..=steps {
                let x = s as f32 / steps as f32 * w * 2.0;
                p = p.line_to(x, y_of(response(k, ratio(x), q)));
            }
            p = p.line_to(w * 2.0, h).close_path().fill().stroke_color(nsh_core::prelude::color(line())).line_width(stroke::BORDER.0).begin_path().move_to(0.0, y_of(response(k, ratio(0.0), q)));
            for s in 1..=steps {
                let x = s as f32 / steps as f32 * w * 2.0;
                p = p.line_to(x, y_of(response(k, ratio(x), q)));
            }
            p.stroke()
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
        on_key_with("right", keys.clone(), move |_| commit(cutoff.get_untracked() + NUDGE, reso.get_untracked()));
        on_key_with("left", keys.clone(), move |_| commit(cutoff.get_untracked() - NUDGE, reso.get_untracked()));
        on_key_with("up", keys.clone(), move |_| commit(cutoff.get_untracked(), reso.get_untracked() + NUDGE * 4.0));
        on_key_with("down", keys.clone(), move |_| commit(cutoff.get_untracked(), reso.get_untracked() - NUDGE * 4.0));
    });
    let readout = move || {
        let hz = hertz(cutoff.get());
        let freq = if hz >= 1000.0 { format!("{:.2}K", hz / 1000.0) } else { format!("{hz:.0}") };
        SharedString::from(word(2).replace("{freq}", &freq).replace("{q}", &format!("{:.2}", quality(reso.get()))))
    };
    let lit = move || if inverse() { color::signal() } else { color::accent() };
    let dot = space::S4.0;
    let node = state_transition(view())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(LOW), max: Some(HIGH), now: Some(hertz(cutoff.get())), text: Some(readout().to_string().into()), ..Default::default() }))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .absolute()
        .left(px(-dot / 2.0) + stroke::BORDER)
        .top(px(-dot / 2.0) + stroke::BORDER)
        .size(px(dot))
        .rounded(radius::PILL)
        .border(stroke::BORDER)
        .border_color(lit)
        .bg(move || if inverse() { color::inverse() } else { color::card() })
        .hit_slop(touch_slop(nsh_core::Size::new(px(dot), px(dot))))
        .focus_visible(|s| s.bg(color::accent).border_color(color::ring))
        .bind_transform(TransformKind::TranslateX, &node_x)
        .bind_transform(TransformKind::TranslateY, &node_y)
        .pan_values(Some(&node_x), Some(&node_y))
        .on_pan_end(move |e: &PanEvent| {
            let (x, y) = (e.value_x.expect("the cutoff node's pan binds X"), e.value_y.expect("the cutoff node's pan binds Y"));
            commit(x / wide.get_untracked().max(1.0), 1.0 - y / tall());
        });
    let plot = view()
        .relative()
        .w_full()
        .h(move || px(tall()))
        .overflow_hidden()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if inverse() { color::inverse() } else { color::card() })
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(grid)
        .child(dynamic(curve))
        .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::HAIRLINE).bg(lit).bind_transform(TransformKind::TranslateX, &node_x));
    let screen = view().relative().w_full().child(plot).child(node);
    let dial = move |legend: usize, value: Signal<f32>, other: Signal<f32>, cut: bool| {
        knob()
            .label(Prop::bind(move || word(legend)))
            .value(Prop::bind(move || value.get()))
            .step(NUDGE)
            .variant(Prop::bind(move || if inverse() { KnobVariant::Inverse } else { KnobVariant::Outline }))
            .size(Size::Small)
            .on_change(move |v: &f32| if cut { commit(*v, other.get_untracked()) } else { commit(other.get_untracked(), *v) })
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S3)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S2)
                .child(
                    segmented_control()
                        .label(props.label)
                        .items(props.types)
                        .value(Prop::bind(move || kind.get()))
                        .variant(SegmentedControlVariant::Solid)
                        .size(Size::Small)
                        .on_change(move |i: &u32| {
                            kind.set(*i);
                            settle.set(0.0);
                            animate(&settle, 1.0, motion::SLOW, motion::OUT);
                            cx.emit(FilterCurveEvent::Type(*i));
                        }),
                )
                .child(typeset(text(readout), text::LABEL).text_color(color::foreground)),
        )
        .child(screen)
        .child(view().flex_row().gap(space::S4).child(dial(0, cutoff, reso, true)).child(dial(1, reso, cutoff, false)))
}
