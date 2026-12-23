//! 0316 ShiftKey: a hardware shift key; holding it, or latching it with a double tap, lights the secondary legends one after another so their keys fire the second function (reference image 2 SHIFT key, image 3 silkscreen legends).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ShiftKey`]; `key` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ShiftKeyVariant {
    /// A framed bone key with secondary legends in accent.
    #[default]
    Key,
    /// An ink key with secondary legends in signal color.
    Ink,
}

/// The props of [`ShiftKey`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ShiftKeyProps {
    /// The key's legend, the latched readout, then the hint.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The secondary functions shift reveals.
    #[prop(default)]
    pub secondary: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ShiftKeyVariant>,
    /// The key height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ShiftKey`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShiftKeyEvent {
    /// Shift engaged or released.
    #[args(on)]
    Shift(bool),
    /// A secondary function key was pressed while shifted.
    #[args(index)]
    Select(u32),
}

/// A shift key: hold to shift, double tap or Enter latches; secondary keys work only while shifted.
#[component]
pub fn ShiftKey(props: ShiftKeyProps, cx: Scope<ShiftKeyEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (held, latched) = (signal(false), signal(false));
    let on = move || held.get() || latched.get();
    let was = signal(false);
    effect(move || {
        let now = on();
        if now != was.get_untracked() {
            was.set(now);
            cx.emit(ShiftKeyEvent::Shift(now));
        }
    });
    let breath = animated_value(1.0);
    effect(move || {
        if latched.get() && !reduce_motion() {
            breath.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, 0.4), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            breath.set(1.0);
        }
    });
    let ink = move || props.variant.get() == ShiftKeyVariant::Ink;
    let lit = move || if ink() { color::signal() } else { color::accent() };
    let tall = move || match props.size.get() {
        Size::Small => size::CONTROL,
        Size::Default => size::CONTROL_LARGE,
        Size::Large => space::S8,
    };
    let shift = state_transition(view())
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || word(0))
        .accessibility_state(move || AccessibilityState { selected: on(), ..AccessibilityState::default() })
        .on_press_down(move |_: &PressEvent| held.set(true))
        .on_press_up(move |_: &PressEvent| held.set(false))
        .on_press(move |e: &PressEvent| {
            if e.clicks == 0 || e.clicks == 2 {
                latched.set(!latched.get_untracked());
            }
        })
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(move || touch_height(tall()))
        .px(space::S4)
        .self_start()
        .rounded(radius::KEY)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if on() { color::foreground() } else if ink() { color::inverse() } else { color::card() })
        .text_color(move || if on() { color::background() } else if ink() { color::inverse_foreground() } else { color::foreground() })
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(icon().glyph(IconGlyph::Shift))
        .child(typeset(text(move || word(0)), text::LABEL));
    let legend = move |i: usize, name: SharedString| {
        let glow = animated_value(0.0);
        effect(move || {
            let to = if on() { 1.0 } else { 0.0 };
            if reduce_motion() {
                glow.set(to);
            } else {
                let delay = if to > 0.0 { motion::FAST * i as f32 } else { 0.0 };
                glow.keyframes([Keyframe::new(1.0 - to), Keyframe::new(to)], KeyframeTiming::new(motion::BASE).easing(motion::OUT).delay(delay));
            }
        });
        state_transition(nsh_base::button())
            .accessibility_label({
                let name = name.clone();
                move || Some(name.clone())
            })
            .disabled(move || !on())
            .on_press(move || cx.emit(ShiftKeyEvent::Select(i as u32)))
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .h(touch_height(size::CONTROL_SMALL))
            .px(space::S2)
            .rounded(radius::MICRO)
            .border(stroke::HAIRLINE)
            .border_color(color::border)
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(view().size(space::S1).bg(lit).bind_opacity(&glow))
            .child(typeset(text(name), text::MICRO).uppercase().text_color(color::muted_foreground))
            .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(lit).bind_transform(TransformKind::ScaleX, &glow))
    };
    view()
        .gap(space::S3)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S3)
                .child(shift)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S1)
                        .accessible(true)
                        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                        .child(view().size(space::S2).rounded(radius::PILL).bg(move || if latched.get() { lit() } else { color::led_off() }).bind_opacity(&breath))
                        .child(typeset(text(move || if latched.get() { word(1) } else { SharedString::default() }), text::LABEL).text_color(color::foreground)),
                ),
        )
        .child(dynamic(move || view().flex_row().flex_wrap().gap(space::S2).children(props.secondary.get().into_iter().enumerate().map(|(i, n)| legend(i, n))).into_element()))
        .child(typeset(text(move || word(2)), text::BODY).text_color(color::muted_foreground))
}
