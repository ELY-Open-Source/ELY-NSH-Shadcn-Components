//! 0080 Tooltip: a button whose hint fades in above it; a press pins the hint, for touch screens.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::duration,
    styled::{
        button::{ButtonVariant, face, height},
        look::says,
        text::typeset,
    },
    tokens::{color, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`Tooltip`]'s bubble; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TooltipVariant {
    /// The page's colors swapped.
    #[default]
    Default,
    /// A popover surface in a border.
    Outline,
}

/// The props of [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// The button's label.
    pub label: Prop<SharedString>,
    /// The hint; empty shows none.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The bubble's look.
    #[prop(default)]
    pub variant: Prop<TooltipVariant>,
    /// The button height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses and no hint.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Tooltip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TooltipEvent {
    /// A press pinned the hint (true) or let it go, or the button was disabled or it or the hint lost its words while it was pinned.
    Pin(bool),
}

/// The bubble of a hint: `words` on the text color, or on a popover with a border when it is an `outline`.
pub(crate) fn bubble(words: Prop<SharedString>, outline: impl Fn() -> bool + Copy + 'static) -> nsh_base::TooltipElement {
    let Easing::Bezier(x1, y1, x2, y2) = motion::OUT else {
        unreachable!("motion::OUT is a cubic Bézier")
    };
    nsh_base::tooltip()
        .offset(space::S1)
        .starting_class(Some(SharedString::from("opacity-0 scale-95 translate-y-1")))
        .ending_class(Some(SharedString::from("opacity-0 scale-95")))
        .transition()
        .duration(duration(motion::FAST))
        .ease_bezier(x1, y1, x2, y2)
        .child(
            typeset(text(words), text::CAPTION)
                .max_w(space::S16 * 4.0)
                .px(space::S3)
                .py(space::S1_5)
                .rounded(radius::MD)
                .border(stroke::BORDER)
                .style_when(outline, |s| s.shadow(shadow::MD))
                .border_color(move || if outline() { color::border() } else { AdaptiveColor::TRANSPARENT })
                .bg(move || if outline() { color::popover() } else { color::foreground() })
                .text_color(move || if outline() { color::popover_foreground() } else { color::background() }),
        )
}

/// The hint shows after the pointer rests or with the keyboard focus, growing in over `FAST`; a press pins or lets it go.
#[component]
pub fn Tooltip(props: TooltipProps, cx: Scope<TooltipEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let pinned = signal(false);
    let outline = move || variant.get() == TooltipVariant::Outline;
    let silent = move || props.text.with(|t| t.trim().is_empty());
    let nameless = move || !props.label.with(|l| says(l));
    // A hint pinned before the button was disabled, fell silent or lost its name does not come back with it.
    effect(move || {
        if (disabled.get() || silent() || nameless()) && pinned.get_untracked() {
            pinned.set(false);
            cx.emit(TooltipEvent::Pin(false));
        }
    });
    let bubble = bubble(props.text, outline).open(move || pinned.get().then_some(true)).disabled(move || disabled.get() || silent());
    let button = nsh_base::button()
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_hint(move || (!silent()).then(|| props.text.get()))
        .disabled(disabled)
        .on_press(move || {
            if silent() {
                return;
            }
            let next = !pinned.get_untracked();
            pinned.set(next);
            cx.emit(TooltipEvent::Pin(next));
        })
        .tooltip(bubble)
        .h(move || touch_height(height(size.get())))
        .items_center()
        .justify_center()
        .min_w(touch_min())
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .px(space::S4);
    face(button, || ButtonVariant::Outline).style_when(nameless, |s| s.hidden()).child(text(props.label).number_of_lines(1).max_w(relative(1.0)))
}
