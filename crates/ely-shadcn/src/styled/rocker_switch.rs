//! 0047 RockerSwitch: a two-face rocker whose vermilion block slides to the lit face (reference image 2 0 | 1, OFF | ON, I / O).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{duration, state_transition},
    styled::{text::measure, text_field::caption},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`RockerSwitch`]; `accent` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RockerSwitchVariant {
    /// The lit face turns vermilion (image 2 0 | 1).
    #[default]
    Accent,
    /// The lit face turns ink (image 2 I / O).
    Ink,
}

/// The props of [`RockerSwitch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RockerSwitchProps {
    /// What the rocker turns on, shown upper case above it; screen readers name it by this.
    pub label: Prop<SharedString>,
    /// The marking of the on face (right).
    #[prop(default)]
    pub on: Prop<SharedString>,
    /// The marking of the off face (left).
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// On or off; the rocker keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The look of the lit face.
    #[prop(default)]
    pub variant: Prop<RockerSwitchVariant>,
    /// The face size: 40 × 32, 32 × 24 or 48 × 40 pt, wider where a marking needs it.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn gray with a dashed frame.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`RockerSwitch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RockerSwitchEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// The face width and height at `size`.
fn face(size: Size) -> (Points, Points) {
    match size {
        Size::Small => (size::CONTROL, size::CONTROL_SMALL),
        Size::Default => (size::CONTROL_LARGE, size::CONTROL),
        Size::Large => (space::S8, size::CONTROL_LARGE),
    }
}

/// A press or Space rocks it to the other face; the block slides over `BASE` along `OUT`.
#[component]
pub fn RockerSwitch(props: RockerSwitchProps, cx: Scope<RockerSwitchEvent>) -> impl IntoElement {
    let (variant, disabled) = (props.variant, props.disabled);
    let (least, high) = face(props.size.get_untracked());
    let mark = text::TITLE;
    let wide = signal(least);
    effect(move || {
        let word = |w: SharedString| measure(&w.to_uppercase(), mark) + space::S2.0 * 2.0;
        wide.set(px(least.0.max(word(props.on.get())).max(word(props.off.get()))));
    });
    let on = signal(props.checked.get_untracked());
    effect(move || on.set(props.checked.get()));
    let fill = move || match variant.get() {
        RockerSwitchVariant::Accent => (color::accent(), color::accent_foreground()),
        RockerSwitchVariant::Ink => (color::primary(), color::primary_foreground()),
    };
    let Easing::Bezier(x1, y1, x2, y2) = motion::OUT else {
        unreachable!("motion::OUT is a cubic Bézier")
    };
    let side = move |lit: bool, word: Prop<SharedString>| {
        text(word)
            .w(move || wide.get())
            .h_full()
            .text_center()
            .font_family(mark.font)
            .font_weight(FontWeight(mark.weight))
            .text_size(mark.size)
            .line_height(high - stroke::BORDER * 2.0)
            .uppercase()
            .transition_colors()
            .duration(duration(motion::BASE))
            .text_color(move || if disabled.get() { color::disabled() } else if on.get() == lit { fill().1 } else { color::muted_foreground() })
    };
    view()
        .gap(space::S1)
        .items_start()
        .child(caption(text(props.label).number_of_lines(1)))
        .child(state_transition(
            nsh_base::switch()
                .checked(move || on.get())
                .disabled(disabled)
                .accessibility_label(move || Some(props.label.get()))
                .on_change(move |next: &bool| {
                    on.set(*next);
                    cx.emit(RockerSwitchEvent::Change(*next));
                })
                .hit_slop(touch_slop(nsh_core::Size::new(least * 2.0, high)))
                .relative()
                .flex_row()
                .h(high)
                .rounded(radius::KEY)
                .border(stroke::BORDER)
                .border_color(move || if disabled.get() { color::disabled() } else { color::foreground() })
                .bg(color::card)
                .overflow_hidden()
                .hover(|s| s.border_color(color::foreground))
                .focus_visible(|s| s.border_color(color::ring))
                .disabled_style(|s| s.border_dashed())
                .track_style(move |s| s.absolute().left(space::S0).top(space::S0).bottom(space::S0).w(move || wide.get() * 2.0))
                .thumb_style(move |s| {
                    s.w(move || wide.get())
                        .h_full()
                        .bg(move || if disabled.get() { color::muted() } else { fill().0 })
                        .border_l(move || if on.get() { stroke::HAIRLINE } else { space::S0 })
                        .border_r(move || if on.get() { space::S0 } else { stroke::HAIRLINE })
                        .border_color(color::foreground)
                        .translate_x(move || if on.get() { wide.get() } else { space::S0 })
                        .transition_transform()
                        .duration(duration(motion::BASE))
                        .ease_bezier(x1, y1, x2, y2)
                })
                .child(side(false, props.off))
                .child(side(true, props.on)),
        ))
}
