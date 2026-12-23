//! 0341 LoopBrace: a span of bars to repeat, held between two handles over a ruler; it snaps to the nearest bar.

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    behavior::dial::steps,
    motion::{animate, state_transition},
    styled::{
        knob::paint,
        look::{raised, ringed},
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`LoopBrace`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LoopBraceVariant {
    /// A ruler with a border.
    #[default]
    Outline,
    /// A ruler with a quiet fill.
    Secondary,
}

/// The props of [`LoopBrace`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LoopBraceProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The loop's first bar from 0 and the bar after its last.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// Bars on the ruler, 4 to 64.
    #[prop(default = 16)]
    pub total: Prop<u32>,
    /// What screen readers call the two handles, the readout with `{start}` and `{end}`, and the length with `{n}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LoopBraceVariant>,
    /// The height of the ruler: 40, 48 or 64 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`LoopBrace`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoopBraceEvent {
    /// The loop moved or resized.
    #[args(start, end)]
    Change(u32, u32),
}

/// Which part of the loop a drag or the keys move.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    In,
    Out,
    Body,
}

/// The width of a handle.
const HANDLE: Points = space::S3;

/// Bars from one number to the next.
const EVERY: u32 = 4;

/// A handle or the span between them follows the finger; with the focus on one, Left and Right move it by a bar.
#[component]
pub fn LoopBrace(props: LoopBraceProps, cx: Scope<LoopBraceEvent>) -> impl IntoElement {
    let tall = move || {
        touch_height(match props.size.get() {
            Size::Small => space::S10,
            Size::Default => space::S12,
            Size::Large => space::S16,
        })
    };
    let quiet = move || props.variant.get() == LoopBraceVariant::Secondary;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let total = move || props.total.get().clamp(4, 64);
    let (span, wide) = (signal((0u32, 4u32)), signal(0.0f32));
    effect(move || {
        let (s, e) = props.values.with(|v| (v.first().copied().unwrap_or(0), v.get(1).copied().unwrap_or(4)));
        let s = s.min(total() - 1);
        span.set((s, e.clamp(s + 1, total())));
    });
    let unit = move || wide.get() / total() as f32;
    let (a, b, shift) = (animated_value(0.0), animated_value(0.0), animated_value(0.0));
    effect(move || {
        let ((s, e), u) = (span.get(), unit());
        animate(&a, s as f32 * u, motion::FAST, motion::OUT);
        animate(&b, e as f32 * u, motion::FAST, motion::OUT);
    });
    let place = move |s: i32, e: i32| {
        let n = total() as i32;
        let (s, e) = (s.clamp(0, n - 1), e.clamp(1, n));
        let to = if s < e { (s as u32, e as u32) } else { span.get_untracked() };
        span.set(to);
        let u = unit();
        animate(&a, to.0 as f32 * u, motion::FAST, motion::OUT);
        animate(&b, to.1 as f32 * u, motion::FAST, motion::OUT);
        cx.emit(LoopBraceEvent::Change(to.0, to.1));
    };
    let nudge = move |part: Part, by: i32| {
        let (s, e) = span.get_untracked();
        let (s, e) = (s as i32, e as i32);
        match part {
            Part::In => place(s + by, e),
            Part::Out => place(s, e + by),
            Part::Body => {
                let by = by.clamp(-s, total() as i32 - e);
                place(s + by, e + by)
            }
        }
    };
    let focus = signal(None::<Part>);
    effect(move || {
        let Some(part) = focus.get() else {
            return;
        };
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys, move |_| nudge(part, 1));
        on_key_with("left", keys, move |_| nudge(part, -1));
    });
    let bars = move || fill(&word(2), &[("start", &(span.get().0 + 1).to_string()), ("end", &span.get().1.to_string())]);
    let length = move || fill(&word(3), &[("n", &(span.get().1 - span.get().0).to_string())]);
    let spoken = move |now: u32| Some(nsh_core::AccessibilityValue { min: Some(1.0), max: Some(total() as f32), now: Some(now as f32), text: Some(format!("{} {}", bars(), length()).trim().to_string().into()), ..Default::default() });
    let ruler = canvas(move || {
        let (w, h, n) = (wide.get(), tall().0, total());
        (1..n).fold(Painter::new().stroke_color(paint(color::input())).line_width(stroke::BORDER.0), |p, k| {
            let x = k as f32 * w / n as f32;
            let tick = if k % EVERY == 0 { h } else { space::S2.0 };
            p.begin_path().move_to(x, h - tick).line_to(x, h).stroke()
        })
    })
    .absolute()
    .inset(space::S0);
    let numbers = move || {
        let (n, u) = (total(), unit());
        let number = move |k: u32| typeset(text((k + 1).to_string()), text::CAPTION).absolute().left(px(k as f32 * u) + space::S1_5).top(space::S1).tabular_nums().text_color(color::muted_foreground);
        view().absolute().inset(space::S0).children((0..n).step_by(EVERY as usize).map(number)).into_element()
    };
    let handle = move |part: Part, value: AnimatedValue| {
        let first = part == Part::In;
        let grip = view().w(stroke::LINE).h(space::S3).rounded(radius::FULL).bg(color::primary_foreground);
        let handle = steps(state_transition(view()), move |by| nudge(part, by as i32))
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .label(move || Some(word(usize::from(!first))).filter(|w| !w.is_empty()).unwrap_or_else(|| props.label.get()))
            .accessibility_value(move || spoken(if first { span.get().0 + 1 } else { span.get().1 }))
            .on_focus(move || focus.set(Some(part)))
            .on_blur(move || focus.set(None))
            .absolute()
            .top(space::S0)
            .bottom(space::S0)
            .left(if first { space::S0 } else { -HANDLE })
            .w(HANDLE)
            .items_center()
            .justify_center()
            .bg(color::primary)
            .cursor(Cursor::EwResize)
            .hit_slop(move || touch_slop(nsh_core::Size::new(HANDLE, tall())))
            .bind_transform(TransformKind::TranslateX, &value.add(&shift))
            .pan_values(Some(&value), None)
            .on_pan_end(move |e: &PanEvent| {
                let (s, en) = span.get_untracked();
                let bar = (e.value_x.expect("a loop handle's pan binds X") / unit().max(1.0)).round() as i32;
                if first { place(bar, en as i32) } else { place(s as i32, bar) }
            })
            .focus_visible(ringed)
            .child(grip);
        if first { handle.rounded_l(radius::MD) } else { handle.rounded_r(radius::MD) }
    };
    let body = move || {
        let w = wide.get().max(1.0);
        steps(state_transition(view()), move |by| nudge(Part::Body, by as i32))
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .label(props.label)
            .accessibility_value(move || spoken(span.get().0 + 1))
            .on_focus(move || focus.set(Some(Part::Body)))
            .on_blur(move || focus.set(None))
            .absolute()
            .left(space::S0)
            .top(space::S0)
            .bottom(space::S0)
            .w(px(w))
            .origin_left()
            .cursor(Cursor::Grab)
            .bind_transform(TransformKind::TranslateX, &a.add(&shift))
            .bind_transform(TransformKind::ScaleX, &b.sub(&a).div(w))
            .pan_values(Some(&shift), None)
            .on_pan_end(move |e: &PanEvent| {
                let bars = (e.value_x.expect("a loop body's pan binds X") / unit().max(1.0)).round() as i32;
                shift.set(0.0);
                nudge(Part::Body, bars);
            })
            .bg(|| color::primary().opacity(opacity::TINT))
            .border_y(stroke::LINE)
            .border_color(color::primary)
            .hover(|s| s.bg(|| color::primary().opacity(opacity::REST)))
            .focus_visible(|s| s.bg(|| color::primary().opacity(opacity::LOW)))
            .into_element()
    };
    let strip = view()
        .relative()
        .w_full()
        .h(move || tall() + stroke::BORDER * 2.0)
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(move || if quiet() { AdaptiveColor::TRANSPARENT } else { color::input() })
        .bg(move || if quiet() { color::muted() } else { raised() })
        .style_when(move || !quiet(), |s| s.shadow(shadow::XS))
        .on_layout(move |b: &Bounds<Points>| wide.set((b.size.width - stroke::BORDER * 2.0).0))
        .child(ruler)
        .child(dynamic(numbers))
        .child(dynamic(body))
        .child(handle(Part::In, a))
        .child(handle(Part::Out, b));
    let head = view()
        .flex_row()
        .justify_between()
        .gap(space::S3)
        .child(typeset(text(bars).number_of_lines(1), text::LABEL).tabular_nums().text_color(color::foreground))
        .child(typeset(text(length).number_of_lines(1), text::BODY).tabular_nums().text_color(color::muted_foreground));
    view().role(AccessibilityRole::Group).label(props.label).w_full().gap(space::S2).child(head).child(strip)
}
