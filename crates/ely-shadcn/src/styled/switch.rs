//! 0043 Switch: a pill track whose thumb springs across as it fills, its label and help beside it.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::live_slop,
    motion::state_transition,
    styled::{
        checkbox::option_label,
        look::{dimmed, ringed, says},
        radio_group::hint,
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`Switch`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SwitchVariant {
    /// The switch before its label.
    #[default]
    Default,
    /// A settings row: the label first, the switch at the far end.
    Row,
}

/// The props of [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// What the switch turns on; screen readers name it by this.
    pub label: Prop<SharedString>,
    /// A line under the label; empty shows nothing.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The word after the switch while on.
    #[prop(default)]
    pub on: Prop<SharedString>,
    /// The word after the switch while off.
    #[prop(default)]
    pub off: Prop<SharedString>,
    /// On or off; the switch keeps what was pressed until the app sets another value.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SwitchVariant>,
    /// The track: 32 × 18, 24 × 14 or 40 × 22 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Switch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// It was pressed: the value it asks for.
    Change(bool),
}

/// The thumb's side at `size` and how far it travels.
fn thumb(size: Size) -> (Points, Points) {
    match size {
        Size::Small => (space::S3, space::S2_5),
        Size::Default => (space::S4, space::S4 - space::S0_5),
        Size::Large => (space::S5, space::S4 + space::S0_5),
    }
}

/// A press or Space flips it; the thumb springs over and the track fills over `FAST`.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let (variant, disabled) = (props.variant, props.disabled);
    let (side, travel) = thumb(props.size.get_untracked());
    let on = signal(props.checked.get_untracked());
    effect(move || on.set(props.checked.get()));
    let row = move || variant.get() == SwitchVariant::Row;
    let (wide, high) = (side + travel + stroke::BORDER * 2.0, side + stroke::BORDER * 2.0);
    let word = move || if on.get() { props.on.get() } else { props.off.get() };
    let control = nsh_base::switch()
        .checked(move || on.get())
        .disabled(disabled)
        .accessibility_label(move || Some(props.label.get()))
        .accessibility_hint(move || props.hint.with(|h| says(h).then(|| h.clone())))
        .hit_slop(move || live_slop(disabled.get(), nsh_core::Size::new(wide, high)))
        .on_change(move |next: &bool| {
            on.set(*next);
            cx.emit(SwitchEvent::Change(*next));
        })
        .group()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .disabled_style(dimmed)
        .track_style(move |s| {
            state_transition(s)
                .w(wide)
                .h(high)
                .flex_shrink(0.0)
                .flex_row()
                .items_center()
                .rounded(radius::FULL)
                .border(stroke::BORDER)
                .border_color(AdaptiveColor::TRANSPARENT)
                .shadow(shadow::XS)
                .bg(move || if on.get() { color::primary() } else { AdaptiveColor { light: color::input().light, dark: color::input().opacity(opacity::QUIET).dark } })
                .group_focus_visible(ringed)
        })
        .thumb_style(move |s| {
            s.size(side)
                .rounded(radius::FULL)
                .bg(move || AdaptiveColor { light: color::background().light, dark: if on.get() { color::primary_foreground().dark } else { color::foreground().dark } })
                .translate_x(move || if on.get() { travel } else { space::S0 })
                .transition_transform()
                .ease_spring(motion::SNAP)
        })
        .child(dynamic(move || says(&word()).then(|| typeset(text(word), text::BODY).text_color(color::muted_foreground))));
    let words = view()
        .flex_shrink(1.0)
        .gap(space::S0_5)
        .child(option_label(text(props.label), props.size, disabled))
        .child(dynamic(move || props.hint.with(|h| says(h).then(|| hint(text(h.clone()))))));
    view()
        .flex_row()
        .items_center()
        .gap(move || if row() { space::S6 } else { space::S2 })
        .style_when(row, |s| s.w_full().flex_row_reverse().justify_between())
        .child(control)
        .child(words)
}
