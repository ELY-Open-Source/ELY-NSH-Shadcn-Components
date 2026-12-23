//! 0068 Truncate: a text clamped to a few lines, fading out, with a button that shows the rest.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        button::{ButtonVariant, button},
        text::typeset,
    },
    tokens::{color, space, text},
};

/// The props of [`Truncate`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TruncateProps {
    /// The text.
    pub text: Prop<SharedString>,
    /// How many lines show while it is closed, at least 1; a text no longer than that shows whole, without a button.
    #[prop(default = 2)]
    pub lines: Prop<u32>,
    /// The label of the button that opens it.
    pub more: Prop<SharedString>,
    /// The label of the button that closes it.
    pub less: Prop<SharedString>,
}

/// What a [`Truncate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TruncateEvent {
    /// It opened (`true`) or closed.
    Toggle(bool),
}

/// How much taller than the clamp a text may be before it counts as cut: layout rounds to device pixels.
const ROUNDING: f32 = 0.5;

/// Where a single line starts to fade towards its end.
const FADE: f32 = 0.6;

/// Text that narrows to the width given; the last line shown fades out while there is more of it.
#[component]
pub fn Truncate(props: TruncateProps, cx: Scope<TruncateEvent>) -> impl IntoElement {
    let open = signal(false);
    let lines = move || props.lines.get().max(1);
    let whole = signal(f32::INFINITY);
    let cut = computed(move || whole.get() > text::BODY.line_height.0 * lines() as f32 + ROUNDING);
    let folded = move || cut.get() && !open.get();
    let fade = move || {
        if !folded() {
            return Vec::<ColorStop>::new();
        }
        let start = if lines() == 1 { FADE } else { 1.0 - 1.0 / lines() as f32 };
        let shown = nsh_core::prelude::color(color::foreground());
        vec![ColorStop::from((shown, percentage(start))), ColorStop::from((shown.opacity(0.0), percentage(1.0)))]
    };
    let words = move || typeset(text(props.text), text::BODY).text_color(color::foreground);
    view()
        .items_start()
        .gap(space::S1)
        .flex_shrink(1.0)
        .min_h(auto())
        .child(
            view()
                .self_stretch()
                .relative()
                .overflow_hidden()
                .mask_linear(move || deg(if lines() == 1 { 90.0 } else { 180.0 }), fade)
                .child(words().number_of_lines(move || if open.get() { 0 } else { lines() }).text_overflow(nsh_core::EllipsizeMode::Clip))
                // The whole text, unseen, tells how much of it the clamp cuts.
                .child(
                    words()
                        .absolute()
                        .top(space::S0)
                        .left(space::S0)
                        .right(space::S0)
                        .invisible()
                        .accessibility_elements_hidden(true)
                        .on_layout(move |frame: &Bounds<Points>| whole.set(frame.size.height.0)),
                ),
        )
        .child(when(
            move || cut.get() && ![props.more, props.less].iter().any(|word| word.with(|w| w.trim().is_empty())),
            move || {
                button()
                    .label(Prop::bind(move || if open.get() { props.less.get() } else { props.more.get() }))
                    .variant(ButtonVariant::Link)
                    .size(Size::Small)
                    // The label lines up with the text, as the link look has no edge of its own.
                    .px(|| space::S0)
                    .border(space::S0)
                    .on_press(move || {
                        let next = !open.get_untracked();
                        open.set(next);
                        cx.emit(TruncateEvent::Toggle(next));
                    })
            },
        ))
}
