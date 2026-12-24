//! 0237 ImageCropper: a frame over a picture that says what stays of it, with an aspect ratio, a quarter turn and a reset.

use nsh_core::{AccessibilityValue, TransformKind, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        icon::IconGlyph,
        image::{ImageVariant, image},
        look::{either, named, ringed, says},
        segmented_control::segmented_control,
        toolbar::apart,
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke},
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
    /// The frame in shares of the picture: left, top, width, height; it keeps where it was dragged until the app sets another, shows held to its limits and reports only what a person did.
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

/// The least side of the frame as drawn: its two corners stand in areas of their own, which take a touch at their start and not at their end.
const SIDE: Points = px(REACH.0 + stroke::BORDER.0);

/// A frame: left, top, width, height.
type Rect = [f64; 4];

/// `aspect` as width over height, when it reads `W:H`.
fn ratio(aspect: &str) -> Option<f64> {
    let (w, h) = aspect.split_once(':')?;
    let (w, h) = (w.trim().parse::<f64>().ok()?, h.trim().parse::<f64>().ok()?);
    Some(w / h).filter(|r| w > 0.0 && h > 0.0 && r.is_finite() && *r > 0.0)
}

/// The app's frame, or the first one when it is not four numbers.
fn given(value: &[f64]) -> Rect {
    value.try_into().ok().filter(|rect: &Rect| rect.iter().all(|v| v.is_finite())).unwrap_or(WHOLE)
}

/// `rect` as it is reported: in whole parts, inside the picture.
fn parts(rect: Rect) -> Rect {
    let [x, y, w, h] = rect.map(|share| (share * PARTS).round());
    [x.min(PARTS - w), y.min(PARTS - h), w, h].map(|n| n / PARTS)
}

