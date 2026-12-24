//! 0285 StatusBar: the strip along a window's foot, the latest message at the left, readouts to press at the right.

use nsh_core::{LiveRegion, TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{data_table::ringed_inside, look::{named, says, told}, stat_card::spoken, text::typeset},
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`StatusBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StatusBarVariant {
    /// The page's colors under a hairline.
    #[default]
    Default,
    /// Filled in the primary color, for a mode the user must not miss.
    Primary,
}

/// The props of [`StatusBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusBarProps {
    /// What screen readers call the bar.
    pub label: Prop<SharedString>,
    /// The name of each readout, not shown on touch screens; screen readers hear it before the value.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The value of each readout.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The latest message; a new one slides up, a dot beside it for a moment.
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

/// The part of its time the dot beside a new message stays before it fades.
const STAY: f32 = 0.8;

/// The most of the bar the readouts keep from a long message.
const KEPT: f32 = 0.5;

/// A readout lights up for a moment when its value changes; readouts wider than the room left scroll sideways.
#[component]
pub fn StatusBar(props: StatusBarProps, cx: Scope<StatusBarEvent>) -> impl IntoElement {
    let filled = move || props.variant.get() == StatusBarVariant::Primary;
    let strong = move || if filled() { color::primary_foreground() } else { color::foreground() };
    let quiet = move || if filled() { color::primary_foreground() } else { color::muted_foreground() };
    let shade = move || if filled() { color::primary_foreground().opacity(opacity::TINT) } else { color::accent() };
    let (rise, fresh) = (animated_value(1.0), animated_value(0.0));
    let first = signal(true);
    effect(move || {
        let lit = if props.message.with(|m| !says(m)) { 0.0 } else { 1.0 };
        if first.get_untracked() {
            first.set(false);
        } else {
            rise.set(0.0);
            animate(&rise, 1.0, motion::BASE, motion::OUT);
        }
        fresh.keyframes([Keyframe::new(lit), Keyframe::at(STAY, lit), Keyframe::new(0.0)], KeyframeTiming::new(motion::HOLD * 2.0));
    });
    let readout = move |i: usize| {
        let value = move || props.values.with(|v| v.get(i).cloned().unwrap_or_default());
        let name = move || props.items.with(|v| v.get(i).cloned().unwrap_or_default());
        let glow = animated_value(0.0);
        let first = signal(true);
        effect(move || {
            value();
            if first.get_untracked() {
                first.set(false);
                return;
            }
            glow.set(1.0);
            animate(&glow, 0.0, motion::EMPHASIS, motion::OUT);
        });
        let button = nsh_base::button()
            .accessibility_label(move || Some(spoken([name(), value()]).into()))
            .on_press(move || cx.emit(StatusBarEvent::Select(i as u32)))
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S1_5)
            .h_full()
            .min_w(touch_height(space::S0))
            .justify_center()
            .px(space::S2)
            .hover(move |s| s.bg(shade))
            .focus_visible(ringed_inside)
            .child(view().absolute().inset(space::S0).bg(shade).bind_opacity(&glow))
            .child(when(move || is_desktop() && says(&name()), move || typeset(text(name).number_of_lines(1), text::CAPTION).text_color(quiet)))
            .child(typeset(text(value).number_of_lines(1), text::CAPTION).tabular_nums().text_color(strong));
        state_transition(button)
    };
    let message = view()
        .flex_row()
        .items_center()
        .flex_shrink(1.0)
        .gap(space::S2)
        .px(space::S3)
        .accessibility_live_region(|| LiveRegion::Polite)
        .bind_opacity(&rise)
        .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[space::S1.0, 0.0]))
        .child(view().flex_shrink(1.0).child(named(move || props.message.get(), move || typeset(text(props.message).number_of_lines(1), text::CAPTION).text_color(strong))))
        .child(view().size(space::S1_5).flex_shrink(0.0).rounded(radius::FULL).bg(move || if filled() { color::primary_foreground() } else { color::success() }).bind_opacity(&fresh));
    let shown = told(props.values);
    let (bar, filling) = (signal(0.0_f32), signal(0.0_f32));
    let readouts = view().flex_row().h_full().on_layout(move |b: &Bounds<Points>| filling.set(b.size.width.0)).child(dynamic(move || shown.get().into_iter().map(readout).collect::<Vec<_>>()));
    view()
        .role(AccessibilityRole::Toolbar)
        .label(props.label)
        .flex_row()
        .items_center()
        .w_full()
        .h(touch_height(size::CONTROL_SMALL) + stroke::BORDER)
        .border_t(stroke::BORDER)
        .border_color(move || if filled() { color::primary() } else { color::border() })
        .bg(move || if filled() { color::primary() } else { color::background() })
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| bar.set(b.size.width.0))
        .child(message)
        .child(scroll().horizontal().flex_1().min_w(move || px((filling.get() + space::S1.0 * 2.0).min(bar.get() * KEPT))).h_full().child(view().flex_row().min_w(relative(1.0)).justify_end().h_full().px(space::S1).child(readouts)))
}
