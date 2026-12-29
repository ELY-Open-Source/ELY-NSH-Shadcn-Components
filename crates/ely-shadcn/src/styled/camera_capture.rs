//! 0244 CameraCapture: what a camera sees, with a shutter, a flash and the other camera, or a window to scan a code in.

use nsh_core::{ResizeMode, TransformKind, element::{Timing, linked_signal}, prelude::*};

use crate::{
    Size,
    motion::{animate, duration, state_transition},
    styled::{
        alert_dialog::compact,
        icon::{IconGlyph, icon},
        lightbox::round_button,
        look::{dimmed, either, named, ringed, says},
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`CameraCapture`]; `photo` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CameraCaptureVariant {
    /// Lines that cut the picture in thirds.
    #[default]
    Photo,
    /// A window to hold a code in, with a line that goes over it while the camera runs.
    Scan,
}

/// The props of [`CameraCapture`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CameraCaptureProps {
    /// What screen readers call the picture.
    pub label: Prop<SharedString>,
    /// The URL of the camera's stream; empty shows that there is none.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// What screen readers call the shutter, the other camera, and the flash while it is on, off and automatic; then the title and the line shown without a camera.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The flash: 0 off, 1 on, 2 automatic; the camera keeps what was pressed until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CameraCaptureVariant>,
}

/// What a [`CameraCapture`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CameraCaptureEvent {
    /// The shutter was pressed.
    Capture,
    /// The button of the other camera was pressed.
    Switch,
    /// The flash button was pressed: 0 off, 1 on, 2 automatic.
    #[args(mode)]
    Flash(u32),
    /// A press on the picture asked to focus there: shares of its width and height.
    #[args(x, y)]
    Focus(f64, f64),
}

/// The flash modes.
const MODES: u32 = 3;

/// The widest it gets, and its width over height on phones and elsewhere.
const WIDTH: f32 = 7.0 * space::S16.0;
const TALL: f32 = 3.0 / 4.0;
const WIDE: f32 = 4.0 / 3.0;

/// The side of the square that shows where it focuses, how large it starts and how strong the lines over the picture are.
const TARGET: Points = space::S16;
const START: f32 = 1.4;
const FAINT: f32 = opacity::LOW;

/// The side of the window for a code.
const WINDOW: Points = px(2.5 * space::S16.0);

/// The shares are reported to this many parts of one.
const PARTS: f64 = 1_000.0;

