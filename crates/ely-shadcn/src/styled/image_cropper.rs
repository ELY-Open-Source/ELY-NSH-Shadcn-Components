//! 0237 ImageCropper: a crop frame over the picture; the veil outside it, its edges, thirds and corner handles all ride compositor transforms as a drag or the arrow keys move it, an aspect lock, a quarter turn and a reset below (reference image 1 frame corners and crop marks, image 8 grid rules).

use nsh_core::{PointerEvents, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        image::{ImageVariant, image},
        segmented_control::segmented_control,
    },
    tokens::{color, motion, radius, space, stroke},
};

/// The look of an [`ImageCropper`]; `thirds` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageCropperVariant {
    /// The rule-of-thirds lines always drawn in the frame.
    #[default]
    Thirds,
    /// The thirds drawn only while the frame moves.
    Plain,
}

/// The props of [`ImageCropper`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageCropperProps {
    /// The picture: a URL, a file path or an `asset:/` URI.
    pub src: Prop<SharedString>,
    /// What screen readers call the aspect choice.
    pub label: Prop<SharedString>,
    /// The aspect choices: `W:H`, or a word for none.
    #[prop(default)]
    pub aspects: Prop<Vec<SharedString>>,
    /// What screen readers and the keys say: the frame, the top-left, top-right, bottom-left and bottom-right corners, rotate, reset.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The frame, as shares of the picture: left, top, width, height.
    #[prop(default = vec![0.1, 0.1, 0.8, 0.8])]
    pub value: Prop<Vec<f64>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ImageCropperVariant>,
}

/// What an [`ImageCropper`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageCropperEvent {
    /// The frame moved: left, top, width, height as shares of the picture.
    Change(Vec<f64>),
    /// The picture turned: quarter turns clockwise, 0 to 3.
    #[args(turns)]
    Rotate(u32),
}

/// The smallest frame side, a share of the picture.
const MIN: f64 = 0.1;
/// A key press moves the frame or a corner this share.
const NUDGE: f64 = 0.01;
/// The picture's width over its height.
const STAGE: f32 = 4.0 / 3.0;

/// A frame: left, top, width, height.
type Rect = [f64; 4];

/// `aspect` as width over height, when it reads `W:H`.
fn ratio(aspect: &str) -> Option<f64> {
    let (w, h) = aspect.split_once(':')?;
    let (w, h) = (w.trim().parse::<f64>().ok()?, h.trim().parse::<f64>().ok()?);
    (w > 0.0 && h > 0.0).then_some(w / h)
}

/// `rect` with corner `corner` (0 top-left, 1 top-right, 2 bottom-left, 3 bottom-right) moved by `dx`, `dy`; 4 moves it whole. Kept inside the picture, no side under [`MIN`], held to `lock` (width over height, in shares) from the fixed corner.
fn moved(rect: Rect, corner: usize, dx: f64, dy: f64, lock: Option<f64>) -> Rect {
    let [x, y, w, h] = rect;
    if corner == 4 {
        return [(x + dx).clamp(0.0, 1.0 - w), (y + dy).clamp(0.0, 1.0 - h), w, h];
    }
    let (right, bottom) = (corner % 2 == 1, corner >= 2);
    let (fx, fy) = (if right { x } else { x + w }, if bottom { y } else { y + h });
    let mx = (if right { x + w } else { x } + dx).clamp(0.0, 1.0);
    let my = (if bottom { y + h } else { y } + dy).clamp(0.0, 1.0);
    let mut nw = (mx - fx).abs().max(MIN);
    let mut nh = (my - fy).abs().max(MIN);
    if let Some(r) = lock {
        nh = (nw / r).max(MIN);
        let room = if bottom { 1.0 - fy } else { fy };
        if nh > room {
            nh = room;
            nw = nh * r;
        }
        nw = nw.min(if right { 1.0 - fx } else { fx });
        nh = nw / r;
    }
    let nx = if right { fx } else { fx - nw };
    let ny = if bottom { fy } else { fy - nh };
    [nx.clamp(0.0, 1.0 - nw), ny.clamp(0.0, 1.0 - nh), nw, nh]
}

