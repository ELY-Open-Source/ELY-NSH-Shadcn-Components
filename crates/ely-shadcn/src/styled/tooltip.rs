//! 0080 Tooltip: a key whose hint shows in an ink or hairline bubble tied to it by a leader line; a press pins it, for touch screens (reference image 1 callout leaders, image 7 crosshair tags).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::{duration, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Tooltip`]'s bubble; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TooltipVariant {
    /// Ink bubble, bone type (image 7 14:32:00 tag).
    #[default]
    Ink,
    /// Card bubble in a hairline frame.
    Outline,
}

/// The props of [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// The key's legend, shown upper case.
    pub label: Prop<SharedString>,
    /// The hint.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The bubble's look.
    #[prop(default)]
    pub variant: Prop<TooltipVariant>,
    /// The key height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No key presses and no hint; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Tooltip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TooltipEvent {
    /// The key was pressed; the hint is pinned (true) or let go.
    Pin(bool),
}

/// The key height at `size`.
fn key(size: Size) -> Points {
    match size {
        Size::Small => space::S6,
        Size::Default => space::S8,
        Size::Large => space::S10,
    }
}

/// The hint shows after the pointer rests or with the keyboard focus, fading and rising over `FAST`; a press pins or lets it go.
#[component]
pub fn Tooltip(props: TooltipProps, cx: Scope<TooltipEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let pinned = signal(false);
    let ink = move || variant.get() == TooltipVariant::Ink;
    let Easing::Bezier(x1, y1, x2, y2) = motion::OUT else {
        unreachable!("motion::OUT is a cubic Bézier")
    };
    let bubble = nsh_base::tooltip()
        .open(move || pinned.get().then_some(true))
        .disabled(disabled)
        .offset(space::S2)
        .starting_class(Some(SharedString::from("opacity-0 translate-y-1")))
        .ending_class(Some(SharedString::from("opacity-0")))
        .transition()
        .duration(duration(motion::FAST))
        .ease_bezier(x1, y1, x2, y2)
        .items_center()
        .child(
            typeset(text(props.text), text::BODY)
                .max_w(space::S16 * 4.0)
                .px(space::S2)
                .py(space::S1)
                .rounded(radius::SM)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(move || if ink() { color::foreground() } else { color::card() })
                .text_color(move || if ink() { color::background() } else { color::foreground() }),
        )
        .child(view().w(stroke::BORDER).h(space::S2).bg(color::foreground));
    state_transition(nsh_base::button())
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_hint(move || Some(props.text.get()))
        .disabled(disabled)
        .on_press(move || {
            let next = !pinned.get_untracked();
            pinned.set(next);
            cx.emit(TooltipEvent::Pin(next));
        })
        .tooltip(bubble)
        .h(move || touch_height(key(size.get())))
        .flex_row()
        .items_center()
        .gap(space::S2)
        .px(space::S3)
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(move || if disabled.get() { color::muted_foreground() } else if pinned.get() { color::primary() } else { color::foreground() })
        .bg(color::card)
        .text_color(move || if disabled.get() { color::muted_foreground() } else { color::foreground() })
        .hover(|s| s.bg(color::muted))
        .focus_visible(|s| s.border_color(color::ring))
        .child(typeset(text(props.label).number_of_lines(1), text::LABEL))
        .child(view().size(space::S1).rounded(radius::FULL).bg(move || if pinned.get() { color::primary() } else { color::muted_foreground() }))
}
