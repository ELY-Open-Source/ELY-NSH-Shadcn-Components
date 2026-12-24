//! 0341 LoopBrace: a span of bars to repeat, held between two handles over a ruler; it snaps to the nearest bar.

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    behavior::dial::steps,
    motion::{animate, state_transition},
    styled::{
        knob::paint,
        look::{either, named, raised, ringed, says},
        text::{fill, measure, typeset},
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
    Body,
    Out,
}

/// The width of a handle.
const HANDLE: Points = space::S3;

/// Bars from one number to the next.
const EVERY: u32 = 4;

/// The room beside the bars for the handles, which stand outside the loop: a finger's width on touch screens.
fn room() -> f32 {
    touch_min().0.max(HANDLE.0)
}

/// The left edge and the width of what takes the drags of the first handle, the span and the last handle of a loop drawn from `a` to `b` on a strip `w` wide; the span's lies under the other two and takes the rest.
fn grips(a: f32, b: f32, w: f32, room: f32) -> [(f32, f32); 3] {
    let (first, last) = shifted(a, b, w, room).unwrap_or((a - room, b));
    [(first, room), (0.0, w), (last, room)]
}

/// Where the handles' grips start if they must leave their places beside the loop to leave the span `room`: moved the least, each still over the middle of its handle; `None` where they need not or cannot.
fn shifted(a: f32, b: f32, w: f32, room: f32) -> Option<(f32, f32)> {
    let free = (a - room).max(b - a).max(w - room - b);
    if free >= room || w < room * 3.0 {
        return None;
    }
    let middle = ((a + b - room) / 2.0).clamp(room, w - room * 2.0);
    let places = [(middle - room, middle + room), (room, b.max(room * 2.0)), ((a - room).min(w - room * 3.0), w - room * 2.0)];
    let over = |start: f32, handle: f32| (start..start + room).contains(&handle);
    let moved = |p: &(f32, f32)| (p.0 - (a - room)).abs() + (p.1 - b).abs();
    places.into_iter().filter(|p| over(p.0, a - HANDLE.0 / 2.0) && over(p.1, b + HANDLE.0 / 2.0)).min_by(|p, q| moved(p).total_cmp(&moved(q)))
}

