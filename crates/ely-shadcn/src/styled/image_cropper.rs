//! 0237 ImageCropper: a frame over a picture that says what stays of it, with an aspect ratio, a quarter turn and a reset.

use nsh_core::{AccessibilityValue, TransformKind, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        icon::IconGlyph,
        image::{ImageVariant, image},
        look::ringed,
        segmented_control::segmented_control,
    },
    tokens::{color, motion, opacity, radius, shadow, space, stroke},
};

/// The look of an [`ImageCropper`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageCropperVariant {
    /// The lines that cut the frame in thirds are always there.
    #[default]
    Default,
    /// Those lines show only while the frame moves.
    Plain,
}

/// The props of [`ImageCropper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageCropperProps {
    /// The picture: a URL, a file path or an `asset:/` URI.
    pub src: Prop<SharedString>,
    /// The label over the aspect ratios.
    pub label: Prop<SharedString>,
    /// The aspect ratios to choose from: `16:9` and the like, or a word for any.
    #[prop(default)]
    pub aspects: Prop<Vec<SharedString>>,
    /// What screen readers call the frame and its top left, top right, bottom left and bottom right corners, then the labels of the rotate and reset buttons.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The frame in shares of the picture: left, top, width, height; it keeps where it was dragged until the app sets another.
    #[prop(default = WHOLE.to_vec())]
    pub value: Prop<Vec<f64>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ImageCropperVariant>,
}

/// What an [`ImageCropper`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageCropperEvent {
    /// The frame moved: left, top, width and height in shares of the picture.
    Change(Vec<f64>),
    /// The picture was turned: how many quarters clockwise, 0 to 3.
    #[args(turns)]
    Rotate(u32),
}

/// The smallest side of the frame, a share of the picture.
const LEAST: f64 = 0.1;

/// The frame at first and after a reset.
const WHOLE: Rect = [LEAST, LEAST, 1.0 - 2.0 * LEAST, 1.0 - 2.0 * LEAST];

/// How far a key moves the frame or a corner, a share of the picture.
const NUDGE: f64 = 0.01;

/// The shares are reported to this many parts of one.
const PARTS: f64 = 10_000.0;

/// The width of the picture over its height.
const STAGE: f32 = 4.0 / 3.0;

/// A quarter turn and a whole one, in degrees.
const QUARTER: f32 = 90.0;
const TURN: f32 = 360.0;

/// The side of the area that takes a corner, and of the handle drawn in it.
const REACH: Points = space::S12;
const HANDLE: Points = space::S3;

/// A frame: left, top, width, height.
type Rect = [f64; 4];

/// `aspect` as width over height, when it reads `W:H`.
fn ratio(aspect: &str) -> Option<f64> {
    let (w, h) = aspect.split_once(':')?;
    let (w, h) = (w.trim().parse::<f64>().ok()?, h.trim().parse::<f64>().ok()?);
    Some(w / h).filter(|r| w > 0.0 && h > 0.0 && r.is_finite() && *r > 0.0)
}

/// The app's frame held inside the picture, or the first one when it is not four numbers.
fn held(value: &[f64]) -> Rect {
    let &[x, y, w, h] = value else { return WHOLE };
    if !value.iter().all(|v| v.is_finite()) {
        return WHOLE;
    }
    let (w, h) = (w.clamp(LEAST, 1.0), h.clamp(LEAST, 1.0));
    [x.clamp(0.0, 1.0 - w), y.clamp(0.0, 1.0 - h), w, h]
}

/// What a drag or a key takes hold of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Frame,
    Corner { right: bool, bottom: bool },
}

const CORNERS: [Part; 4] = [
    Part::Corner { right: false, bottom: false },
    Part::Corner { right: true, bottom: false },
    Part::Corner { right: false, bottom: true },
    Part::Corner { right: true, bottom: true },
];

/// `rect` with `part` moved by `dx` and `dy`, inside the picture, no side under `LEAST`; a corner keeps to `lock`, width over height in shares, from the corner across.
fn moved([x, y, w, h]: Rect, part: Part, dx: f64, dy: f64, lock: Option<f64>) -> Rect {
    let Part::Corner { right, bottom } = part else {
        return [(x + dx).clamp(0.0, 1.0 - w), (y + dy).clamp(0.0, 1.0 - h), w, h];
    };
    let (fixed_x, fixed_y) = (if right { x } else { x + w }, if bottom { y } else { y + h });
    let (room_x, room_y) = (if right { 1.0 - fixed_x } else { fixed_x }, if bottom { 1.0 - fixed_y } else { fixed_y });
    let mut wide = (if right { w + dx } else { w - dx }).max(LEAST).min(room_x);
    let mut high = (if bottom { h + dy } else { h - dy }).max(LEAST).min(room_y);
    if let Some(r) = lock {
        wide = wide.max(LEAST * r).min(room_x).min(room_y * r);
        high = wide / r;
    }
    [if right { fixed_x } else { fixed_x - wide }, if bottom { fixed_y } else { fixed_y - high }, wide, high]
}

