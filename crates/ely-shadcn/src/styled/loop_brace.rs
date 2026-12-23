//! 0341 LoopBrace: a loop brace over a bar ruler; the in and out handles and the brace body follow the finger natively, the span is derived on the render thread, and a release snaps to the nearest bar (reference image 5 graticule, image 1 hatch).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`LoopBrace`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LoopBraceVariant {
    /// An accent brace over a bone ruler.
    #[default]
    Paper,
    /// A signal brace over an ink ruler.
    Ink,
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
    /// The in and out legends, the readout with `{start}` and `{end}`, and the length with `{n}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LoopBraceVariant>,
    /// The ruler height: 32, 48 or 64 pt.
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

/// Which part of the brace a drag or the keys move.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    In,
    Out,
    Body,
}

/// A loop brace: drag a handle or the body; with a handle or the body focused, the arrow keys move it by a bar.
#[component]
pub fn LoopBrace(props: LoopBraceProps, cx: Scope<LoopBraceEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S7.0,
        Size::Default => space::S8.0 + space::S4.0,
        Size::Large => space::S9.0,
    };
    let ink = move || props.variant.get() == LoopBraceVariant::Ink;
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
        on_key_with("right", keys.clone(), move |_| nudge(part, 1));
        on_key_with("left", keys.clone(), move |_| nudge(part, -1));
    });
    let readout = move || {
        let (s, e) = span.get();
        (word(2).replace("{start}", &(s + 1).to_string()).replace("{end}", &e.to_string()), word(3).replace("{n}", &(e - s).to_string()))
    };
    let lit = move || if ink() { color::signal() } else { color::accent() };
    let ruler = canvas(move || {
        let (w, h, n) = (wide.get(), tall(), total());
        let line = if ink() { color::inverse_foreground() } else { color::foreground() };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(line)).line_width(stroke::HAIRLINE.0).begin_path().move_to(0.0, h - stroke::HAIRLINE.0).line_to(w, h - stroke::HAIRLINE.0).stroke();
        for k in 0..=n {
            let x = (k as f32 * w / n as f32).min(w - stroke::HAIRLINE.0);
            let tick = if k % 4 == 0 { h * 0.5 } else { h * 0.25 };
            p = p.begin_path().move_to(x, h - tick).line_to(x, h).stroke();
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let numbers = move || {
        let (n, u) = (total(), unit());
        view().absolute().inset(space::S0).children((0..n).step_by(4).map(move |k| typeset(text((k + 1).to_string()), text::MICRO).absolute().left(px(k as f32 * u + space::S1.0)).top(space::S0).text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() }))).into_element()
    };
    let handle = move |part: Part, value: AnimatedValue| {
        let at = value.add(&shift);
        let legend = if part == Part::In { 0 } else { 1 };
        state_transition(view())
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .label(move || SharedString::from({
                let (at, n) = readout();
                format!("{} {at} {n}", word(legend))
            }))
            .on_focus(move || focus.set(Some(part)))
            .on_blur(move || focus.set(None))
            .absolute()
            .top(space::S0)
            .left(px(-space::S2.0))
            .w(space::S4)
            .h(move || touch_height(px(tall())))
            .items_center()
            .hit_slop(move || touch_slop(nsh_core::Size::new(space::S4, px(tall()))))
            .bind_transform(TransformKind::TranslateX, &at)
            .pan_values(Some(&value), None)
            .on_pan_end(move |e: &PanEvent| {
                let (s, en) = span.get_untracked();
                let bar = (e.value_x.expect("a brace handle's pan binds X") / unit().max(1.0)).round() as i32;
                if part == Part::In { place(bar, en as i32) } else { place(s as i32, bar) }
            })
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(view().w(stroke::FOCUS).h_full().bg(lit))
            .child(typeset(text(move || word(legend)), text::MICRO).absolute().whitespace_nowrap().top(space::S0).left(if part == Part::In { space::S3 } else { px(-space::S5.0) }).text_color(lit))
    };
    let body = move || {
        let w = wide.get().max(1.0);
        state_transition(view())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(move || SharedString::from({
            let (at, n) = readout();
            format!("{} {at} {n}", props.label.get())
        }))
        .on_focus(move || focus.set(Some(Part::Body)))
        .on_blur(move || focus.set(None))
        .absolute()
        .left(space::S0)
        .top(space::S0)
        .bottom(space::S0)
        .w(px(w))
        .origin_left()
        .bind_transform(TransformKind::TranslateX, &a.add(&shift))
        .bind_transform(TransformKind::ScaleX, &b.sub(&a).div(w))
        .pan_values(Some(&shift), None)
        .on_pan_end(move |e: &PanEvent| {
            let bars = (e.value_x.expect("a brace body's pan binds X") / unit().max(1.0)).round() as i32;
            shift.set(0.0);
            nudge(Part::Body, bars);
        })
        .bg(color::hatch)
        .border_t(stroke::FOCUS)
        .border_color(lit)
        .focus_visible(|s| s.bg(color::accent))
        .into_element()
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .justify_between()
                .child(typeset(text(move || readout().0), text::LABEL).text_color(color::foreground))
                .child(typeset(text(move || readout().1), text::LABEL).text_color(color::muted_foreground)),
        )
        .child(
            view()
                .relative()
                .w_full()
                .h(move || touch_height(px(tall())))
                .rounded(radius::KEY)
                .border(stroke::HAIRLINE)
                .border_color(color::foreground)
                .bg(move || if ink() { color::inverse() } else { color::card() })
                .on_layout(move |bounds: &Bounds<Points>| wide.set(bounds.size.width.0))
                .child(ruler)
                .child(dynamic(numbers))
                .child(dynamic(body))
                .child(handle(Part::In, a))
                .child(handle(Part::Out, b)),
        )
}
