//! 0280 CallControls: the keys of a call (microphone, camera, screen, more) and the red end key, with the live time beside them (reference image 4 transport keys, image 7 hazard red).

use std::time::Duration;

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconGlyph, Size, icon,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`CallControls`]; `dock` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CallControlsVariant {
    /// A full-width bar: the live time on the left, the keys centered, end on the right.
    #[default]
    Dock,
    /// A compact ink capsule that floats over the video.
    Floating,
}

/// The props of [`CallControls`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CallControlsProps {
    /// What screen readers call the controls.
    pub label: Prop<SharedString>,
    /// The words: mute, unmute, camera off, camera on, share, stop sharing, end, more, live.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CallControlsVariant>,
    /// The key side: 40, 32 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`CallControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CallControlsEvent {
    /// The microphone was muted (`true`) or opened (`false`).
    #[args(on)]
    Mute(bool),
    /// The camera was turned off (`true`) or on (`false`).
    #[args(on)]
    Camera(bool),
    /// Screen sharing started (`true`) or stopped (`false`).
    #[args(on)]
    Share(bool),
    /// The end key was pressed.
    End,
    /// The more key was pressed.
    More,
}

/// `m:ss` or `h:mm:ss` for `seconds`.
fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// Call controls: a toggled key flips to ink with its glyph swapping under a quick turn, the live lamp beats with the seconds, and the end key widens to show its word on hover; a docked bar too narrow for one line sets the live time above the keys.
#[component]
pub fn CallControls(props: CallControlsProps, cx: Scope<CallControlsEvent>) -> impl IntoElement {
    let floating = move || props.variant.get() == CallControlsVariant::Floating;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let (muted, dark, sharing) = (signal(false), signal(false), signal(false));
    let elapsed = signal(0u64);
    set_interval(Duration::from_millis(motion::TICK as u64), move || elapsed.update(|s| *s += 1));
    let beat = animated_value(1.0);
    if !reduce_motion() {
        beat.keyframes([Keyframe::new(1.0), Keyframe::new(0.3), Keyframe::new(1.0)], KeyframeTiming::new(motion::TICK).infinite());
    }
    let side = move || match props.size.get() {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    };
    let toggle = move |state: Signal<bool>, glyphs: (IconGlyph, IconGlyph), words: (usize, usize), event: fn(bool) -> CallControlsEvent| {
        let turn = animated_value(0.0);
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(word(if state.get() { words.1 } else { words.0 })))
            .selected(move || state.get())
            .on_press(move || {
                let next = !state.get_untracked();
                state.set(next);
                if !reduce_motion() {
                    turn.keyframes([Keyframe::new(0.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::FAST * 2.0).easing(motion::OUT));
                }
                cx.emit(event(next));
            })
            .size(move || touch_height(side()))
            .items_center()
            .justify_center()
            .rounded(radius::KEY)
            .border(stroke::BORDER)
            .border_color(move || if floating() { color::inverse_line() } else { color::foreground() })
            .bg(move || if state.get() { if floating() { color::inverse_foreground() } else { color::foreground() } } else { AdaptiveColor::TRANSPARENT })
            .text_color(move || match (state.get(), floating()) {
                (true, true) => color::inverse(),
                (true, false) => color::background(),
                (false, true) => color::inverse_foreground(),
                (false, false) => color::foreground(),
            })
            .hover(|s| s.border_color(color::accent))
            .focus_visible(|s| s.border_color(color::ring))
            .child(view().bind_transform(TransformKind::ScaleX, &turn.interpolate(&[0.0, 1.0], &[1.0, 0.0])).child(icon().glyph(move || if state.get() { glyphs.1 } else { glyphs.0 }).size(Size::Default)))
    };
    let (open, hovered) = (animated_value(0.0), signal(false));
    effect(move || animate(&open, if hovered.get() && !floating() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let end = move || {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(word(6)))
            .on_press(move || cx.emit(CallControlsEvent::End))
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S2)
            .h(move || touch_height(side()))
            .min_w(move || touch_height(side()) * 1.5)
            .px(space::S3)
            .rounded(radius::KEY)
            .bg(color::accent)
            .text_color(color::accent_foreground)
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(icon().glyph(IconGlyph::Hangup).size(Size::Default))
            .child(when(move || !floating(), move || typeset(text(move || word(6)), text::LABEL).uppercase().text_color(color::accent_foreground).bind_opacity(&open)))
    };
    let live = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(view().size(space::S2).bg(color::accent).bind_opacity(&beat))
            .child(typeset(text(move || word(8)), text::MICRO).uppercase().text_color(move || if floating() { color::inverse_accent() } else { color::accent() }))
            .child(typeset(text(move || SharedString::from(clock(elapsed.get()))), text::READOUT).text_color(move || if floating() { color::inverse_foreground() } else { color::foreground() }))
    };
    let (room, parts) = (signal(0.0_f32), signal([0.0_f32; 3]));
    let fold = move || {
        let need = parts.with(|p| p.iter().sum::<f32>()) + space::S3.0 * 2.0 + space::S4.0 * 2.0;
        room.get() > 0.0 && room.get() < need
    };
    let measure = move |i: usize| move |b: &Bounds<Points>| if !fold() { parts.update(|p| p[i] = b.size.width.0) };
    let keys = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(toggle(muted, (IconGlyph::Mic, IconGlyph::MicOff), (0, 1), CallControlsEvent::Mute))
            .child(toggle(dark, (IconGlyph::Camera, IconGlyph::CameraOff), (2, 3), CallControlsEvent::Camera))
            .child(toggle(sharing, (IconGlyph::Screen, IconGlyph::Screen), (4, 5), CallControlsEvent::Share))
            .child(
                state_transition(nsh_base::button())
                    .accessibility_label(move || Some(word(7)))
                    .on_press(move || cx.emit(CallControlsEvent::More))
                    .size(move || touch_height(side()))
                    .items_center()
                    .justify_center()
                    .rounded(radius::KEY)
                    .text_color(move || if floating() { color::inverse_foreground() } else { color::foreground() })
                    .hover(|s| s.bg(color::muted))
                    .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                    .child(icon().glyph(IconGlyph::More).size(Size::Default)),
            )
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Toolbar)
        .label(props.label)
        .child(dynamic(move || {
            if floating() {
                view().flex_row().items_center().gap(space::S3).self_center().px(space::S3).py(space::S2).rounded(radius::PILL).bg(color::inverse).child(live()).child(keys()).child(end()).into_element()
            } else {
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(space::S3)
                    .w_full()
                    .px(space::S4)
                    .py(space::S3)
                    .border_t(stroke::BORDER)
                    .border_color(color::foreground)
                    .bg(color::card)
                    .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
                    .style_when(fold, |s| s.flex_wrap())
                    .child(live().on_layout(measure(0)).style_when(fold, |s| s.w_full()))
                    .child(keys().on_layout(measure(1)))
                    .child(end().on_layout(measure(2)))
                    .into_element()
            }
        }))
}