/// A drag moves the frame or a corner; the arrow keys move the one with the focus. Every line is placed by a transform.
#[component]
pub fn ImageCropper(props: ImageCropperProps, cx: Scope<ImageCropperEvent>) -> impl IntoElement {
    let rect = linked_signal(move || props.value.with(|v| held(v)));
    let size = signal((0.0_f32, 0.0_f32));
    let (aspect, turns, moving) = (signal(0_u32), signal(0_u32), signal(false));
    let (start, focused) = (stored(WHOLE), signal(None::<Part>));
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let lock = move || {
        let (w, h) = size.get_untracked();
        let wanted = props.aspects.with_untracked(|a| a.get(aspect.get_untracked() as usize).and_then(|s| ratio(s)));
        wanted.map(|r| if w > 0.0 && h > 0.0 { r * f64::from(h) / f64::from(w) } else { r })
    };
    let commit = move |next: Rect| {
        let next = next.map(|share| (share * PARTS).round() / PARTS);
        if next != rect.get_untracked() {
            rect.set(next);
            cx.emit(ImageCropperEvent::Change(next.to_vec()));
        }
    };
    effect(move || {
        let Some(part) = focused.get() else { return };
        for (key, dx, dy) in [("left", -NUDGE, 0.0), ("right", NUDGE, 0.0), ("up", 0.0, -NUDGE), ("down", 0.0, NUDGE)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| commit(moved(rect.get_untracked(), part, dx, dy, lock())));
        }
    });
    // Where the frame's edges and thirds stand in points, its sides as shares, and where the veils over and before it end.
    let [left, top, right, bottom, wide, high, third_x, third_y, last_x, last_y, over, before]: [AnimatedValue; 12] = std::array::from_fn(|_| animated_value(0.0));
    effect(move || {
        let ([x, y, w, h], (across, down)) = (rect.get().map(|v| v as f32), size.get());
        if across <= 0.0 || down <= 0.0 {
            return;
        }
        // On whole points, so that the veils meet without a seam.
        let (x0, y0, x1, y1) = ((x * across).round(), (y * down).round(), ((x + w) * across).round(), ((y + h) * down).round());
        let third = |from: f32, to: f32, n: f32| (from + (to - from) * n / 3.0).round();
        let places = [
            (left, x0),
            (top, y0),
            (right, x1),
            (bottom, y1),
            (wide, (x1 - x0) / across),
            (high, (y1 - y0) / down),
            (third_x, third(x0, x1, 1.0)),
            (third_y, third(y0, y1, 1.0)),
            (last_x, third(x0, x1, 2.0)),
            (last_y, third(y0, y1, 2.0)),
            (over, y0 - down),
            (before, x0 - across),
        ];
        for (value, to) in places {
            value.set(to);
        }
    });
    let veil = || view().absolute().top(space::S0).left(space::S0).size_full().origin_top_left().bg(color::overlay).pointer_events(PointerEvents::None);
    let level = move |y: AnimatedValue| {
        let line = view().absolute().top(space::S0).left(space::S0).w_full().h(stroke::BORDER).origin_left().bg(color::stage_foreground).pointer_events(PointerEvents::None);
        line.bind_transform(TransformKind::TranslateX, &left).bind_transform(TransformKind::TranslateY, &y).bind_transform(TransformKind::ScaleX, &wide)
    };
    let upright = move |x: AnimatedValue| {
        let line = view().absolute().top(space::S0).left(space::S0).h_full().w(stroke::BORDER).origin_top().bg(color::stage_foreground).pointer_events(PointerEvents::None);
        line.bind_transform(TransformKind::TranslateX, &x).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleY, &high)
    };
    let thirds = animated_value(0.0);
    effect(move || {
        let shown = moving.get() || props.variant.get() == ImageCropperVariant::Default;
        animate(&thirds, if shown { opacity::DISABLED } else { 0.0 }, motion::FAST, motion::OUT);
    });
    // `element` takes drags and keys for `part`.
    let holds = move |element: View, part: Part, label: usize| {
        element
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(move || name(label))
            .accessibility_value(move || {
                let [_, _, w, h] = rect.get();
                Some(AccessibilityValue { text: Some(format!("{:.0}% × {:.0}%", w * 100.0, h * 100.0).into()), ..AccessibilityValue::default() })
            })
            .focusable(true)
            .on_focus(move || focused.set(Some(part)))
            .on_blur(move || focused.set(None))
            .claim_touches(TouchClaim::on_start())
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                start.replace(rect.get_untracked());
                moving.set(true);
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let (across, down) = size.get_untracked();
                let share = |by: Points, of: f32| f64::from(by.0) / f64::from(of.max(1.0));
                commit(moved(start.get(), part, share(e.gesture.delta.x, across), share(e.gesture.delta.y, down), lock()));
            })
            .on_responder_release(move |_: &ResponderEvent| moving.set(false))
            .on_responder_terminate(move |_: &ResponderEvent| moving.set(false))
    };
    let corner = move |i: usize| {
        let part = CORNERS[i];
        let (x, y) = match part {
            Part::Corner { right: at_right, bottom: at_bottom } => (if at_right { right } else { left }, if at_bottom { bottom } else { top }),
            Part::Frame => (left, top),
        };
        let area = view()
            .absolute()
            .top(-REACH / 2.0)
            .left(-REACH / 2.0)
            .size(REACH)
            .items_center()
            .justify_center()
            .group()
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &y)
            .child(view().size(HANDLE).rounded(radius::FULL).border(stroke::BORDER).border_color(color::border).bg(color::stage_foreground).shadow(shadow::SM).group_focus_visible(ringed));
        holds(area, part, i + 1)
    };
    // It turns on past a whole turn, and a reset takes the shorter way back.
    let (turned, angle, fit) = (stored(0.0_f32), animated_value(0.0), animated_value(1.0));
    let turn = move |next: u32, to: f32| {
        turns.set(next);
        turned.replace(to);
        animate(&angle, to, motion::SLOW, motion::OUT);
        animate(&fit, if next % 2 == 1 { 1.0 / STAGE } else { 1.0 }, motion::SLOW, motion::OUT);
        cx.emit(ImageCropperEvent::Rotate(next));
    };
    let stage = view()
        .relative()
        .w_full()
        .aspect_ratio(STAGE)
        .rounded(radius::LG)
        .overflow_hidden()
        .bg(color::muted)
        .on_layout(move |frame: &Bounds<Points>| size.set((frame.size.width.0, frame.size.height.0)))
        .child(view().size_full().bind_transform(TransformKind::Rotate, &angle).bind_transform(TransformKind::Scale, &fit).child(image().src(props.src).ratio(STAGE).variant(ImageVariant::Bleed)))
        .child(veil().bind_transform(TransformKind::TranslateY, &over))
        .child(veil().bind_transform(TransformKind::TranslateY, &bottom))
        .child(veil().bind_transform(TransformKind::TranslateX, &before).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleY, &high))
        .child(veil().bind_transform(TransformKind::TranslateX, &right).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleY, &high))
        .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::None).bind_opacity(&thirds).child(level(third_y)).child(level(last_y)).child(upright(third_x)).child(upright(last_x)))
        .child(level(top))
        .child(level(bottom))
        .child(upright(left))
        .child(upright(right))
        .children((0..CORNERS.len()).map(corner));
    let choose = move |i: u32| {
        aspect.set(i);
        if let Some(r) = lock() {
            let [x, y, w, _] = rect.get_untracked();
            commit(moved([x, y, w, w / r], CORNERS[3], 0.0, 0.0, Some(r)));
        }
    };
    let tools = view()
        .flex_row()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap(space::S4)
        .child(dynamic(move || {
            (!props.aspects.with(Vec::is_empty)).then(|| segmented_control().label(props.label).items(props.aspects).value(aspect).size(Size::Small).on_change(move |i: &u32| choose(*i)))
        }))
        .child(
            view()
                .flex_row()
                .gap(space::S2)
                .child(button().label(Prop::bind(move || name(5))).icon(IconGlyph::Turn).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || turn((turns.get_untracked() + 1) % 4, turned.get() + QUARTER)))
                .child(button().label(Prop::bind(move || name(6))).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || {
                    aspect.set(0);
                    turn(0, (turned.get() / TURN).round() * TURN);
                    commit(WHOLE);
                })),
        );
    view().w_full().gap(space::S4).child(holds(stage, Part::Frame, 0).focus_visible(ringed)).child(tools)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_aspect_is_a_finite_ratio() {
        assert_eq!(ratio("16:9"), Some(16.0 / 9.0));
        for aspect in ["", "free", "0:1", "1:0", "-1:-1", "inf:1", "1:inf", "NaN:1", "1e300:1e-300"] {
            assert_eq!(ratio(aspect), None, "{aspect}");
        }
    }

    #[test]
    fn a_moved_frame_stays_inside_the_picture() {
        let steps = [-2.0, -0.3, -0.01, 0.0, 0.01, 0.3, 2.0];
        let frames = [WHOLE, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, LEAST, LEAST], [0.9, 0.9, LEAST, LEAST], [0.2, 0.5, 0.7, 0.3]];
        for rect in frames {
            for part in CORNERS.into_iter().chain([Part::Frame]) {
                for (dx, dy) in steps.iter().flat_map(|dx| steps.map(|dy| (*dx, dy))) {
                    for lock in [None, Some(1.0), Some(4.0 / 3.0), Some(0.5)] {
                        let [x, y, w, h] = moved(rect, part, dx, dy, lock);
                        let slack = 1e-9;
                        let inside = x >= -slack && y >= -slack && x + w <= 1.0 + slack && y + h <= 1.0 + slack;
                        assert!(inside && [x, y, w, h].iter().all(|v| v.is_finite()), "{rect:?} {part:?} {dx} {dy} {lock:?}: {x} {y} {w} {h}");
                        if lock.is_none() {
                            assert!(w >= LEAST - slack && h >= LEAST - slack, "{rect:?} {part:?} {dx} {dy}: {w} {h}");
                        }
                    }
                }
            }
        }
    }
}
