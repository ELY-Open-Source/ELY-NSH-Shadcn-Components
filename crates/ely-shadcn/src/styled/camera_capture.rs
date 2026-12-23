//! 0244 CameraCapture: a viewfinder over the camera feed; crop brackets and thirds or a sweeping scan window, a focus reticle that snaps to a tap, a shutter that blinks the frame white, flash and camera keys; a hatched plate when there is no feed (reference image 1 crop marks and crosshairs, image 4 transport keys).

use nsh_core::{PointerEvents, TransformKind, prelude::*};

use crate::{
    Size,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`CameraCapture`]; `photo` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CameraCaptureVariant {
    /// Crop brackets and the rule-of-thirds lines.
    #[default]
    Photo,
    /// A square scan window a vermilion line sweeps.
    Scan,
}

/// The props of [`CameraCapture`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CameraCaptureProps {
    /// What screen readers call the viewfinder.
    pub label: Prop<SharedString>,
    /// The camera feed's stream URL; empty shows the plate.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// What screen readers say and the plate: capture, switch camera, flash on, flash off, flash auto, the plate's title, its line.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The flash: 0 off, 1 on, 2 auto.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CameraCaptureVariant>,
}

/// What a [`CameraCapture`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CameraCaptureEvent {
    /// The shutter.
    Capture,
    /// The switch key.
    Switch,
    /// The flash key: 0 off, 1 on, 2 auto.
    #[args(mode)]
    Flash(u32),
    /// A tap asked to focus there: shares of the width and height.
    #[args(x, y)]
    Focus(f64, f64),
}

/// The focus reticle's side.
const RETICLE: Points = space::S9;

