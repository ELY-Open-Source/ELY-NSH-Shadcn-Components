//! 0261 CurveEditor: a curve from input to output through points dragged on a square plot, with preset shapes.

use nsh_core::{AccessibilityValue, TransformKind, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    behavior::dial::steps,
    motion::{animate, spring},
    styled::{
        button::{ButtonVariant, face},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{named, ringed, says},
        text::typeset,
        text_field::caption,
        toolbar::apart,
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`CurveEditor`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CurveEditorVariant {
    /// Lines at each quarter, and the diagonal where output equals input.
    #[default]
    Grid,
    /// A dot at each eighth.
    Dots,
}

/// The props of [`CurveEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CurveEditorProps {
    /// The heading above the plot; screen readers name the plot by it.
    pub label: Prop<SharedString>,
    /// The points as x, y pairs from 0 to 1, such as `[0, 0, 1, 1]`; the plot keeps its edits until the app sets others.
    #[prop(default)]
    pub points: Prop<Vec<f64>>,
    /// The names of the preset shapes, in order: linear, ease in, ease out, S-curve, hard knee; none shows no presets.
    #[prop(default)]
    pub presets: Prop<Vec<SharedString>>,
    /// The words, in order: the input axis, the output axis, the add button, the remove button, and a point with `{n}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CurveEditorVariant>,
    /// The side of the plot, less where there is no room for it: 256, 192 or 320 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`CurveEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurveEditorEvent {
    /// The curve changed: its points as x, y pairs, in hundredths.
    Change(Vec<f64>),
}

/// A point, x and y from 0 to 1.
type Spot = (f64, f64);

/// The preset curves, in the order of `presets`.
const PRESETS: [&[Spot]; 5] = [
    &[(0.0, 0.0), (1.0, 1.0)],
    &[(0.0, 0.0), (0.5, 0.2), (1.0, 1.0)],
    &[(0.0, 0.0), (0.5, 0.8), (1.0, 1.0)],
    &[(0.0, 0.0), (0.25, 0.1), (0.75, 0.9), (1.0, 1.0)],
    &[(0.0, 0.0), (0.6, 0.6), (1.0, 0.75)],
];

/// The most points a curve holds.
const MAX: usize = 8;

/// The steps from 0 to 1 a point stands on; an arrow key moves it by one.
const STEPS: f64 = 100.0;

/// The least distance of a new point from the others along x.
const APART: f64 = 0.04;

/// The straight pieces the curve is drawn in.
const PIECES: usize = 64;

/// How large the chosen point is beside the others.
const CHOSEN: f32 = 1.25;

/// The width of the column the presets stand in beside the plot.
const ASIDE: Points = Points(space::S16.0 * 2.0);

/// The side of the plot at `size`.
fn side(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 3.0,
        Size::Default => space::S16 * 4.0,
        Size::Large => space::S16 * 5.0,
    }
}

/// `v` on the nearest step from 0 to 1.
fn snap(v: f64) -> f64 {
    (v.clamp(0.0, 1.0) * STEPS).round() / STEPS
}

/// `pairs` as points in order along x; fewer than two are a straight line.
fn spots(pairs: &[f64]) -> Vec<Spot> {
    let mut out: Vec<Spot> = pairs.chunks_exact(2).filter(|p| p.iter().all(|v| v.is_finite())).take(MAX).map(|p| (snap(p[0]), snap(p[1]))).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    if out.len() < 2 { PRESETS[0].to_vec() } else { out }
}

/// The curve through `p` at `x`: the monotone cubic of Fritsch and Carlson, which never swings past a point.
fn curve(p: &[Spot], x: f64) -> f64 {
    let n = p.len();
    let i = p.windows(2).position(|w| x <= w[1].0).unwrap_or(n - 2);
    let slope = |k: usize| {
        let run = p[k + 1].0 - p[k].0;
        if run > 0.0 { (p[k + 1].1 - p[k].1) / run } else { 0.0 }
    };
    let tangent = |k: usize| match k {
        0 => slope(0),
        _ if k == n - 1 => slope(n - 2),
        _ => {
            let (a, b) = (slope(k - 1), slope(k));
            if a * b <= 0.0 { 0.0 } else { 2.0 / (1.0 / a + 1.0 / b) }
        }
    };
    let ((x0, y0), (x1, y1)) = (p[i], p[i + 1]);
    let h = x1 - x0;
    if h <= 0.0 {
        return y1;
    }
    let t = ((x - x0) / h).clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * y0 + (t3 - 2.0 * t2 + t) * h * tangent(i) + (3.0 * t2 - 2.0 * t3) * y1 + (t3 - t2) * h * tangent(i + 1)
}

