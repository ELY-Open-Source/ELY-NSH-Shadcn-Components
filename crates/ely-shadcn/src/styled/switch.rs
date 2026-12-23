//! 0043 Switch: a pill track whose thumb slides and fills vermilion, or a hollow track with a sliding ink dot (reference image 2 PILL TOGGLE SWITCHES).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{duration, state_transition},
    styled::{
        checkbox::option_label,
        radio_group::hint,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Switch`]; `fill` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SwitchVariant {
    /// A round thumb; the track fills vermilion while on (image 2 OFF / ON).
    #[default]
    Fill,
    /// A hollow track with a small ink dot (image 2 IDLE / ACTIVE).
    Dot,
}

/// The props of [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// What the switch turns on; screen readers name it by this, shown upper case above the track.
    pub label: Prop<SharedString>,
    /// A line under the switch; empty shows nothing.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The state word beside the track while on.
    #[prop(default)]
    pub on: Prop<SharedString>,
    /// The state word beside the track while off.
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// On or off; the switch keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SwitchVariant>,
    /// The track size: 40 × 20, 32 × 16 or 48 × 24 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses; drawn with a dashed gray track.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Switch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// The track height at `size`; the track is twice as wide.
fn track(size: Size) -> Points {
    match size {
        Size::Small => space::S4,
        Size::Default => space::S5 - space::S1,
        Size::Large => space::S5,
    }
}

/// A press or Space flips it; the thumb slides over `BASE` along `OUT` and the track fills over `FAST`.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let (variant, disabled) = (props.variant, props.disabled);
    let at = props.size.get_untracked();
    let on = signal(props.checked.get_untracked());
    effect(move || on.set(props.checked.get()));
    let dot = move || variant.get() == SwitchVariant::Dot;
    let high = track(at);
    let inset = stroke::BORDER * 2.0;
    let (inner_w, inner_h) = (high * 2.0 - inset * 2.0, high - inset * 2.0);
    let knob = move || if dot() { high / 3.0 } else { inner_h };
    let pad = move || (inner_h - knob()) / 2.0;
    let travel = move || inner_w - knob() - pad() * 2.0;
    let Easing::Bezier(x1, y1, x2, y2) = motion::OUT else {
        unreachable!("motion::OUT is a cubic Bézier")
    };
    let state = text::LABEL;
    view()
        .gap(space::S1)
        .child(option_label(text(props.label), props.size, disabled))
        .child(
            nsh_base::switch()
                .checked(move || on.get())
                .disabled(disabled)
                .accessibility_label(move || Some(props.label.get()))
                .accessibility_hint(move || props.hint.with(|h| (!h.is_empty()).then(|| h.clone())))
                .hit_slop(touch_slop(nsh_core::Size::new(high * 2.0, high)))
                .on_change(move |next: &bool| {
                    on.set(*next);
                    cx.emit(SwitchEvent::Change(*next));
                })
                .group()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .track_style(move |s| {
                    state_transition(s)
                        .w(high * 2.0)
                        .h(high)
                        .flex_shrink(0.0)
                        .flex_row()
                        .items_center()
                        .p(stroke::BORDER)
                        .rounded(radius::PILL)
                        .border(stroke::BORDER)
                        .border_color(move || if disabled.get() { color::disabled() } else if on.get() && !dot() { color::accent() } else { color::foreground() })
                        .bg(move || if on.get() && !dot() && !disabled.get() { color::accent() } else { color::card() })
                        .group_hover(|s| s.border_color(color::foreground))
                        .group_focus_visible(|s| s.border_color(color::ring))
                })
                .thumb_style(move |s| {
                    s.size(knob)
                        .ml(pad)
                        .rounded(radius::PILL)
                        .border(move || if dot() { space::S0 } else { stroke::BORDER })
                        .border_color(move || if disabled.get() { color::disabled() } else { color::foreground() })
                        .bg(move || if disabled.get() { color::disabled() } else if dot() { color::foreground() } else { color::card() })
                        .translate_x(move || if on.get() { travel() } else { space::S0 })
                        .transition_transform()
                        .duration(duration(motion::BASE))
                        .ease_bezier(x1, y1, x2, y2)
                })
                .child(
                    text(move || if on.get() { props.on.get() } else { props.off.get() })
                        .font_family(state.font)
                        .font_weight(FontWeight(state.weight))
                        .text_size(state.size)
                        .line_height(state.line_height)
                        .min_w(size::PANEL_HEADER)
                        .uppercase()
                        .text_color(move || if disabled.get() { color::disabled() } else if on.get() { color::foreground() } else { color::muted_foreground() }),
                ),
        )
        .child(dynamic(move || props.hint.with(|h| (!h.is_empty()).then(|| hint(text(h.clone()))))))
}