/// The app owns the camera; the viewfinder reports the shutter, the keys and where a tap asks to focus.
#[component]
pub fn CameraCapture(props: CameraCaptureProps, cx: Scope<CameraCaptureEvent>) -> impl IntoElement {
    let flash = signal(props.value.get_untracked() % 3);
    effect(move || flash.set(props.value.get() % 3));
    let (size, shots) = (signal((0.0_f32, 0.0_f32)), signal(0_u32));
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let live = move || props.src.with(|s| !s.is_empty());
    let scan = move || props.variant.get() == CameraCaptureVariant::Scan;
    let (fx, fy, snap, blink, sweep) = (animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0));
    effect(move || {
        let (w, h) = size.get();
        fx.set(w / 2.0);
        fy.set(h / 2.0);
    });
    effect(move || {
        if scan() && live() && !reduce_motion() {
            sweep.keyframes([Keyframe::new(0.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::PULSE * 2.0).infinite());
        } else {
            sweep.set(0.5);
        }
    });
    let bracket = |top: bool, left: bool| {
        view()
            .absolute()
            .size(space::S5)
            .border_color(color::inverse_foreground)
            .pointer_events(PointerEvents::None)
            .style_when(move || top, |s| s.top(space::S4).border_t(stroke::BORDER))
            .style_when(move || !top, |s| s.bottom(space::S4).border_b(stroke::BORDER))
            .style_when(move || left, |s| s.left(space::S4).border_l(stroke::BORDER))
            .style_when(move || !left, |s| s.right(space::S4).border_r(stroke::BORDER))
    };
    let third = |across: bool, share: f32| {
        let l = view().absolute().bg(color::inverse_foreground).opacity(0.35).pointer_events(PointerEvents::None);
        if across { l.left(space::S0).right(space::S0).h(stroke::HAIRLINE).top(move || px(size.get().1 * share)) } else { l.top(space::S0).bottom(space::S0).w(stroke::HAIRLINE).left(move || px(size.get().0 * share)) }
    };
    let window = view()
        .absolute()
        .inset(space::S0)
        .items_center()
        .justify_center()
        .pointer_events(PointerEvents::None)
        .style_when(move || !scan(), |s| s.hidden())
        .child(
            view()
                .relative()
                .size(space::S9 * 3.0)
                .border(stroke::BORDER)
                .border_color(color::inverse_foreground)
                .overflow_hidden()
                .child(view().absolute().left(space::S0).right(space::S0).top(space::S0).h(stroke::BORDER).bg(color::inverse_accent).bind_transform(TransformKind::TranslateY, &sweep.interpolate(&[0.0, 1.0], &[0.0, (space::S9 * 3.0).0]))),
        );
    let reticle = view()
        .absolute()
        .top(-RETICLE / 2.0)
        .left(-RETICLE / 2.0)
        .size(RETICLE)
        .border(stroke::HAIRLINE)
        .border_color(color::inverse_accent)
        .pointer_events(PointerEvents::None)
        .bind_transform(TransformKind::TranslateX, &fx)
        .bind_transform(TransformKind::TranslateY, &fy)
        .bind_transform(TransformKind::Scale, &snap.interpolate(&[0.0, 1.0], &[1.0, 1.4]))
        .bind_opacity(&snap.interpolate(&[0.0, 1.0], &[0.6, 1.0]))
        .style_when(scan, |s| s.hidden())
        .child(view().absolute().top(px(RETICLE.0 / 2.0 - space::S1.0)).left(px(RETICLE.0 / 2.0 - space::S1.0)).size(space::S2).border(stroke::HAIRLINE).border_color(color::inverse_accent));
    let preview = view()
        .absolute()
        .inset(space::S0)
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(props.label)
        .on_layout(move |b: &Bounds<Points>| size.set((b.size.width.0, b.size.height.0)))
        .claim_touches(TouchClaim::on_start())
        .on_responder_release(move |e: &ResponderEvent| {
            let (w, h) = size.get_untracked();
            fx.set(e.location.x.0);
            fy.set(e.location.y.0);
            if !reduce_motion() {
                snap.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
            }
            cx.emit(CameraCaptureEvent::Focus((e.location.x.0 / w.max(1.0)) as f64, (e.location.y.0 / h.max(1.0)) as f64));
        })
        .child(video(move || props.src.get().to_string()).absolute().inset(space::S0).muted(true))
        .child(view().absolute().inset(space::S0).style_when(scan, |s| s.hidden()).child(third(true, 1.0 / 3.0)).child(third(true, 2.0 / 3.0)).child(third(false, 1.0 / 3.0)).child(third(false, 2.0 / 3.0)))
        .child(bracket(true, true))
        .child(bracket(true, false))
        .child(bracket(false, true))
        .child(bracket(false, false))
        .child(window)
        .child(reticle)
        .child(view().absolute().inset(space::S0).bg(color::inverse_foreground).bind_opacity(&blink).pointer_events(PointerEvents::None))
        .style_when(move || !live(), |s| s.hidden());
    let plate = view()
        .absolute()
        .inset(space::S0)
        .items_center()
        .justify_center()
        .gap(space::S2)
        .p(space::S5)
        .style_when(live, |s| s.hidden())
        .child(icon().glyph(IconGlyph::Camera).variant(IconVariant::Muted).size(Size::Large))
        .child(typeset(text(move || name(5)), text::LABEL).text_color(color::inverse_foreground))
        .child(typeset(text(move || name(6)), text::BODY).text_center().text_color(color::inverse_line));
    let modes = [IconButtonVariant::Primary, IconButtonVariant::Accent, IconButtonVariant::Outline];
    let shutter = state_transition(nsh_base::button())
        .accessibility_label(move || Some(name(0)))
        .disabled(move || !live())
        .on_press(move || {
            shots.update(|n| *n += 1);
            if !reduce_motion() {
                blink.keyframes([Keyframe::new(0.9), Keyframe::new(0.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
            }
            cx.emit(CameraCaptureEvent::Capture);
        })
        .size(space::S9)
        .items_center()
        .justify_center()
        .rounded(radius::PILL)
        .border(stroke::BORDER * 2.0)
        .border_color(color::inverse_foreground)
        .active(|s| s.border_color(color::inverse_accent))
        .focus_visible(|s| s.border_color(color::ring))
        .child(view().size(space::S8).rounded(radius::PILL).bg(move || if live() { color::inverse_foreground() } else { color::inverse_line() }));
    let bar = view()
        .flex_row()
        .items_center()
        .justify_between()
        .px(space::S4)
        .py(space::S3)
        .bg(color::inverse)
        .child(
            view()
                .flex_1()
                .child(
                    icon_button()
                        .glyph(IconGlyph::Flash)
                        .label(Prop::bind(move || name([3, 2, 4][flash.get() as usize])))
                        .variant(move || modes[flash.get() as usize])
                        .on_press(move || {
                            let next = (flash.get_untracked() + 1) % 3;
                            flash.set(next);
                            cx.emit(CameraCaptureEvent::Flash(next));
                        }),
                ),
        )
        .child(shutter)
        .child(view().flex_1().items_end().child(icon_button().glyph(IconGlyph::Turn).label(Prop::bind(move || name(1))).variant(IconButtonVariant::Primary).on_press(move || cx.emit(CameraCaptureEvent::Switch))));
    view()
        .w_full()
        .rounded(radius::MICRO)
        .overflow_hidden()
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::inverse)
        .child(
            view()
                .relative()
                .w_full()
                .aspect_ratio(3.0 / 4.0)
                .max_h(space::S9 * 7.0)
                .child(preview)
                .child(plate)
                .child(typeset(text(move || SharedString::from(format!("{:04}", shots.get()))), text::MICRO).absolute().top(space::S2).left(space::S2).px(space::S1).bg(color::inverse).text_color(color::inverse_foreground)),
        )
        .child(bar)
}