/// A handle, or from anywhere else on the strip the whole loop, follows the finger; with the focus on one, Left and Right move it by a bar.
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
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let total = move || props.total.get().clamp(4, 64);
    let (span, wide) = (signal((0u32, 4u32)), signal(0.0f32));
    effect(move || {
        let (s, e) = props.values.with(|v| (v.first().copied().unwrap_or(0), v.get(1).copied().unwrap_or(4)));
        let s = s.min(total() - 1);
        span.set((s, e.clamp(s + 1, total())));
    });
    let unit = move || (wide.get() - room() * 2.0).max(0.0) / total() as f32;
    let along = move |bar: u32| room() + bar as f32 * unit();
    let (a, b, shift) = (animated_value(0.0), animated_value(0.0), animated_value(0.0));
    let grip = move |part: Part| {
        let (s, e) = span.get();
        grips(along(s), along(e), wide.get(), room())[part as usize]
    };
    // How far a part is drawn from the left edge of what takes its drags.
    let within = move |part: Part, at: AnimatedValue| {
        let left = animated_value(0.0);
        effect(move || left.set(grip(part).0));
        at.add(&shift).sub(&left)
    };
    effect(move || {
        let (s, e) = span.get();
        animate(&a, along(s), motion::FAST, motion::OUT);
        animate(&b, along(e), motion::FAST, motion::OUT);
    });
    let place = move |s: i32, e: i32| {
        let n = total() as i32;
        let (s, e) = (s.clamp(0, n - 1), e.clamp(1, n));
        let to = if s < e { (s as u32, e as u32) } else { span.get_untracked() };
        span.set(to);
        animate(&a, untracked(|| along(to.0)), motion::FAST, motion::OUT);
        animate(&b, untracked(|| along(to.1)), motion::FAST, motion::OUT);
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
    let spoken = move |now: u32| Some(nsh_core::AccessibilityValue { min: Some(1.0), max: Some(total() as f32), now: Some(now as f32), text: Some(bars()).filter(|w| says(w)).map(|w| format!("{w} {}", length()).trim_end().to_string().into()), ..Default::default() });
    let ruler = canvas(move || {
        let (h, n) = (tall().0, total());
        (1..n).fold(Painter::new().stroke_color(paint(color::input())).line_width(stroke::BORDER.0), |p, k| {
            let x = along(k);
            let tick = if k % EVERY == 0 { h } else { space::S2.0 };
            p.begin_path().move_to(x, h - tick).line_to(x, h).stroke()
        })
    })
    .absolute()
    .inset(space::S0);
    let numbers = move || {
        let n = total();
        // A handle would leave only a part of the number to read.
        let covered = move |k: u32| {
            let ((s, e), from) = (span.get(), along(k) + space::S1_5.0);
            let to = from + measure(&(k + 1).to_string(), text::CAPTION);
            [along(s) - HANDLE.0, along(e)].iter().any(|&at| from < at + HANDLE.0 && to > at)
        };
        let number = move |k: u32| typeset(text((k + 1).to_string()), text::CAPTION).style_when(move || covered(k), |s| s.hidden()).absolute().left(px(along(k)) + space::S1_5).top(space::S1).tabular_nums().text_color(color::muted_foreground);
        view().absolute().inset(space::S0).children((0..n).step_by(EVERY as usize).map(number)).into_element()
    };
    // What takes the drags of `part`; what it holds is only drawn.
    let taking = move |part: Part, value: AnimatedValue| {
        steps(state_transition(view()), move |by| nudge(part, by as i32))
            .role(AccessibilityRole::Adjustable)
            .focusable(true)
            .on_focus(move || focus.set(Some(part)))
            .on_blur(move || focus.set(None))
            .group()
            .absolute()
            .top(space::S0)
            .bottom(space::S0)
            .left(move || px(grip(part).0))
            .w(move || px(grip(part).1))
            .pan_values(Some(&value), None)
    };
    let handle = move |part: Part, value: AnimatedValue| {
        let first = part == Part::In;
        let mark = view().w(stroke::LINE).h(space::S3).rounded(radius::FULL).bg(color::primary_foreground);
        let drawn = view()
            .pointer_events(PointerEvents::None)
            .absolute()
            .top(space::S0)
            .bottom(space::S0)
            .left(if first { -HANDLE } else { space::S0 })
            .w(HANDLE)
            .items_center()
            .justify_center()
            .bg(color::primary)
            .bind_transform(TransformKind::TranslateX, &within(part, value))
            .group_focus_visible(ringed)
            .child(mark);
        taking(part, value)
            .label(move || either(word(usize::from(!first)), || props.label.get()))
            .accessibility_value(move || spoken(if first { span.get().0 + 1 } else { span.get().1 }))
            .cursor(Cursor::EwResize)
            .on_pan_end(move |e: &PanEvent| {
                let (s, en) = span.get_untracked();
                let bar = ((e.value_x.expect("a loop handle's pan binds X") - room()) / unit()).round() as i32;
                if first { place(bar, en as i32) } else { place(s as i32, bar) }
            })
            .child(if first { drawn.rounded_l(radius::MD) } else { drawn.rounded_r(radius::MD) })
    };
    let body = move || {
        let w = wide.get().max(1.0);
        let drawn = state_transition(view())
            .pointer_events(PointerEvents::None)
            .absolute()
            // Reaches a little under the handles, so that no gap shows between them.
            .left(-stroke::LINE)
            .top(space::S0)
            .bottom(space::S0)
            .w(px(w))
            .origin_left()
            .bind_transform(TransformKind::TranslateX, &within(Part::Body, a))
            .bind_transform(TransformKind::ScaleX, &b.sub(&a).add(stroke::LINE.0 * 2.0).div(w))
            .bg(|| color::primary().opacity(opacity::TINT))
            .border_y(stroke::LINE)
            .border_color(color::primary)
            .group_hover(|s| s.bg(|| color::primary().opacity(opacity::REST)))
            .group_focus_visible(|s| s.bg(|| color::primary().opacity(opacity::LOW)));
        taking(Part::Body, shift)
            .label(props.label)
            .accessibility_value(move || spoken(span.get().0 + 1))
            .cursor(Cursor::Grab)
            .on_pan_end(move |e: &PanEvent| {
                let bars = (e.value_x.expect("a loop body's pan binds X") / unit()).round() as i32;
                shift.set(0.0);
                nudge(Part::Body, bars);
            })
            .child(drawn)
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
    let head = move || view()
        .flex_row()
        .justify_between()
        .gap(space::S3)
        .child(named(bars, move || typeset(text(bars).number_of_lines(1), text::LABEL).flex_shrink(1.0).tabular_nums().text_color(color::foreground)))
        .child(named(length, move || typeset(text(length).number_of_lines(1), text::BODY).flex_shrink(1.0).tabular_nums().text_color(color::muted_foreground)));
    view().role(AccessibilityRole::Group).label(props.label).w_full().gap(space::S2).child(when(move || !word(2).is_empty() || !word(3).is_empty(), head)).child(strip)
}

#[cfg(test)]
mod tests {
    use super::{HANDLE, grips};

    /// Where not every loop leaves a finger's width for the span, its largest part is still a third of what the handles leave.
    #[test]
    fn a_narrow_strip_keeps_both_handles_whole_and_a_part_of_the_span() {
        let (room, mut least) = (44.0, u32::MAX);
        for wide in (120..=240).step_by(4).map(|w| w as f32) {
            for total in 4..=64 {
                for (s, e) in (0..total).flat_map(|s| (s + 1..=total).map(move |e| (s, e))) {
                    let along = |bar: u32| room + bar as f32 * (wide - room * 2.0) / total as f32;
                    let [first, _, last] = grips(along(s), along(e), wide, room);
                    let free = first.0.max(last.0 - first.0 - room).max(wide - last.0 - room);
                    assert!(first.0 > -0.01 && first.0 + room < last.0 + 0.01 && last.0 + room < wide + 0.01, "{s}..{e} of {total} in {wide}: {first:?} {last:?}");
                    assert!(free > (wide - room * 2.0) / 3.0 - 0.01, "{s}..{e} of {total} in {wide} leaves {free}");
                    if free < room - 0.01 {
                        assert!(wide < 163.0, "{s}..{e} of {total} in {wide} leaves {free}");
                        least = if wide == 160.0 { least.min(total) } else { least };
                    }
                }
            }
        }
        assert_eq!(least, 19, "the shortest ruler with a loop too tight for three fingers in 160 pt");
    }

    #[test]
    fn every_part_of_every_loop_takes_a_finger_of_its_own() {
        for (total, wide) in [(5, 168.0), (4, 160.0), (8, 160.0), (16, 160.0), (4, 158.0), (16, 163.0), (64, 163.0), (4, 238.0), (16, 318.0), (64, 318.0), (64, 900.0)] {
            for (s, e) in (0..total).flat_map(|s| (s + 1..=total).map(move |e| (s, e))) {
                for room in [HANDLE.0, 44.0] {
                    let along = |bar: i32| room + bar as f32 * (wide - room * 2.0) / total as f32;
                    let (a, b) = (along(s), along(e));
                    let [first, body, last] = grips(a, b, wide, room);
                    let what = format!("{s}..{e} of {total}: {first:?} {body:?} {last:?}");
                    let holds = |g: (f32, f32), x: f32| x >= g.0 && x < g.0 + g.1;
                    assert!(holds(first, a - HANDLE.0 / 2.0) && holds(last, b + HANDLE.0 / 2.0), "a handle is drawn off its grip in {what}");
                    assert!(first.0 > -0.01 && last.0 + last.1 < wide + 0.01, "off the strip: {what}");
                    assert!(first.1 >= room && last.1 >= room && first.0 + first.1 <= last.0, "narrow or shared: {what}");
                    let free = [first.0 - body.0, last.0 - (first.0 + first.1), body.0 + body.1 - (last.0 + last.1)];
                    assert!(free.iter().any(|f| *f >= room - 0.01), "no room for the span: {what}");
                }
            }
        }
    }
}
