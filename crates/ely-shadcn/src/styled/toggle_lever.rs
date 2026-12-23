//! 0311 ToggleLever: a row of bat levers in two- or three-way slots; a press throws the lever to the next position and a drag drops it in the nearest, landing with a small overshoot while its legend lights (reference image 3 key strips, image 3 silkscreen legends).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ToggleLever`]; `bat` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToggleLeverVariant {
    /// A narrow ink bat in an open slot.
    #[default]
    Bat,
    /// A full-width accent rocker in a framed slot.
    Rocker,
}

/// The props of [`ToggleLever`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToggleLeverProps {
    /// Each lever's name.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Each lever's position names, top first.
    #[prop(default)]
    pub positions: Prop<Vec<Vec<SharedString>>>,
    /// Each lever's position.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ToggleLeverVariant>,
    /// The slot pitch.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ToggleLever`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToggleLeverEvent {
    /// A lever landed in a position.
    #[args(lever, position)]
    Change(u32, u32),
}

/// Toggle levers: press or Space throws to the next position, arrows move up and down, a drag picks the nearest.
#[component]
pub fn ToggleLever(props: ToggleLeverProps, cx: Scope<ToggleLeverEvent>) -> impl IntoElement {
    let pitch = move || match props.size.get() {
        Size::Small => size::CONTROL_SMALL.0,
        Size::Default => size::CONTROL.0,
        Size::Large => size::CONTROL_LARGE.0,
    };
    let rocker = move || props.variant.get() == ToggleLeverVariant::Rocker;
    let lever = move |i: usize| {
        let names = move || props.positions.with(|p| p.get(i).cloned().unwrap_or_default());
        let count = move || names().len().max(1);
        let name = move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
        let at = signal(props.values.with_untracked(|v| v.get(i).copied().unwrap_or_default()));
        effect(move || at.set(props.values.with(|v| v.get(i).copied().unwrap_or_default())));
        let travel = animated_value(at.get_untracked() as f32 * pitch());
        let throw = move |to: usize, start: f32| {
            let to = to.min(count() - 1);
            let end = to as f32 * pitch();
            if reduce_motion() {
                travel.set(end);
            } else {
                let over = end + if end >= start { space::S1.0 } else { -space::S1.0 };
                travel.keyframes([Keyframe::new(start), Keyframe::at(0.7, over), Keyframe::new(end)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
            at.set(to as u32);
            cx.emit(ToggleLeverEvent::Change(i as u32, to as u32));
        };
        let rest = move || at.get_untracked() as f32 * pitch();
        let focused = signal(false);
        effect(move || {
            if !focused.get() {
                return;
            }
            let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
            on_key_with("up", keys.clone(), move |_| throw((at.get_untracked() as usize).saturating_sub(1), rest()));
            on_key_with("down", keys.clone(), move |_| throw(at.get_untracked() as usize + 1, rest()));
        });
        let bat = view()
            .absolute()
            .top(space::S0)
            .left(move || if rocker() { space::S0 } else { px(space::S6.0 / 2.0 - space::S2.0 / 2.0 - stroke::BORDER.0) })
            .w(move || if rocker() { px(space::S6.0 - 2.0 * stroke::BORDER.0) } else { space::S2 })
            .h(move || px(pitch() - 2.0 * stroke::BORDER.0))
            .rounded(move || if rocker() { radius::MICRO } else { radius::PILL })
            .bg(move || if rocker() { color::accent() } else { color::inverse() })
            .bind_transform(TransformKind::TranslateY, &travel)
            .child(view().absolute().left(space::S0).right(space::S0).top(space::S1).h(stroke::BORDER).bg(move || if rocker() { color::accent_foreground() } else { color::inverse_foreground() }));
        let slot = state_transition(view())
            .role(AccessibilityRole::Button)
            .focusable(true)
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .label(move || SharedString::from(format!("{}: {}", name(), names().get(at.get() as usize).cloned().unwrap_or_default())))
            .on_press(move || throw((at.get_untracked() as usize + 1) % count(), rest()))
            .pan_values(None, Some(&travel))
            .on_pan_end(move |e: &PanEvent| {
                let ended = e.value_y.expect("a lever's pan binds its travel");
                throw((ended / pitch()).round().max(0.0) as usize, ended);
            })
            .relative()
            .w(space::S6)
            .h(move || touch_height(px(pitch() * count() as f32)))
            .p(stroke::BORDER)
            .rounded(radius::MICRO)
            .border(move || if rocker() { stroke::BORDER } else { stroke::HAIRLINE })
            .border_color(color::foreground)
            .bg(color::muted)
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(
                canvas(move || {
                    let (h, mid) = (pitch() * count() as f32, space::S6.0 / 2.0 - stroke::BORDER.0);
                    let mut p = Painter::new().stroke_color(nsh_core::prelude::color(color::foreground())).line_width(stroke::HAIRLINE.0);
                    if !rocker() {
                        p = p.begin_path().move_to(mid, space::S1.0).line_to(mid, h - space::S1.0).stroke();
                    }
                    for k in 0..count() {
                        let y = (k as f32 + 0.5) * pitch();
                        p = p.begin_path().move_to(0.0, y).line_to(space::S1.0, y).stroke();
                    }
                    p
                })
                .absolute()
                .inset(space::S0),
            )
            .child(bat);
        let legends = move || {
            view()
                .children(names().into_iter().enumerate().map(|(p, label)| {
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S1)
                        .h(px(pitch()))
                        .child(view().w(space::S2).h(stroke::BORDER).bg(move || if at.get() as usize == p { color::accent() } else { color::border() }))
                        .child(typeset(text(label), text::MICRO).uppercase().text_color(move || if at.get() as usize == p { color::foreground() } else { color::muted_foreground() }))
                }))
                .into_element()
        };
        view()
            .gap(space::S2)
            .child(typeset(text(name), text::LABEL).text_color(color::foreground))
            .child(view().flex_row().gap(space::S2).child(slot).child(dynamic(legends)))
    };
    view().child(dynamic(move || view().flex_row().flex_wrap().gap(space::S5).children((0..props.labels.with(Vec::len)).map(lever)).into_element()))
}
