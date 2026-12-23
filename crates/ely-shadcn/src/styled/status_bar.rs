//! 0285 StatusBar: the strip along a window's foot, the latest message at the left and labeled readouts at the right (reference image 4 LCD readouts, image 3 footer rule).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`StatusBar`]; `bar` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StatusBarVariant {
    /// Card strip under an ink rule, readouts in ink.
    #[default]
    Bar,
    /// Ink strip with light readouts, the message in signal color.
    Ink,
}

/// The props of [`StatusBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusBarProps {
    /// What screen readers call the bar.
    pub label: Prop<SharedString>,
    /// The name of each readout.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The value of each readout.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The latest message; a new one slides up and stays lit for `HOLD`.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StatusBarVariant>,
}

/// What a [`StatusBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StatusBarEvent {
    /// A readout was pressed: its index.
    #[args(index)]
    Select(u32),
}

/// A status bar: a new message rises into place and dims after a while, a readout whose value changes flashes its rule; on phones the readouts drop their names, and readouts wider than the bar scroll.
#[component]
pub fn StatusBar(props: StatusBarProps, cx: Scope<StatusBarEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == StatusBarVariant::Ink;
    let fore = move || if ink() { color::inverse_foreground() } else { color::foreground() };
    let quiet = move || if ink() { color::inverse_line() } else { color::muted_foreground() };
    let tag = move || if ink() { color::inverse_foreground() } else { color::muted_foreground() };
    let (rise, lit) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let _ = props.message.get();
        if reduce_motion() {
            return;
        }
        rise.keyframes([Keyframe::new(space::S3.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        lit.keyframes([Keyframe::new(1.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::HOLD).easing(motion::LINEAR));
    });
    let cell = move |i: usize| {
        let value = move || props.values.with(|v| v.get(i).cloned().unwrap_or_default());
        let name = move || props.items.with(|v| v.get(i).cloned().unwrap_or_default());
        let flash = animated_value(0.0);
        let first = signal(true);
        effect(move || {
            let _ = value();
            if !first.get_untracked() {
                flash.set(1.0);
                animate(&flash, 0.0, motion::SLOW, motion::OUT);
            }
            first.set(false);
        });
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(format!("{} {}", name(), value()))))
            .on_press(move || cx.emit(StatusBarEvent::Select(i as u32)))
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h_full()
            .px(space::S3)
            .border_l(stroke::HAIRLINE)
            .border_color(quiet)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(when(is_desktop, move || typeset(text(name), text::MICRO).uppercase().text_color(tag)))
            .child(typeset(text(value), text::BODY).number_of_lines(1).text_color(fore))
            .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(color::accent).bind_opacity(&flash))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Toolbar)
        .label(props.label)
        .flex_row()
        .items_center()
        .w_full()
        .h(touch_height(size::CONTROL))
        .border_t(stroke::BORDER)
        .border_color(fore)
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .flex_shrink(1.0)
                .min_w(space::S0)
                .items_center()
                .gap(space::S2)
                .px(space::S3)
                .accessible(true)
                .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
                .bind_transform(TransformKind::TranslateY, &rise)
                .child(view().size(space::S2).bg(move || if ink() { color::signal() } else { color::accent() }).bind_opacity(&lit))
                .child(typeset(text(props.message), text::BODY).number_of_lines(1).flex_shrink(1.0).text_color(move || if ink() { color::signal() } else { color::foreground() })),
        )
        .child(dynamic(move || scroll().horizontal().flex_1().min_w(space::S0).h_full().child(view().flex_row().min_w(relative(1.0)).justify_end().h_full().children((0..props.values.with(Vec::len)).map(cell))).into_element()))
}