/// The app owns the camera: it hears the shutter, the buttons and where to focus.
#[component]
pub fn CameraCapture(props: CameraCaptureProps, cx: Scope<CameraCaptureEvent>) -> impl IntoElement {
    let flash = linked_signal(move || props.value.get() % MODES);
    let (size, shots) = (stored((0.0_f32, 0.0_f32)), signal(0_u32));
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    // Without the word for its mode the flash keeps that of the next one that has a word.
    let flashing = move || (0..MODES).map(|k| name([3, 2, 4][((flash.get() + k) % MODES) as usize])).find(|n| says(n)).unwrap_or_default();
    let live = computed(move || props.src.with(|s| says(s)));
    let (x, y, snap, seen, blink) = (animated_value(0.0), animated_value(0.0), animated_value(1.0), animated_value(0.0), animated_value(0.0));
    let heavy = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    let thirds = || {
        let line = || view().absolute().bg(|| color::stage_foreground().opacity(FAINT));
        let level = move |share: f32| line().left(space::S0).right(space::S0).h(stroke::BORDER).top(relative(share));
        let upright = move |share: f32| line().top(space::S0).bottom(space::S0).w(stroke::BORDER).left(relative(share));
        view().absolute().inset(space::S0).child(level(1.0 / 3.0)).child(level(2.0 / 3.0)).child(upright(1.0 / 3.0)).child(upright(2.0 / 3.0))
    };
    let window = || {
        let sweep = animated_value(0.5);
        if !reduce_motion() {
            sweep.keyframes([Keyframe::new(0.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::PULSE).easing(motion::STANDARD).infinite());
        }
        let mark = |top: bool, left: bool| {
            let mark = view().absolute().size(space::S6).border_color(color::stage_foreground);
            let mark = if top { mark.top(space::S0).border_t(stroke::RING) } else { mark.bottom(space::S0).border_b(stroke::RING) };
            let mark = if left { mark.left(space::S0).border_l(stroke::RING) } else { mark.right(space::S0).border_r(stroke::RING) };
            match (top, left) {
                (true, true) => mark.rounded_tl(radius::LG),
                (true, false) => mark.rounded_tr(radius::LG),
                (false, true) => mark.rounded_bl(radius::LG),
                (false, false) => mark.rounded_br(radius::LG),
            }
        };
        let travel = [space::S3.0, WINDOW.0 - space::S3.0];
        let line = view().absolute().top(space::S0).left(space::S2).right(space::S2).h(stroke::LINE).rounded(radius::FULL).bg(color::stage_foreground).bind_transform(TransformKind::TranslateY, &sweep.interpolate(&[0.0, 1.0], &travel));
        let frame = view().size(WINDOW).child(mark(true, true)).child(mark(true, false)).child(mark(false, true)).child(mark(false, false)).child(line);
        let veil = || view().flex_1().bg(color::overlay);
        // The picture is dark around it; it stands in the middle of what the buttons leave.
        let beside = view().flex_row().child(veil()).child(frame).child(veil());
        view().absolute().inset(space::S0).child(veil()).child(beside).child(veil()).child(view().h(space::S16).bg(color::overlay))
    };
    let feed = move || {
        let target = view()
            .absolute()
            .top(-TARGET / 2.0)
            .left(-TARGET / 2.0)
            .size(TARGET)
            .rounded(radius::MD)
            .border(stroke::LINE)
            .border_color(color::stage_foreground)
            .bind_opacity(&seen)
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &y)
            .bind_transform(TransformKind::Scale, &snap);
        let guides = view()
            .absolute()
            .inset(space::S0)
            .pointer_events(PointerEvents::None)
            .child(dynamic(move || if props.variant.get() == CameraCaptureVariant::Scan { window() } else { thirds() }))
            .child(target)
            .child(view().absolute().inset(space::S0).bg(color::stage_foreground).bind_opacity(&blink));
        view()
            .absolute()
            .inset(space::S0)
            .accessible(true)
            .role(AccessibilityRole::Image)
            .label(props.label)
            .on_layout(move |frame: &Bounds<Points>| _ = size.replace((frame.size.width.0, frame.size.height.0)))
            .claim_touches(TouchClaim::on_start())
            .on_responder_release(move |e: &ResponderEvent| {
                let (w, h) = size.get();
                x.set(e.location.x.0);
                y.set(e.location.y.0);
                snap.set(START);
                animate(&snap, 1.0, motion::BASE, motion::OUT);
                seen.set(1.0);
                seen.timing_with(0.0, Timing { delay_ms: motion::TICK, ..Timing::new(duration(motion::SLOW)(), motion::IN) });
                let share = |at: Points, of: f32| (f64::from(at.0) / f64::from(of.max(1.0)) * PARTS).round() / PARTS;
                cx.emit(CameraCaptureEvent::Focus(share(e.location.x, w), share(e.location.y, h)));
            })
            .child(video(move || props.src.get().to_string()).absolute().inset(space::S0).object_fit(ResizeMode::Cover).muted(true).repeat(true))
            .child(guides)
    };
    let nothing = move || {
        view()
            .absolute()
            .inset(space::S0)
            .items_center()
            .justify_center()
            .gap(space::S1)
            .px(space::S6)
            .pb(space::S16)
            .text_color(color::stage_foreground)
            .child(view().pb(space::S2).child(icon().glyph(IconGlyph::CameraOff).size(Size::Large)))
            .child(when(move || says(&name(5)), move || typeset(text(move || name(5)), text::LABEL).text_center()))
            .child(when(move || says(&name(6)), move || typeset(text(move || name(6)), text::BODY).text_center().text_color(|| color::stage_foreground().opacity(1.0 - FAINT))))
    };
    let shutter = nsh_base::button()
        .accessibility_label(move || Some(either(name(0), || props.label.get())))
        .disabled(move || !live.get())
        .on_press(move || {
            shots.update(|n| *n += 1);
            if !reduce_motion() {
                blink.set(opacity::HOVER);
                animate(&blink, 0.0, motion::SLOW, motion::OUT);
            }
            cx.emit(CameraCaptureEvent::Capture);
        })
        .group()
        .size(space::S16)
        .p(space::S1)
        .rounded(radius::FULL)
        .border(stroke::RING)
        .border_color(color::stage_foreground)
        .focus_visible(|s| ringed(s).ring_color(color::stage_foreground))
        .disabled_style(dimmed)
        .child(view().flex_1().rounded(radius::FULL).bg(color::stage_foreground).group_active(|s| s.scale(opacity::HOVER)));
    // Each mode has a shape of its own: struck out, on a fill, and with an A.
    let mode = move || dynamic(move || match flash.get() {
        0 => Some(view().absolute().w(stroke::LINE).h(space::S6).rounded(radius::FULL).bg(color::stage_foreground).rotate(Radians(-std::f32::consts::FRAC_PI_4)).into_element()),
        1 => None,
        _ => Some(typeset(text("A"), heavy).absolute().top(space::S0_5).right(space::S1_5).into_element()),
    });
    let lit = move || flash.get() == 1;
    let lamp = move || round_button(|| IconGlyph::Flash, Prop::bind(flashing), color::stage_foreground, Prop::from(false))
        .bg(move || if lit() { color::stage_foreground() } else { color::overlay() })
        .style_when(lit, |s| s.text_color(color::stage))
        .on_press(move || {
            let next = (flash.get_untracked() + 1) % MODES;
            flash.set(next);
            cx.emit(CameraCaptureEvent::Flash(next));
        })
        .child(mode());
    let other = move || round_button(|| IconGlyph::Turn, Prop::bind(move || name(1)), color::stage_foreground, Prop::from(false)).bg(color::overlay).on_press(move || cx.emit(CameraCaptureEvent::Switch));
    let count = dynamic(move || {
        (shots.get() > 0).then(|| {
            typeset(text(move || shots.get().to_string()), heavy)
                .absolute()
                .top(space::S3)
                .left(space::S3)
                .min_w(space::S6)
                .px(space::S2)
                .py(space::S1)
                .rounded(radius::FULL)
                .bg(color::overlay)
                .text_center()
                .tabular_nums()
                .text_color(color::stage_foreground)
        })
    });
    let buttons = view()
        .absolute()
        .left(space::S6)
        .right(space::S6)
        .bottom(space::S4)
        .flex_row()
        .items_center()
        .justify_between()
        .pointer_events(PointerEvents::BoxNone)
        .child(named(flashing, lamp))
        .child(state_transition(shutter))
        .child(named(move || name(1), other));
    let picture = view()
        .relative()
        .w_full()
        .aspect_ratio(move || if compact() { TALL } else { WIDE })
        .rounded(radius::XL)
        .overflow_hidden()
        .bg(color::stage)
        .child(dynamic(move || if live.get() { feed() } else { nothing() }))
        .child(count)
        .child(buttons);
    // The height follows the width this gives, not the one it was offered.
    view().w_full().max_w(px(WIDTH)).child(picture)
}