/// A press on the plot adds a point to drag; a point with the focus moves by the arrow keys and goes by Delete.
#[component]
pub fn CurveEditor(props: CurveEditorProps, cx: Scope<CurveEditorEvent>) -> impl IntoElement {
    let dots = move || props.variant.get() == CurveEditorVariant::Dots;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let points = linked_signal(move || props.points.with(|p| spots(p)));
    let (chosen, focused, dragging) = (signal(None::<usize>), signal(None::<usize>), signal(false));
    let (span, room) = (signal(0.0_f32), signal(0.0_f32));
    let commit = move |next: Vec<Spot>| {
        points.set(next.clone());
        cx.emit(CurveEditorEvent::Change(next.iter().flat_map(|&(x, y)| [x, y]).collect()));
    };
    let place = move |i: usize, (x, y): Spot| {
        let mut next = points.get_untracked();
        let last = next.len() - 1;
        if i > last {
            return;
        }
        // The ends move only up and down.
        let x = if i == 0 || i == last { next[i].0 } else { snap(x).clamp(next[i - 1].0, next[i + 1].0) };
        let to = (x, snap(y));
        if next[i] != to {
            next[i] = to;
            commit(next);
        }
    };
    let inner = move |i: usize| i > 0 && i + 1 < points.with(Vec::len);
    let remove = move || {
        let Some(i) = chosen.get_untracked().filter(|&i| untracked(|| inner(i))) else { return };
        let mut next = points.get_untracked();
        next.remove(i);
        chosen.set(None);
        focused.set(None);
        commit(next);
    };
    // Puts in a point at `x` and, as pressed, `y`, unless there are too many or one is too near.
    let add = move |(x, y): Spot| {
        let mut next = points.get_untracked();
        if next.len() >= MAX || next.iter().any(|p| (p.0 - x).abs() < APART) {
            return;
        }
        let at = next.partition_point(|p| p.0 < x);
        next.insert(at, (snap(x), snap(y)));
        commit(next);
        chosen.set(Some(at));
    };
    let halve = move || {
        let p = points.get_untracked();
        let Some(widest) = p.windows(2).max_by(|a, b| (a[1].0 - a[0].0).total_cmp(&(b[1].0 - b[0].0))) else { return };
        let x = (widest[0].0 + widest[1].0) / 2.0;
        add((x, curve(&p, x)));
    };
    effect(move || {
        let Some(i) = focused.get() else { return };
        let keys = KeyOptions { when: When::NotEditing, for_focus: true, repeat: true, ..KeyOptions::default() };
        let step = 1.0 / STEPS;
        for (key, dx, dy) in [("left", -step, 0.0), ("right", step, 0.0), ("up", 0.0, step), ("down", 0.0, -step)] {
            on_key_with(key, keys, move |_| {
                if let Some((x, y)) = points.get_untracked().get(i) {
                    place(i, (x + dx, y + dy));
                }
            });
        }
        for key in ["delete", "backspace"] {
            on_key_with(key, KeyOptions { repeat: false, ..keys }, move |_| remove());
        }
    });
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let drawing = canvas(move || {
        let (s, p) = (span.get(), points.get());
        let at = |x: f64, y: f64| (x as f32 * s, s - y as f32 * s);
        let mut g = Painter::new().line_width(stroke::BORDER.0).stroke_color(paint(color::border()));
        if dots() {
            g = g.fill_color(paint(color::muted_foreground().opacity(opacity::DISABLED))).begin_path();
            for (i, j) in (1..8).flat_map(|i| (1..8).map(move |j| (i, j))) {
                g = g.rect(bounds(point(px(s * i as f32 / 8.0), px(s * j as f32 / 8.0)), nsh_core::Size::new(stroke::BORDER, stroke::BORDER)));
            }
            g = g.fill();
        } else {
            g = g.begin_path();
            for i in 1..4 {
                let line = s * i as f32 / 4.0;
                g = g.move_to(line, 0.0).line_to(line, s).move_to(0.0, line).line_to(s, line);
            }
            g = g.stroke().line_dash(&[space::S1, space::S1]).begin_path().move_to(0.0, s).line_to(s, 0.0).stroke().line_dash(&[]);
        }
        let trace = |mut g: Painter| {
            for k in 0..=PIECES {
                let x = k as f64 / PIECES as f64;
                let (x, y) = at(x, curve(&p, x));
                g = if k == 0 { g.move_to(x, y) } else { g.line_to(x, y) };
            }
            g
        };
        g = trace(g.fill_color(paint(color::primary().opacity(opacity::TINT))).begin_path()).line_to(s, s).line_to(0.0, s).close_path().fill();
        g = trace(g.line_width(stroke::LINE.0).stroke_color(paint(color::primary())).begin_path()).stroke();
        match chosen.get().and_then(|i| p.get(i)) {
            Some(&(x, y)) if dragging.get() => {
                let (x, y) = at(x, y);
                g.line_width(stroke::BORDER.0).stroke_color(paint(color::muted_foreground())).begin_path().move_to(x, s).line_to(x, y).line_to(0.0, y).stroke()
            }
            _ => g,
        }
    });
    let spot = move |x: f32, y: f32| {
        let s = span.get_untracked().max(1.0);
        (f64::from(x / s).clamp(0.0, 1.0), f64::from(1.0 - y / s).clamp(0.0, 1.0))
    };
    let from = signal((0.0_f64, 0.0_f64));
    let drag = move |e: &ResponderEvent| {
        let (Some(i), (x, y), s) = (chosen.get_untracked(), from.get_untracked(), f64::from(span.get_untracked().max(1.0))) else { return };
        place(i, (x + f64::from(e.gesture.delta.x.0) / s, y - f64::from(e.gesture.delta.y.0) / s));
    };
    let ground = drawing
        .absolute()
        .inset(space::S0)
        .claim_touches(TouchClaim::on_start())
        .keep_touches(true)
        .on_responder_grant(move |e: &ResponderEvent| {
            let to = spot(e.location.x.0, e.location.y.0);
            chosen.set(None);
            add(to);
            from.set(to);
            dragging.set(chosen.get_untracked().is_some());
        })
        .on_responder_move(drag)
        .on_responder_release(move |_: &ResponderEvent| dragging.set(false))
        .on_responder_terminate(move |_: &ResponderEvent| dragging.set(false));
    let handle = move |i: usize| {
        let here = move || points.with(|p| p.get(i).copied()).unwrap_or_default();
        let on = move || chosen.get() == Some(i);
        let half = touch_height(space::S4).0 / 2.0;
        let corner = move || {
            let ((x, y), s) = (here(), span.get());
            (x as f32 * s - half, s - y as f32 * s - half)
        };
        let (start, view_ref) = (untracked(corner), element_ref());
        let (tx, ty, grown) = (animated_value(start.0), animated_value(start.1), animated_value(1.0));
        effect(move || {
            let (x, y) = corner();
            let ms = if dragging.get_untracked() { motion::INSTANT } else { motion::BASE };
            animate(&tx, x, ms, motion::OUT);
            animate(&ty, y, ms, motion::OUT);
        });
        effect(move || spring(&grown, if on() { CHOSEN } else { 1.0 }, motion::SNAP));
        let raise = move |by: f32| {
            let (x, y) = untracked(here);
            place(i, (x, y + f64::from(by) / STEPS));
        };
        steps(view(), raise)
            .element_ref(&view_ref)
            .absolute()
            .top(space::S0)
            .left(space::S0)
            .size(touch_height(space::S4))
            .items_center()
            .justify_center()
            .group()
            .bind_transform(TransformKind::TranslateX, &tx)
            .bind_transform(TransformKind::TranslateY, &ty)
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(move || if word(4).is_empty() { format!("{} {}", props.label.get(), i + 1).into() } else { SharedString::from(word(4).replace("{n}", &(i + 1).to_string())) })
            .accessibility_value(move || {
                let (x, y) = here();
                AccessibilityValue { text: Some(format!("{x:.2}, {y:.2}").into()), ..AccessibilityValue::default() }
            })
            .focusable(true)
            .on_focus(move || {
                chosen.set(Some(i));
                focused.set(Some(i));
            })
            .on_blur(move || focused.set(None))
            .claim_touches(TouchClaim::on_start())
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                view_ref.focus();
                chosen.set(Some(i));
                dragging.set(true);
                from.set(untracked(here));
            })
            .on_responder_move(drag)
            .on_responder_release(move |_: &ResponderEvent| dragging.set(false))
            .on_responder_terminate(move |_: &ResponderEvent| dragging.set(false))
            .child(
                view()
                    .size(space::S3)
                    .rounded(radius::FULL)
                    .border(stroke::LINE)
                    .border_color(color::primary)
                    .bg(move || if on() { color::primary() } else { color::card() })
                    .group_focus_visible(ringed)
                    .bind_transform(TransformKind::Scale, &grown),
            )
    };
    let count = computed(move || points.with(Vec::len));
    let axis = move |at: usize| typeset(text(move || word(at)).number_of_lines(1), text::CAPTION).absolute().left(space::S2).right(space::S2).pointer_events(PointerEvents::None).text_color(color::muted_foreground);
    let plot = view()
        .relative()
        .w(move || side(props.size.get()))
        .max_w(relative(1.0))
        .aspect_ratio(1.0)
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .child(named(move || word(1), move || axis(1).top(space::S2)))
        .child(named(move || word(0), move || axis(0).bottom(space::S2).text_right()))
        .child(
            view()
                .absolute()
                .inset(space::S0)
                .on_layout(move |b: &Bounds<Points>| span.set(b.size.width.0))
                .child(view().absolute().inset(space::S0).rounded(radius::LG).overflow_hidden().child(ground))
                .child(dynamic(move || (0..count.get()).map(handle).collect::<Vec<_>>())),
        );
    let preset = move |k: usize| {
        let on = move || points.with(|p| p == PRESETS[k]);
        let press = move || {
            chosen.set(None);
            if points.get_untracked() != PRESETS[k] {
                commit(PRESETS[k].to_vec());
            }
        };
        face(nsh_base::toggle(), || ButtonVariant::Ghost)
            .pressed(on)
            .on_change(move |_: &bool| press())
            .h(touch_height(size::CONTROL_SMALL))
            .min_w(touch_min())
            .max_w(relative(1.0))
            .items_start()
            .justify_center()
            .px(space::S2_5)
            .style_when(on, |s| s.bg(color::accent).border_color(color::primary))
            .child(text(move || props.presets.with(|p| p.get(k).cloned().unwrap_or_default())).number_of_lines(1).max_w(relative(1.0)))
    };
    let point_button = move |glyph: IconGlyph, name: usize, off: Prop<bool>| icon_button().glyph(glyph).label(move || word(name)).variant(IconButtonVariant::Outline).size(Size::Small).disabled(off);
    let beside = computed(move || room.get() >= side(props.size.get()).0 + space::S4.0 + ASIDE.0);
    let aside = view()
        .gap(space::S1)
        .style_with(move |s| if beside.get() { s.w(ASIDE).self_stretch() } else { s.w(side(props.size.get())).max_w(relative(1.0)).flex_row().flex_wrap() })
        .child(dynamic(move || (0..PRESETS.len()).filter(|&k| props.presets.with(|p| p.get(k).is_some_and(|name| says(name)))).map(preset).collect::<Vec<_>>()))
        .child(view().flex_1())
        .child(
            view()
                .flex_row()
                .gap(apart(size::CONTROL_SMALL))
                .pt(if is_desktop() { space::S0 } else { space::S1 })
                .child(named(move || word(2), move || point_button(IconGlyph::Plus, 2, Prop::bind(move || count.get() >= MAX)).on_press(halve)))
                .child(named(move || word(3), move || point_button(IconGlyph::Minus, 3, Prop::bind(move || !chosen.get().is_some_and(inner))).on_press(remove))),
        );
    let reading = move || chosen.get().and_then(|i| points.with(|p| p.get(i).copied())).map(|(x, y)| SharedString::from(format!("{} · {}", format!("{} {x:.2}", word(0)).trim_start(), format!("{} {y:.2}", word(1)).trim_start()))).unwrap_or_default();
    let heading = view()
        .w(move || side(props.size.get()))
        .max_w(relative(1.0))
        .flex_row()
        .items_center()
        .justify_between()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)).flex_shrink(1.0))
        .child(named(reading, move || typeset(text(reading).number_of_lines(1), text::CAPTION).flex_shrink(1.0).tabular_nums().text_color(color::muted_foreground)));
    view()
        .w_full()
        .gap(space::S2)
        .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
        .child(heading)
        .child(view().style_with(move |s| if beside.get() { s.flex_row().items_start().gap(space::S4) } else { s.gap(space::S3) }).child(plot).child(aside))
}
