//! 0360 ModeSelector: a column of mode legends, each with an LED, beside a MODE key; each press steps to the next mode, the new LED snaps on while the old one decays like a real lamp, and a pointer slides down the column on the render thread (reference image 2 status lamps, image 4 transport keys).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        button::{ButtonVariant, button},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ModeSelector`]; `bone` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ModeSelectorVariant {
    /// Bone plate, signal lamps.
    #[default]
    Bone,
    /// Ink plate, vermilion lamps.
    Ink,
}

/// The props of [`ModeSelector`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ModeSelectorProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The mode legends, top to bottom.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The mode in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The key legend and the mode name with `{mode}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ModeSelectorVariant>,
    /// The row height: 24, 32 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ModeSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModeSelectorEvent {
    /// Another mode was chosen.
    #[args(mode)]
    Change(u32),
}

/// A mode selector: press MODE to step, tap a legend to jump; with a legend focused the up and down arrows step.
#[component]
pub fn ModeSelector(props: ModeSelectorProps, cx: Scope<ModeSelectorEvent>) -> impl IntoElement {
    let row = move || match props.size.get() {
        Size::Small => size::CONTROL_SMALL.0,
        Size::Default => size::CONTROL.0,
        Size::Large => size::CONTROL_LARGE.0,
    };
    let ink = move || props.variant.get() == ModeSelectorVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let count = move || props.modes.with(Vec::len).max(1);
    let name = move |i: usize| props.modes.with(|m| m.get(i).cloned().unwrap_or_default());
    let mode = signal(0usize);
    effect(move || mode.set((props.value.get() as usize).min(count() - 1)));
    let pointer = animated_value(0.0);
    effect(move || animate(&pointer, mode.get() as f32 * touch_height(px(row())).0, motion::BASE, motion::OUT));
    let pick = move |to: usize| {
        let to = to % count();
        if to != mode.get_untracked() {
            mode.set(to);
            cx.emit(ModeSelectorEvent::Change(to as u32));
        }
    };
    let lit = move || if ink() { color::accent() } else { color::signal() };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("down", keys.clone(), move |_| pick(mode.get_untracked() + 1));
        on_key_with("up", keys.clone(), move |_| pick(mode.get_untracked() + count() - 1));
    });
    let legend = move |i: usize| {
        let glow = animated_value(if mode.get_untracked() == i { 1.0 } else { 0.0 });
        effect(move || {
            let on = mode.get() == i;
            animate(&glow, if on { 1.0 } else { 0.0 }, if on { motion::FAST } else { motion::EMPHASIS }, motion::OUT);
        });
        state_transition(view())
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || name(i))
            .accessibility_state(move || AccessibilityState { selected: mode.get() == i, ..AccessibilityState::default() })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_press(move || pick(i))
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(move || touch_height(px(row())))
            .pl(space::S4)
            .pr(space::S2)
            .focus_visible(|s| s.bg(color::muted))
            .child(view().relative().size(space::S2).rounded(radius::PILL).bg(color::led_off).child(view().absolute().inset(space::S0).rounded(radius::PILL).bg(lit).bind_opacity(&glow)))
            .child(typeset(text(move || name(i)), text::LABEL).text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() }))
    };
    let column = move || {
        view()
            .relative()
            .child(
                canvas(move || {
                    let h = space::S2.0;
                    Painter::new().fill_color(nsh_core::prelude::color(lit())).begin_path().move_to(0.0, 0.0).line_to(h, h / 2.0).line_to(0.0, h).close_path().fill()
                })
                .absolute()
                .left(space::S1)
                .top(move || px(touch_height(px(row())).0 / 2.0 - space::S1.0))
                .size(space::S2)
                .bind_transform(TransformKind::TranslateY, &pointer),
            )
            .children((0..count()).map(legend))
            .into_element()
    };
    let key = button().label(Prop::bind(move || word(0))).variant(Prop::bind(move || if ink() { ButtonVariant::Accent } else { ButtonVariant::Primary })).on_press(move || pick(mode.get_untracked() + 1));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: None, max: None, now: None, text: Some(word(1).replace("{mode}", &name(mode.get())).into()), ..Default::default() }))
        .flex_row()
        .self_start()
        .items_center()
        .gap(space::S4)
        .p(space::S3)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .child(dynamic(column))
        .child(key)
}
