//! 0261 CurveEditor: a response curve from input to output through points dragged on a square plot, with preset shapes (reference image 8 trace plots, image 6 dot grid).

use nsh_core::{AccessibilityValue, TransformKind, keymap::When, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, IconGlyph, Size, button,
    adaptive::touch_height,
    motion::animate,
    styled::{icon_button::icon_button, text::typeset, text_field::caption},
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`CurveEditor`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CurveEditorVariant {
    /// A ruled plot with the unity diagonal.
    #[default]
    Grid,
    /// A dot field without rules.
    Dots,
}

/// The props of [`CurveEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CurveEditorProps {
    /// What screen readers call the plot.
    pub label: Prop<SharedString>,
    /// The points as x, y pairs from 0 to 1 (`[0, 0, 1, 1]`); the plot keeps its edits until the app sets others.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// The preset keys, in the order linear, ease in, ease out, S curve, hard knee.
    #[prop(default)]
    pub presets: Prop<Vec<SharedString>>,
    /// The words: the input axis, the output axis, add, remove, a point (`{n}`).
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CurveEditorVariant>,
    /// The plot side: 256, 192 or 320 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`CurveEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurveEditorEvent {
    /// The curve changed: its points as x, y pairs.
    Change(Vec<f64>),
}

/// A point, x and y from 0 to 1.
type Point2 = (f32, f32);

/// The preset curves, in the order of `presets`.
const PRESETS: [&[Point2]; 5] = [
    &[(0.0, 0.0), (1.0, 1.0)],
    &[(0.0, 0.0), (0.5, 0.2), (1.0, 1.0)],
    &[(0.0, 0.0), (0.5, 0.8), (1.0, 1.0)],
    &[(0.0, 0.0), (0.25, 0.1), (0.75, 0.9), (1.0, 1.0)],
    &[(0.0, 0.0), (0.6, 0.6), (1.0, 0.75)],
];

/// The most points a curve holds.
const MAX: usize = 8;
/// How far an arrow key moves a point.
const NUDGE: f32 = 0.01;
/// The curve's samples along x.
const SAMPLES: usize = 64;

/// The plot side at `size`.
fn side(size: Size) -> f32 {
    match size {
        Size::Small => space::S16.0 * 3.0,
        Size::Default => space::S16.0 * 4.0,
        Size::Large => space::S16.0 * 5.0,
    }
}

/// `pairs` as points, sorted by x.
fn points_of(pairs: &[f64]) -> Vec<Point2> {
    let mut out: Vec<Point2> = pairs.chunks_exact(2).map(|p| (p[0].clamp(0.0, 1.0) as f32, p[1].clamp(0.0, 1.0) as f32)).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    if out.len() < 2 { PRESETS[0].to_vec() } else { out }
}

/// The monotone cubic through `p` (Fritsch–Carlson) at `x`.
fn monotone(p: &[Point2], x: f32) -> f32 {
    let n = p.len();
    let i = p.windows(2).position(|w| x <= w[1].0).unwrap_or(n - 2);
    let slope = |k: usize| {
        let d = p[k + 1].0 - p[k].0;
        if d.abs() < f32::EPSILON { 0.0 } else { (p[k + 1].1 - p[k].1) / d }
    };
    let tangent = |k: usize| {
        if k == 0 {
            slope(0)
        } else if k == n - 1 {
            slope(n - 2)
        } else {
            let (a, b) = (slope(k - 1), slope(k));
            if a * b <= 0.0 { 0.0 } else { 2.0 / (1.0 / a + 1.0 / b) }
        }
    };
    let (x0, y0, x1, y1) = (p[i].0, p[i].1, p[i + 1].0, p[i + 1].1);
    let h = x1 - x0;
    if h.abs() < f32::EPSILON {
        return y1;
    }
    let t = ((x - x0) / h).clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * h * tangent(i) + (-2.0 * t3 + 3.0 * t2) * y1 + (t3 - t2) * h * tangent(i + 1)
}