/// Corners and the frame follow the responder and the arrow keys; every line and veil is placed by a transform.
#[component]
pub fn ImageCropper(props: ImageCropperProps, cx: Scope<ImageCropperEvent>) -> impl IntoElement {
    let rect = signal([0.1, 0.1, 0.8, 0.8]);
    effect(move || {
        if let [x, y, w, h] = props.value.get()[..] {
            rect.set([x, y, w, h]);
        }
    });
    let (size, aspect, turns, moving) = (signal((0.0_f32, 0.0_f32)), signal(0_u32), signal(0_u32), signal(false));
    let start = signal([0.0; 4]);
    let focused = signal(None::<usize>);
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let lock = move || {
        let (w, h) = size.get_untracked();
        props.aspects.with(|a| a.get(aspect.get_untracked() as usize).and_then(|s| ratio(s))).map(|r| if h > 0.0 { r * h as f64 / w as f64 } else { r })
    };
    let commit = move |next: Rect| {
        rect.set(next);
        cx.emit(ImageCropperEvent::Change(next.to_vec()));
    };
    effect(move || {
        let Some(part) = focused.get() else { return };
        for (key, dx, dy) in [("left", -NUDGE, 0.0), ("right", NUDGE, 0.0), ("up", 0.0, -NUDGE), ("down", 0.0, NUDGE)] {
            on_key_with(key, KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() }, move |_| commit(moved(rect.get_untracked(), part, dx, dy, if part == 4 { None } else { lock() })));
        }
    });
    let values: [AnimatedValue; 12] = std::array::from_fn(|_| animated_value(0.0));
    effect(move || {
        let ([x, y, w, h], (sw, sh)) = (rect.get().map(|v| v as f32), size.get());
        let at = [x * sw, y * sh, (x + w) * sw, (y + h) * sh, w, h, x * sw - sw, y * sh - sh, (x + w / 3.0) * sw, (x + w * 2.0 / 3.0) * sw, (y + h / 3.0) * sh, (y + h * 2.0 / 3.0) * sh];
        for (value, to) in values.iter().zip(at) {
            value.set(to);
        }
    });
    let [left, top, right, bottom, scale_w, scale_h, left_out, top_out, third_x1, third_x2, third_y1, third_y2] = values;
    let veil = || view().absolute().top(space::S0).left(space::S0).size_full().bg(color::inverse).opacity(0.6).pointer_events(PointerEvents::None);
    let line = |across: bool| {
        let l = view().absolute().top(space::S0).left(space::S0).bg(color::inverse_foreground).pointer_events(PointerEvents::None);
        if across { l.w_full().h(stroke::BORDER).origin_left() } else { l.h_full().w(stroke::BORDER).origin_top() }
    };
    let thirds = animated_value(0.0);
    effect(move || animate(&thirds, if moving.get() || props.variant.get() == ImageCropperVariant::Thirds { 0.7 } else { 0.0 }, motion::FAST, motion::OUT));
    let corner = move |c: usize| {
        let (tx, ty) = (if c % 2 == 1 { right } else { left }, if c >= 2 { bottom } else { top });
        view()
            .absolute()
            .top(-space::S4)
            .left(-space::S4)
            .size(touch_height(space::S8))
            .items_center()
            .justify_center()
            .accessible(true)
            .role(AccessibilityRole::Adjustable)
            .label(move || name(c + 1))
            .focusable(true)
            .bind_transform(TransformKind::TranslateX, &tx)
            .bind_transform(TransformKind::TranslateY, &ty)
            .on_focus(move || focused.set(Some(c)))
            .on_blur(move || focused.set(None))
            .claim_touches(TouchClaim::on_start())
            .keep_touches(true)
            .on_responder_grant(move |_: &ResponderEvent| {
                start.set(rect.get_untracked());
                moving.set(true);
            })
            .on_responder_move(move |e: &ResponderEvent| {
                let (sw, sh) = size.get_untracked();
                commit(moved(start.get_untracked(), c, (e.gesture.delta.x.0 / sw.max(1.0)) as f64, (e.gesture.delta.y.0 / sh.max(1.0)) as f64, lock()));
            })
            .on_responder_release(move |_: &ResponderEvent| moving.set(false))
            .on_responder_terminate(move |_: &ResponderEvent| moving.set(false))
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(view().size(space::S4).bg(color::accent).border(stroke::BORDER).border_color(color::inverse_foreground))
    };
    let picture = animated_value(0.0);
    let fit = animated_value(1.0);
    effect(move || {
        let quarter = turns.get();
        animate(&picture, quarter as f32 * std::f32::consts::FRAC_PI_2, motion::SLOW, motion::OUT);
        animate(&fit, if quarter % 2 == 1 { 1.0 / STAGE } else { 1.0 }, motion::SLOW, motion::OUT);
    });
    let stage = view()
        .relative()
        .w_full()
        .aspect_ratio(STAGE)
        .overflow_hidden()
        .rounded(radius::MICRO)
        .bg(color::inverse)
        .on_layout(move |b: &Bounds<Points>| size.set((b.size.width.0, b.size.height.0)))
        .accessible(true)
        .role(AccessibilityRole::Adjustable)
        .label(move || name(0))
        .focusable(true)
        .on_focus(move || focused.set(Some(4)))
        .on_blur(move || focused.set(None))
        .claim_touches(TouchClaim::on_start())
        .keep_touches(true)
        .on_responder_grant(move |_: &ResponderEvent| {
            start.set(rect.get_untracked());
            moving.set(true);
        })
        .on_responder_move(move |e: &ResponderEvent| {
            let (sw, sh) = size.get_untracked();
            commit(moved(start.get_untracked(), 4, (e.gesture.delta.x.0 / sw.max(1.0)) as f64, (e.gesture.delta.y.0 / sh.max(1.0)) as f64, None));
        })
        .on_responder_release(move |_: &ResponderEvent| moving.set(false))
        .on_responder_terminate(move |_: &ResponderEvent| moving.set(false))
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().size_full().bind_transform(TransformKind::Rotate, &picture).bind_transform(TransformKind::Scale, &fit).child(image().src(props.src).ratio(STAGE).variant(ImageVariant::Bleed)))
        .child(veil().bind_transform(TransformKind::TranslateY, &top_out))
        .child(veil().bind_transform(TransformKind::TranslateY, &bottom))
        .child(veil().origin_top_left().bind_transform(TransformKind::TranslateX, &left_out).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleY, &scale_h))
        .child(veil().origin_top_left().bind_transform(TransformKind::TranslateX, &right).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleY, &scale_h))
        .child(line(true).bind_transform(TransformKind::TranslateX, &left).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleX, &scale_w))
        .child(line(true).top(-stroke::BORDER).bind_transform(TransformKind::TranslateX, &left).bind_transform(TransformKind::TranslateY, &bottom).bind_transform(TransformKind::ScaleX, &scale_w))
        .child(line(false).bind_transform(TransformKind::TranslateX, &left).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleY, &scale_h))
        .child(line(false).left(-stroke::BORDER).bind_transform(TransformKind::TranslateX, &right).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleY, &scale_h))
        .child(view().absolute().inset(space::S0).bind_opacity(&thirds).pointer_events(PointerEvents::None)
            .child(line(false).w(stroke::HAIRLINE).bind_transform(TransformKind::TranslateX, &third_x1).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleY, &scale_h))
            .child(line(false).w(stroke::HAIRLINE).bind_transform(TransformKind::TranslateX, &third_x2).bind_transform(TransformKind::TranslateY, &top).bind_transform(TransformKind::ScaleY, &scale_h))
            .child(line(true).h(stroke::HAIRLINE).bind_transform(TransformKind::TranslateX, &left).bind_transform(TransformKind::TranslateY, &third_y1).bind_transform(TransformKind::ScaleX, &scale_w))
            .child(line(true).h(stroke::HAIRLINE).bind_transform(TransformKind::TranslateX, &left).bind_transform(TransformKind::TranslateY, &third_y2).bind_transform(TransformKind::ScaleX, &scale_w)))
        .children((0..4).map(corner).collect::<Vec<_>>());
    let tools = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S2)
        .child(
            segmented_control()
                .label(props.label)
                .items(props.aspects)
                .value(aspect)
                .size(Size::Small)
                .on_change(move |i: &u32| {
                    aspect.set(*i);
                    if let Some(r) = lock() {
                        let [x, y, w, _] = rect.get_untracked();
                        commit(moved([x, y, w, w / r], 3, 0.0, 0.0, Some(r)));
                    }
                }),
        )
        .child(view().flex_1())
        .child(
            button().label(Prop::bind(move || name(5))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || {
                let next = (turns.get_untracked() + 1) % 4;
                turns.set(next);
                cx.emit(ImageCropperEvent::Rotate(next));
            }),
        )
        .child(
            button().label(Prop::bind(move || name(6))).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || {
                aspect.set(0);
                turns.set(0);
                cx.emit(ImageCropperEvent::Rotate(0));
                commit([MIN, MIN, 1.0 - MIN * 2.0, 1.0 - MIN * 2.0]);
            }),
        );
    view().gap(space::S3).w_full().child(stage).child(tools)
}
