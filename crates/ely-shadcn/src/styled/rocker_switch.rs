//! 0047 RockerSwitch: a switch that rocks between its off and its on half, the half pressed in shaded.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::live_slop,
    motion::{duration, spring, state_transition},
    styled::{
        button::height,
        look::{dimmed, raised, ringed},
        text::{measure, typeset},
        text_field::caption,
    },
    tokens::{color, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`RockerSwitch`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum RockerSwitchVariant {
    /// The half pressed in is shaded, its marking dark.
    #[default]
    Default,
    /// The on half lights in the primary color while on.
    Primary,
}

/// The props of [`RockerSwitch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RockerSwitchProps {
    /// What the switch turns on, above it; screen readers name it by this.
    pub label: Prop<SharedString>,
    /// The marking of the on half (right).
    #[prop(default)]
    pub on: Prop<SharedString>,
    /// The marking of the off half (left).
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// On or off; the switch keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<RockerSwitchVariant>,
    /// The height: 32, 36 or 40 pt; the halves widen with their markings.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`RockerSwitch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RockerSwitchEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// How far the rocker leans to either side, in degrees.
const LEAN: f32 = 16.0;

/// The room between the rocker and its frame.
const INSET: Points = space::S0_5;

/// A press or Space rocks it over with a spring.
#[component]
pub fn RockerSwitch(props: RockerSwitchProps, cx: Scope<RockerSwitchEvent>) -> impl IntoElement {
    let on = signal(props.checked.get_untracked());
    effect(move || on.set(props.checked.get()));
    let lit = move || on.get() && props.variant.get() == RockerSwitchVariant::Primary;
    let high = move || height(props.size.get());
    let mark = text::LABEL;
    let half = move || {
        let word = |w: Prop<SharedString>| w.with(|w| measure(w, mark)) + space::S3.0 * 2.0;
        px(high().0.max(word(props.on)).max(word(props.off)))
    };
    let rock = animated_value(if on.get_untracked() { 1.0 } else { 0.0 });
    effect(move || spring(&rock, if on.get() { 1.0 } else { 0.0 }, motion::SNAP));
    let distance = animated_value(space::S16.0 * 4.0);
    let side = move |right: bool, word: Prop<SharedString>| {
        let pressed = rock.interpolate(&[0.0, 1.0], if right { &[0.0, 1.0] } else { &[1.0, 0.0] });
        view()
            .w(half)
            .h_full()
            .items_center()
            .justify_center()
            .child(view().absolute().inset(space::S0).bg(move || if right && props.variant.get() == RockerSwitchVariant::Primary { color::primary() } else { color::muted() }).bind_opacity(&pressed))
            .child(
                typeset(text(word).number_of_lines(1), mark)
                    .transition_colors()
                    .duration(duration(motion::BASE))
                    .text_color(move || match on.get() == right {
                        true if lit() => color::primary_foreground(),
                        true => color::foreground(),
                        false => color::muted_foreground(),
                    }),
            )
    };
    let rocker = view()
        .flex_row()
        .h_full()
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(raised)
        .shadow(shadow::SM)
        .overflow_hidden()
        .bind_transform(TransformKind::Perspective, &distance)
        .bind_transform(TransformKind::RotateY, &rock.interpolate(&[0.0, 1.0], &[-LEAN, LEAN]))
        .child(side(false, props.off))
        .child(view().w(stroke::BORDER).h_full().bg(color::border))
        .child(side(true, props.on));
    view().gap(space::S2).items_start().child(caption(text(props.label).number_of_lines(1))).child(
        nsh_base::switch()
            .checked(move || on.get())
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .on_change(move |next: &bool| {
                on.set(*next);
                cx.emit(RockerSwitchEvent::Change(*next));
            })
            .hit_slop(move || live_slop(props.disabled.get(), nsh_core::Size::new(half() * 2.0, high())))
            .group()
            .disabled_style(dimmed)
            .track_style(move |s| {
                state_transition(s)
                    .h(high)
                    .p(INSET)
                    .rounded(radius::LG)
                    .border(stroke::BORDER)
                    .border_color(color::input)
                    .bg(color::muted)
                    .group_focus_visible(ringed)
            })
            .thumb_style(|s| s.h_full())
            .thumb(rocker),
    )
}
