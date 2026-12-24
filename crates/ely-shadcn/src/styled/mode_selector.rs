//! 0360 ModeSelector: a list of modes, a highlight sliding to the one in use, over a button that steps to the next.

use nsh_core::{PointerEvents, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, spring, state_transition},
    styled::{
        button::{ButtonVariant, button, height},
        form::frame,
        look::{named, nearest, ringed, told},
        text::{fill, typeset},
    },
    tokens::{color, motion, radius, space, text},
};

/// The look of a [`ModeSelector`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ModeSelectorVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`ModeSelector`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ModeSelectorProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the modes, top to bottom.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The mode in use.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The button's name, and what screen readers say for the mode in use, with `{mode}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ModeSelectorVariant>,
    /// The height of a row and of the button: 32, 36 or 40 pt.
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

/// The least width of the list.
const LEAST: Points = px(space::S16.0 * 2.5);

/// Tap a mode to take it; with one focused the up and down arrows step.
#[component]
pub fn ModeSelector(props: ModeSelectorProps, cx: Scope<ModeSelectorEvent>) -> impl IntoElement {
    let row = move || touch_height(height(props.size.get()));
    let plain = move || props.variant.get() == ModeSelectorVariant::Plain;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let told = told(props.modes);
    let row_of = move |mode: usize| told.with(|t| nearest(t, mode));
    let name = move |i: usize| props.modes.with(|m| m.get(i).cloned().unwrap_or_default());
    let mode = signal(0usize);
    effect(move || {
        let at = row_of(props.value.get() as usize);
        mode.set(told.with(|t| t.get(at).copied().unwrap_or_default()));
    });
    let place = move || row_of(mode.get()) as f32 * row().0;
    let slide = animated_value(untracked(place));
    effect(move || spring(&slide, place(), motion::SNAP));
    let pick = move |to: usize| {
        if to != mode.get_untracked() {
            mode.set(to);
            cx.emit(ModeSelectorEvent::Change(to as u32));
        }
    };
    let step = move |by: isize| {
        let modes = told.get_untracked();
        if !modes.is_empty() {
            let at = nearest(&modes, mode.get_untracked()) as isize + by;
            pick(modes[at.rem_euclid(modes.len() as isize) as usize]);
        }
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("down", keys.clone(), move |_| step(1));
        on_key_with("up", keys.clone(), move |_| step(-1));
    });
    let option = move |i: usize| {
        let on = move || mode.get() == i;
        let glow = animated_value(if untracked(on) { 1.0 } else { 0.0 });
        effect(move || animate(&glow, if on() { 1.0 } else { 0.0 }, if on() { motion::FAST } else { motion::EMPHASIS }, motion::OUT));
        state_transition(view())
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || name(i))
            .accessibility_state(move || AccessibilityState { selected: on(), ..AccessibilityState::default() })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_press(move || pick(i))
            .flex_row()
            .items_center()
            .gap(space::S2_5)
            .h(row)
            .px(space::S3)
            .rounded(radius::MD)
            .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
            .hover(|s| s.text_color(color::foreground))
            .focus_visible(ringed)
            .child(view().relative().size(space::S2).rounded(radius::FULL).bg(color::input).child(view().absolute().inset(space::S0).rounded(radius::FULL).bg(color::primary).bind_opacity(&glow)))
            .child(typeset(text(move || name(i)).number_of_lines(1), text::LABEL))
    };
    let highlight = move || view().absolute().top(space::S0).left(space::S0).right(space::S0).h(row).rounded(radius::MD).bg(color::accent).pointer_events(PointerEvents::None).bind_transform(TransformKind::TranslateY, &slide);
    let list = move || view().relative().min_w(LEAST).child(when(move || told.with(|t| !t.is_empty()), highlight)).children(told.get().into_iter().map(option)).into_element();
    frame(view(), plain)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .accessibility_value(move || told.with(|t| !t.is_empty()).then(|| nsh_core::AccessibilityValue { min: None, max: None, now: None, text: Some(fill(&word(1), &[("mode", &name(mode.get()))]).to_string().into()), ..Default::default() }))
        .w(|| Length::Auto)
        .self_start()
        .p(move || if plain() { space::S0 } else { space::S3 })
        .gap(|| space::S3)
        .child(dynamic(list))
        .child(named(move || if told.with(Vec::is_empty) { SharedString::default() } else { word(0) }, move || button().label(Prop::bind(move || word(0))).variant(ButtonVariant::Outline).size(props.size).on_press(move || step(1))))
}
