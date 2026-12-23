//! 0048 PowerToggle: a square power key whose vermilion disc swells out of the glyph while on (reference image 2 0048 POWERTOGGLE).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::icon::{IconGlyph, icon},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The props of [`PowerToggle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PowerToggleProps {
    /// What screen readers call the key.
    pub label: Prop<SharedString>,
    /// The status word beside the key while on.
    #[prop(default)]
    pub on: Prop<SharedString>,
    /// The status word beside the key while off.
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// On or off; the key keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The key side: 48, 32 or 64 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`PowerToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PowerToggleEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// The key side at `size`.
fn key(size: Size) -> Points {
    match size {
        Size::Small => space::S6,
        Size::Default => space::S8,
        Size::Large => space::S9,
    }
}

/// A press or Space powers it; the disc swells over `SLOW`, the square frame fades over `BASE`, the status LED follows.
#[component]
pub fn PowerToggle(props: PowerToggleProps, cx: Scope<PowerToggleEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let at = size.get_untracked();
    let on = signal(props.checked.get_untracked());
    effect(move || on.set(props.checked.get()));
    let start = if on.get_untracked() { 1.0 } else { 0.0 };
    let (disc, frame, led) = (animated_value(start), animated_value(1.0 - start), animated_value(start));
    effect(move || {
        let lit = if on.get() { 1.0 } else { 0.0 };
        animate(&disc, lit, motion::SLOW, motion::OUT);
        animate(&frame, 1.0 - lit, motion::BASE, motion::OUT);
        animate(&led, lit, motion::FAST, motion::OUT);
    });
    let label = text::LABEL;
    view()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .child(state_transition(
            nsh_base::toggle()
                .pressed(move || on.get())
                .disabled(disabled)
                .accessibility_label(move || Some(props.label.get()))
                .on_change(move |next: &bool| {
                    on.set(*next);
                    cx.emit(PowerToggleEvent::Change(*next));
                })
                .hit_slop(touch_slop(nsh_core::Size::new(key(at), key(at))))
                .relative()
                .size(key(at))
                .items_center()
                .justify_center()
                .text_color(move || if disabled.get() { color::disabled() } else if on.get() { color::accent_foreground() } else { color::foreground() })
                .child(
                    view()
                        .absolute()
                        .left(space::S0)
                        .right(space::S0)
                        .top(space::S0)
                        .bottom(space::S0)
                        .rounded(radius::MICRO)
                        .border(stroke::BORDER)
                        .border_color(move || if disabled.get() { color::disabled() } else { color::foreground() })
                        .bind_opacity(&frame),
                )
                .child(
                    view()
                        .absolute()
                        .left(space::S0)
                        .right(space::S0)
                        .top(space::S0)
                        .bottom(space::S0)
                        .rounded(radius::PILL)
                        .bg(move || if disabled.get() { color::muted() } else { color::accent() })
                        .bind_transform(TransformKind::Scale, &disc),
                )
                .child(icon().glyph(IconGlyph::Power).size(if at == Size::Small { Size::Small } else { Size::Large }))
                .focus_visible(|s| s.text_color(color::ring)),
        ))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .child(view().size(size::ICON_SMALL / 2.0).rounded(radius::PILL).bg(color::led_off).child(view().size_full().rounded(radius::PILL).bg(color::accent).bind_transform(TransformKind::Scale, &led)))
                .child(
                    text(move || if on.get() { props.on.get() } else { props.off.get() })
                        .font_family(label.font)
                        .font_weight(FontWeight(label.weight))
                        .text_size(label.size)
                        .line_height(label.line_height)
                        .uppercase()
                        .text_color(move || if disabled.get() { color::disabled() } else { color::foreground() }),
                ),
        )
}
