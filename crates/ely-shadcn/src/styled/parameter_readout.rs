//! 0330 ParameterReadout: the active parameter of a synth voice in a readout window; a new parameter slides its name in from the side it came from, the value bar glides, and an EDITED lamp lights while the value differs from the stored one (reference image 4 LCD window, image 2 lamps).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`ParameterReadout`]; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ParameterReadoutVariant {
    /// Accent type in an ink window.
    #[default]
    Ink,
    /// Ink type on a bone window.
    Paper,
}

/// The props of [`ParameterReadout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ParameterReadoutProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The parameter names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each parameter's value, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Each parameter's stored value, 0 to 1.
    #[prop(default)]
    pub stored: Prop<Vec<f32>>,
    /// The active parameter.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The readout with `{name}` and `{value}`, and the edited lamp's caption.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ParameterReadoutVariant>,
    /// The window width: 160, 224 or 320 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ParameterReadout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParameterReadoutEvent {
    /// Another parameter became active.
    #[args(index)]
    Select(u32),
}

/// A parameter readout: a press or the right arrow steps forward, the left arrow steps back.
#[component]
pub fn ParameterReadout(props: ParameterReadoutProps, cx: Scope<ParameterReadoutEvent>) -> impl IntoElement {
    let wide = move || match props.size.get() {
        Size::Small => space::S9.0 * 2.5,
        Size::Default => space::S9.0 * 3.5,
        Size::Large => space::S9.0 * 5.0,
    };
    let paper = move || props.variant.get() == ParameterReadoutVariant::Paper;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let (active, from) = (signal(props.value.get_untracked()), signal(0.0f32));
    effect(move || active.set(props.value.get()));
    let count = move || props.names.with(Vec::len).max(1) as i32;
    let step = move |by: i32| {
        let to = (active.get_untracked() as i32 + by).rem_euclid(count()) as u32;
        from.set(by.signum() as f32);
        active.set(to);
        cx.emit(ParameterReadoutEvent::Select(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys.clone(), move |_| step(1));
        on_key_with("left", keys.clone(), move |_| step(-1));
    });
    let at = move |list: &Vec<f32>| list.get(active.get() as usize).copied().unwrap_or_default().clamp(0.0, 1.0);
    let amount = move || props.values.with(at);
    let kept = move || props.stored.with(at);
    let edited = move || (amount() - kept()).abs() > 0.005;
    let name = move || props.names.with(|n| n.get(active.get() as usize).cloned().unwrap_or_default());
    let readout = move || word(0).replace("{name}", &name()).replace("{value}", &format!("{:.0}", amount() * 100.0));
    let (slide, level) = (animated_value(0.0), animated_value(untracked(amount)));
    effect(move || {
        active.get();
        let side = from.get_untracked();
        if side == 0.0 || reduce_motion() {
            return;
        }
        slide.set(side);
        animate(&slide, 0.0, motion::BASE, motion::OUT);
    });
    effect(move || animate(&level, amount(), motion::SLOW, motion::OUT));
    let ink = move || if paper() { color::foreground() } else { color::inverse_accent() };
    let rail = move || wide() - space::S3.0 * 2.0;
    let ruler = canvas(move || {
        let w = rail();
        let mut p = Painter::new().fill_color(nsh_core::prelude::color(if paper() { color::muted_foreground() } else { color::inverse_line() }));
        for k in 0..=10 {
            let tall = if k % 5 == 0 { space::S2.0 } else { space::S1.0 };
            p = p.fill_rect((w - stroke::HAIRLINE.0) * k as f32 / 10.0, space::S2.0 - tall, stroke::HAIRLINE.0, tall);
        }
        let x = (w - space::S2.0) * kept() + space::S1.0;
        p.stroke_color(nsh_core::prelude::color(color::destructive()))
            .line_width(stroke::HAIRLINE.0)
            .begin_path()
            .move_to(0.0, space::S2.0)
            .line_to(w, space::S2.0)
            .stroke()
            .fill_color(nsh_core::prelude::color(color::destructive()))
            .begin_path()
            .move_to(x - space::S1.0, space::S2.0)
            .line_to(x, 0.0)
            .line_to(x + space::S1.0, space::S2.0)
            .close_path()
            .fill()
    })
    .w(move || px(rail()))
    .h(space::S2);
    state_transition(view())
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || SharedString::from(format!("{} {}{}", props.label.get(), readout(), if edited() { format!(" {}", word(1)) } else { String::new() })))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || step(1))
        .self_start()
        .w(move || px(wide()))
        .min_h(touch_height(px(0.0)))
        .p(space::S3)
        .gap(space::S2)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if paper() { color::foreground() } else { color::inverse() })
        .bg(move || if paper() { color::card() } else { color::inverse() })
        .overflow_hidden()
        .focus_visible(|s| s.border_color(color::ring))
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_center()
                .child(typeset(text(readout), text::READOUT).number_of_lines(1).text_color(ink).bind_transform(TransformKind::TranslateX, &slide.interpolate(&[-1.0, 1.0], &[-space::S6.0, space::S6.0])).bind_opacity(&slide.interpolate(&[-1.0, 0.0, 1.0], &[0.0, 1.0, 0.0])))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S1)
                        .child(view().size(space::S2).rounded(radius::PILL).bg(move || if edited() { color::destructive() } else { color::led_off() }))
                        .child(typeset(text(move || word(1)), text::MICRO).text_color(move || if edited() { color::destructive() } else if paper() { color::muted_foreground() } else { color::inverse_foreground() })),
                ),
        )
        .child(
            view()
                .relative()
                .w(move || px(rail()))
                .h(space::S2)
                .overflow_hidden()
                .bg(move || if paper() { color::led_off() } else { color::inverse_line() })
                .child(view().absolute().inset(space::S0).bg(ink).bind_transform(TransformKind::TranslateX, &level.interpolate(&[0.0, 1.0], &[-rail(), 0.0]))),
        )
        .child(ruler)
}