/// A curve editor: handles glide to a preset's points, the dragged handle trails crosshairs to both axes with its readout, and the curve redraws under the finger.
#[component]
pub fn CurveEditor(props: CurveEditorProps, cx: Scope<CurveEditorEvent>) -> impl IntoElement {
    let dots = move || props.variant.get() == CurveEditorVariant::Dots;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let points = signal(points_of(&props.points.get_untracked()));
    effect(move || points.set(points_of(&props.points.get())));
    let (chosen, dragging) = (signal(None::<usize>), signal(false));
    let span = move || side(props.size.get());
    let commit = move |next: Vec<Point2>| {
        points.set(next.clone());
        cx.emit(CurveEditorEvent::Change(next.iter().flat_map(|&(x, y)| [x as f64, y as f64]).collect()));
    };
    let place = move |i: usize, x: f32, y: f32| {
        let mut next = points.get_untracked();
        let n = next.len();
        let (lo, hi) = (if i == 0 { 0.0 } else { next[i - 1].0 }, if i == n - 1 { 1.0 } else { next[i + 1].0 });
        let x = if i == 0 { 0.0 } else if i == n - 1 { 1.0 } else { x.clamp(lo, hi) };
        next[i] = (x, y.clamp(0.0, 1.0));
        commit(next);
    };
    let remove = move || {
        let Some(i) = chosen.get_untracked() else { return };
        let n = points.with_untracked(Vec::len);
        if i == 0 || i == n - 1 {
            return;
        }
        let mut next = points.get_untracked();
        next.remove(i);
        chosen.set(None);
        commit(next);
    };
    effect(move || {
        let Some(i) = chosen.get() else { return };
        for (key, dx, dy) in [("left", -NUDGE, 0.0), ("right", NUDGE, 0.0), ("up", 0.0, NUDGE), ("down", 0.0, -NUDGE)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| {
                let (x, y) = points.with_untracked(|p| p[i]);
                place(i, x + dx, y + dy);
            });
        }
        for key in ["delete", "backspace"] {
            on_key_with(key, KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| remove());
        }
    });
    let plot = canvas(move || {
        let (s, p) = (span(), points.get());
        let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
        let mut g = Painter::new().line_width(stroke::BORDER.0).stroke_color(paint(color::border()));
        if dots() {
            g = g.fill_color(paint(color::border()));
            for i in 1..8 {
                for j in 1..8 {
                    g = g.fill_rect(s * i as f32 / 8.0, s * j as f32 / 8.0, stroke::BORDER.0, stroke::BORDER.0);
                }
            }
        } else {
            for i in 1..4 {
                let at = s * i as f32 / 4.0;
                g = g.begin_path().move_to(at, 0.0).line_to(at, s).move_to(0.0, at).line_to(s, at).stroke();
            }
            g = g.line_dash(&[space::S1, space::S1]).begin_path().move_to(0.0, s).line_to(s, 0.0).stroke().line_dash(&[]);
        }
        g = g.fill_color(paint(color::muted())).begin_path().move_to(0.0, s);
        for k in 0..=SAMPLES {
            let x = k as f32 / SAMPLES as f32;
            g = g.line_to(x * s, s - monotone(&p, x) * s);
        }
        g = g.line_to(s, s).close_path().fill();
        g = g.line_width(stroke::LINE.0).stroke_color(paint(color::foreground())).begin_path();
        for k in 0..=SAMPLES {
            let x = k as f32 / SAMPLES as f32;
            let y = s - monotone(&p, x) * s;
            g = if k == 0 { g.move_to(0.0, y) } else { g.line_to(x * s, y) };
        }
        g = g.stroke();
        if let (Some(i), true) = (chosen.get(), dragging.get()) {
            if let Some(&(x, y)) = p.get(i) {
                g = g.line_width(stroke::BORDER.0).stroke_color(paint(color::primary())).begin_path().move_to(x * s, s - y * s).line_to(x * s, s).move_to(x * s, s - y * s).line_to(0.0, s - y * s).stroke();
            }
        }
        g
    })
    .absolute()
    .inset(space::S0)
    .claim_touches(TouchClaim::on_start())
    .on_responder_grant(move |e: &ResponderEvent| {
        let s = span();
        let (x, y) = (e.location.x.0 / s, 1.0 - e.location.y.0 / s);
        let mut next = points.get_untracked();
        if next.len() >= MAX || next.iter().any(|p| (p.0 - x).abs() < 0.04) {
            return;
        }
        next.push((x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)));
        next.sort_by(|a, b| a.0.total_cmp(&b.0));
        let at = next.iter().position(|p| p.0 == x.clamp(0.0, 1.0));
        commit(next);
        chosen.set(at);
    });
    let handle = move |i: usize| {
        let (tx, ty) = (animated_value(0.0), animated_value(0.0));
        let grip = animated_value(1.0);
        effect(move || {
            let (s, p) = (span(), points.get());
            let Some(&(x, y)) = p.get(i) else { return };
            let half = touch_height(space::S4).0 / 2.0;
            let (to_x, to_y) = (x * s - half, s - y * s - half);
            if dragging.get_untracked() {
                tx.set(to_x);
                ty.set(to_y);
            } else {
                animate(&tx, to_x, motion::BASE, motion::OUT);
                animate(&ty, to_y, motion::BASE, motion::OUT);
            }
        });
        effect(move || animate(&grip, if chosen.get() == Some(i) { 1.4 } else { 1.0 }, motion::FAST, motion::OUT));
        let start = signal((0.0_f32, 0.0_f32));
        let lit = move || chosen.get() == Some(i);
        view()
            .absolute()
            .top(space::S0)
            .left(space::S0)
            .size(touch_height(space::S4))
            .items_center()
            .justify_center()
            .bind_transform(TransformKind::TranslateX, &tx)
            .bind_transform(TransformKind::TranslateY, &ty)
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(move || SharedString::from(word(4).replace("{n}", &(i + 1).to_string())))
            .accessibility_value(move || {
                let (x, y) = points.with(|p| p.get(i).copied().unwrap_or_default());
                AccessibilityValue { text: Some(format!("{:.2}, {:.2}", x, y).into()), ..AccessibilityValue::default() }
            })
            .focusable(true)
            .on_focus(move || chosen.set(Some(i)))
            .claim_touches(TouchClaim::on_start())
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                chosen.set(Some(i));
                dragging.set(true);
                start.set(points.with_untracked(|p| p[i]));
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let s = span();
                let (x0, y0) = start.get_untracked();
                place(i, x0 + e.gesture.delta.x.0 / s, y0 - e.gesture.delta.y.0 / s);
            })
            .on_responder_release(move |_: &ResponderEvent| dragging.set(false))
            .on_responder_terminate(move |_: &ResponderEvent| dragging.set(false))
            .child(
                view()
                    .size(space::S3)
                    .border(stroke::BORDER)
                    .border_color(move || if lit() { color::primary() } else { color::foreground() })
                    .bg(move || if lit() { color::primary() } else { color::card() })
                    .bind_transform(TransformKind::Scale, &grip),
            )
    };
    let readout = move || {
        chosen.get().and_then(|i| points.with(|p| p.get(i).copied())).map(|(x, y)| format!("{} {:.2}  {} {:.2}", word(0), x, word(1), y)).unwrap_or_default()
    };
    view()
        .gap(space::S2)
        .child(view().flex_row().items_center().justify_between().gap(space::S2).child(caption(text(props.label).number_of_lines(1))).child(typeset(text(readout), text::BODY).text_color(color::primary)))
        .child(
            view()
                .flex_row()
                .gap(space::S2)
                .child(typeset(text(move || word(1)), text::CAPTION).text_color(color::muted_foreground))
                .child(
                    view()
                        .relative()
                        .size(move || px(span()))
                        .border(stroke::BORDER)
                        .border_color(color::foreground)
                        .bg(color::card)
                        .accessible(true)
                        .role(AccessibilityRole::Image)
                        .label(props.label)
                        .child(plot)
                        .child(dynamic(move || view().absolute().inset(space::S0).pointer_events(PointerEvents::BoxNone).children((0..points.with(Vec::len)).map(handle)))),
                ),
        )
        .child(typeset(text(move || word(0)), text::CAPTION).pl(space::S6).text_color(color::muted_foreground))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S1)
                .children((0..PRESETS.len()).map(move |k| {
                    button().label(move || props.presets.with(|p| p.get(k).cloned().unwrap_or_default())).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || {
                        chosen.set(None);
                        commit(PRESETS[k].to_vec());
                    })
                }))
                .child(view().flex_1())
                .child(icon_button().glyph(IconGlyph::Minus).label(move || word(3)).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || chosen.get().is_none_or(|i| i == 0 || i + 1 == points.with(Vec::len)))).on_press(remove))
                .child(icon_button().glyph(IconGlyph::Plus).label(move || word(2)).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || points.with(Vec::len) >= MAX)).on_press(move || {
                    let mut next = points.get_untracked();
                    let (gap, at) = next.windows(2).enumerate().map(|(k, w)| (w[1].0 - w[0].0, k)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
                    if gap <= 0.0 {
                        return;
                    }
                    let x = next[at].0 + gap / 2.0;
                    next.insert(at + 1, (x, monotone(&next, x)));
                    commit(next);
                    chosen.set(Some(at + 1));
                })),
        )
}