/// Where an edge at `share` of `of` points is drawn: on a whole point, so that the veils meet without a seam.
fn edge(share: f64, of: f32) -> f32 {
    (share * f64::from(of)).round() as f32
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

/// What a frame keeps to, in shares of the picture: its least width and height, and its width over its height.
#[derive(Debug, Clone, Copy)]
struct Limits {
    least: [f64; 2],
    lock: Option<f64>,
}

/// The limits on a picture of `size`: a side has room for a finger on each end, and a lock no such frame can have is the nearest one it can.
fn limits(size: (f32, f32), aspect: Option<f64>) -> Limits {
    // The next whole part, so that it is still room enough once rounded.
    let least = |of: f32| if of > 0.0 { (((f64::from(SIDE.0) / f64::from(of) * PARTS).floor() + 1.0) / PARTS).clamp(LEAST, 0.5) } else { LEAST };
    let (across, down) = (least(size.0), least(size.1));
    let shares = if size.0 > 0.0 && size.1 > 0.0 { f64::from(size.1) / f64::from(size.0) } else { 1.0 };
    Limits { least: [across, down], lock: aspect.map(|r| (r * shares).clamp(across, 1.0 / down)) }
}

/// `rect` in the shape `r`, width over height in shares: from its top left corner, further in where that leaves too little room.
fn shaped([x, y, w, _]: Rect, r: f64, [across, down]: [f64; 2]) -> Rect {
    let wide = w.min(1.0 - x).min((1.0 - y) * r).max(across).max(down * r);
    let high = wide / r;
    [x.min(1.0 - wide), y.min(1.0 - high), wide, high]
}

/// `rect` held inside the picture and to the limits.
fn held([x, y, w, h]: Rect, Limits { least: [across, down], lock }: Limits) -> Rect {
    let (w, h) = (w.clamp(across, 1.0), h.clamp(down, 1.0));
    let rect = [x.clamp(0.0, 1.0 - w), y.clamp(0.0, 1.0 - h), w, h];
    lock.map_or(rect, |r| shaped(rect, r, [across, down]))
}

/// Where the areas that take the two corners of a side from `from` to `to` start on a picture `of` points: inside it, side by side.
fn areas(from: f32, to: f32, of: f32) -> (f32, f32) {
    let (reach, middle) = (REACH.0, (from + to) / 2.0);
    let near = (from - reach / 2.0).min(middle - reach).max(0.0);
    let far = (to - reach / 2.0).max(middle).max(near + reach).min(of - reach);
    (near.min(far - reach), far)
}

/// `rect`, held to the limits, with `part` moved by `dx` and `dy`, inside the picture and the limits; a locked corner follows the axis it moves further along, from the corner across.
fn moved([x, y, w, h]: Rect, part: Part, dx: f64, dy: f64, Limits { least: [across, down], lock }: Limits) -> Rect {
    let Part::Corner { right, bottom } = part else {
        return [(x + dx).clamp(0.0, 1.0 - w), (y + dy).clamp(0.0, 1.0 - h), w, h];
    };
    let (fixed_x, fixed_y) = (if right { x } else { x + w }, if bottom { y } else { y + h });
    let (room_x, room_y) = (if right { 1.0 - fixed_x } else { fixed_x }, if bottom { 1.0 - fixed_y } else { fixed_y });
    let (wider, higher) = (if right { dx } else { -dx }, if bottom { dy } else { -dy });
    let mut wide = (w + wider).max(across).min(room_x);
    let mut high = (h + higher).max(down).min(room_y);
    if let Some(r) = lock {
        let by = if wider.abs() >= (higher * r).abs() { wider } else { higher * r };
        wide = (w + by).max(across).max(down * r).min(room_x).min(room_y * r);
        high = wide / r;
    }
    [if right { fixed_x } else { fixed_x - wide }, if bottom { fixed_y } else { fixed_y - high }, wide, high]
}

/// A drag moves the frame or a corner; the arrow keys move the one with the focus. Every line is placed by a transform.
#[component]
pub fn ImageCropper(props: ImageCropperProps, cx: Scope<ImageCropperEvent>) -> impl IntoElement {
    let rect = linked_signal(move || props.value.with(|v| given(v)));
    let size = signal((0.0_f32, 0.0_f32));
    let (aspect, turns, moving) = (signal(0_u32), signal(0_u32), signal(false));
    let (start, focused) = (stored(WHOLE), signal(None::<Part>));
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let held_to = move || limits(size.get(), props.aspects.with(|a| a.get(aspect.get() as usize).and_then(|s| ratio(s))));
    let shown = computed(move || held(rect.get(), held_to()));
    let commit = move |next: Rect| {
        let next = parts(held(next, untracked(held_to)));
        if next != parts(rect.get_untracked()) {
            rect.set(next);
            cx.emit(ImageCropperEvent::Change(next.to_vec()));
        }
    };
    effect(move || {
        let Some(part) = focused.get() else { return };
        for (key, dx, dy) in [("left", -NUDGE, 0.0), ("right", NUDGE, 0.0), ("up", 0.0, -NUDGE), ("down", 0.0, NUDGE)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| commit(moved(shown.get_untracked(), part, dx, dy, untracked(held_to))));
        }
    });
    // Where the frame's edges and thirds stand in points, its sides as shares, and where the veils over and before it end.
    let [left, top, right, bottom, wide, high, third_x, third_y, last_x, last_y, over, before, near_x, far_x, near_y, far_y, near_dx, far_dx, near_dy, far_dy]: [AnimatedValue; 20] = std::array::from_fn(|_| animated_value(0.0));
    effect(move || {
        let ([x, y, w, h], (across, down)) = (shown.get(), size.get());
        if across <= 0.0 || down <= 0.0 {
            return;
        }
        let (x0, y0, x1, y1) = (edge(x, across), edge(y, down), edge(x + w, across), edge(y + h, down));
        let third = |from: f32, to: f32, n: f32| (from + (to - from) * n / 3.0).round();
        let ((nx, fx), (ny, fy)) = (areas(x0, x1, across), areas(y0, y1, down));
        let half = REACH.0 / 2.0;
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
            (near_x, nx),
            (far_x, fx),
            (near_y, ny),
            (far_y, fy),
            (near_dx, x0 - nx - half),
            (far_dx, x1 - fx - half),
            (near_dy, y0 - ny - half),
            (far_dy, y1 - fy - half),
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
            .label(move || either(name(label), || props.label.get()))
            .accessibility_value(move || {
                let [_, _, w, h] = shown.get();
                Some(AccessibilityValue { text: Some(format!("{:.0}% × {:.0}%", w * 100.0, h * 100.0).into()), ..AccessibilityValue::default() })
            })
            .focusable(true)
            .on_focus(move || focused.set(Some(part)))
            .on_blur(move || focused.set(None))
            .claim_touches(TouchClaim::on_start())
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                start.replace(shown.get_untracked());
                moving.set(true);
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let (across, down) = size.get_untracked();
                let share = |by: Points, of: f32| f64::from(by.0) / f64::from(of.max(1.0));
                commit(moved(start.get(), part, share(e.gesture.delta.x, across), share(e.gesture.delta.y, down), untracked(held_to)));
            })
            .on_responder_release(move |_: &ResponderEvent| moving.set(false))
            .on_responder_terminate(move |_: &ResponderEvent| moving.set(false))
    };
    let corner = move |i: usize| {
        let part = CORNERS[i];
        // The area stands inside the picture; the handle in it, on the corner.
        let ((x, dx), (y, dy)) = (if i % 2 == 1 { (far_x, far_dx) } else { (near_x, near_dx) }, if i >= 2 { (far_y, far_dy) } else { (near_y, near_dy) });
        let area = move || view()
            .absolute()
            .top(space::S0)
            .left(space::S0)
            .size(REACH)
            .items_center()
            .justify_center()
            .group()
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &y)
            .child(view().size(HANDLE).rounded(radius::FULL).border(stroke::BORDER).border_color(color::border).bg(color::stage_foreground).shadow(shadow::SM).group_focus_visible(ringed).bind_transform(TransformKind::TranslateX, &dx).bind_transform(TransformKind::TranslateY, &dy));
        named(move || name(i + 1), move || holds(area(), part, i + 1))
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
        // Freed from its shape, the frame stays the one that is shown.
        let from = shown.get_untracked();
        aspect.set(i);
        commit(from);
    };
    let tools = view()
        .flex_row()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap(space::S4)
        .child(dynamic(move || {
            props.aspects.with(|a| a.iter().any(|a| says(a))).then(|| segmented_control().label(props.label).items(props.aspects).value(aspect).size(Size::Small).on_change(move |i: &u32| choose(*i)))
        }))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .max_w(relative(1.0))
                .gap_x(space::S2)
                .gap_y(apart(size::CONTROL_SMALL))
                .child(named(move || name(5), move || button().label(Prop::bind(move || name(5))).icon(IconGlyph::Turn).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || turn((turns.get_untracked() + 1) % 4, turned.get() + QUARTER))))
                .child(named(move || name(6), move || button().label(Prop::bind(move || name(6))).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || {
                    aspect.set(0);
                    turn(0, (turned.get() / TURN).round() * TURN);
                    commit(WHOLE);
                }))),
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
    fn a_shaped_frame_has_its_shape_inside_the_picture_and_room_for_a_finger() {
        for size in [(0.0, 0.0), (320.0, 240.0), (640.0, 480.0)] {
            for aspect in [1e308, 1e-308, 1.0, 16.0 / 9.0, 0.5] {
                let Limits { least, lock } = limits(size, Some(aspect));
                let r = lock.unwrap();
                for rect in [WHOLE, [0.9, 0.9, 0.1, 0.1], [0.0, 0.0, 1.0, 1.0]] {
                    let [x, y, w, h] = shaped(rect, r, least);
                    let slack = 1e-9;
                    assert!(x >= -slack && y >= -slack && x + w <= 1.0 + slack && y + h <= 1.0 + slack, "{size:?} {aspect} {rect:?}: {x} {y} {w} {h}");
                    assert!(w >= least[0] - slack && h >= least[1] - slack && (w / h - r).abs() < 1e-6, "{size:?} {aspect} {rect:?}: {w} {h}");
                }
            }
        }
    }

    #[test]
    fn what_is_not_a_frame_is_the_first_one() {
        for value in [&[][..], &[0.0; 3], &[0.0; 5], &[0.0, 0.0, f64::NAN, 1.0], &[f64::INFINITY, 0.0, 1.0, 1.0]] {
            assert_eq!(given(value), WHOLE, "{value:?}");
        }
    }

    /// Fails unless `rect` stands inside a picture of `size` within `limits` as it is drawn, each corner's handle in an area of its own.
    fn drawn(rect: Rect, size: (f32, f32), limits: Limits, from: &str) {
        let ([x, y, w, h], slack) = (rect, 1e-9);
        assert!(x >= -slack && y >= -slack && x + w <= 1.0 + slack && y + h <= 1.0 + slack, "{from}: {rect:?}");
        assert!(w >= limits.least[0] - slack && h >= limits.least[1] - slack, "{from}: {rect:?}");
        assert!(limits.lock.is_none_or(|r| (w / h / r - 1.0).abs() < 1e-6), "{from}: {rect:?}");
        for (start, side, of) in [(x, w, size.0), (y, h, size.1)] {
            let (start, end) = (edge(start, of), edge(start + side, of));
            let (near, far) = areas(start, end, of);
            assert!(near >= 0.0 && near + REACH.0 <= far && far + REACH.0 <= of, "{from}: {start}..{end} of {of}: {near} {far}");
            // An area takes a touch at its start and not at its end; past the picture's end there is none.
            assert!((near..near + REACH.0).contains(&start) && (far..far + REACH.0).contains(&end.min(of - 0.5)), "{from}: {start}..{end} of {of}: {near} {far}");
        }
    }

    #[test]
    fn every_frame_shown_and_moved_keeps_to_the_limits() {
        let starts = [-1.0, 0.0, 0.0333, 0.2, 0.85, 0.9, 1e300];
        let sides = [-1.0, 0.0, 0.1, 0.15, 0.2, 0.7, 1.0, 1e300];
        let steps = [-2.0, -0.0123, 0.0, 0.3];
        for size in [(320.0, 240.0), (333.0, 250.0), (448.0, 336.0)] {
            for limits in [None, Some(1.0), Some(16.0 / 9.0), Some(0.5), Some(1e308), Some(1e-308)].map(|shape| limits(size, shape)) {
                for (x, w) in starts.iter().flat_map(|x| sides.map(|w| (*x, w))) {
                    for (y, h) in [(0.0, 0.1), (0.8, 0.2), (0.0333, 0.7), (1e300, 1e300)] {
                        let shown = held([x, y, w, h], limits);
                        let from = format!("{size:?} {limits:?} [{x}, {y}, {w}, {h}]");
                        drawn(shown, size, limits, &from);
                        for part in CORNERS.into_iter().chain([Part::Frame]) {
                            for (dx, dy) in steps.iter().flat_map(|dx| steps.map(|dy| (*dx, dy))) {
                                let next = held(moved(shown, part, dx, dy, limits), limits);
                                drawn(next, size, limits, &from);
                                // What was reported and given back shows the same frame.
                                let back = parts(next);
                                assert!(back[0] + back[2] <= 1.0 + 1e-9 && back[1] + back[3] <= 1.0 + 1e-9, "{from}: {back:?}");
                                drawn(held(back, limits), size, limits, &from);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_locked_corner_follows_either_axis() {
        let limits = limits((320.0, 240.0), Some(1.0));
        let start = shaped(WHOLE, limits.lock.unwrap(), limits.least);
        for (dx, dy) in [(-0.1, 0.0), (0.0, -0.1)] {
            assert!(moved(start, CORNERS[3], dx, dy, limits)[2] < start[2], "{dx} {dy}");
        }
    }
}
