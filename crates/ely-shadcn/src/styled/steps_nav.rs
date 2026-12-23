//! 0172 StepsNav: the steps of a long task as a path to walk back along, the current step's work described (reference image 5 sequencer steps, image 1 numbered callouts).

use nsh_core::{AccessibilityState, KeyEvent, ScrollbarSetting, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon::{IconGlyph, icon}, text::typeset},
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`StepsNav`]; `column` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StepsNavVariant {
    /// Steps down a column, each with its description.
    #[default]
    Column,
    /// Steps along a row, the current description below.
    Row,
}

/// The props of [`StepsNav`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepsNavProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The step names.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// What each step does.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// The step the user is on.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers hear on a step; `{n}`, `{total}` and `{step}` fill in.
    #[prop(default)]
    pub step: Prop<SharedString>,
    /// What screen readers hear on a finished step; `{step}` is its name.
    #[prop(default)]
    pub done: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StepsNavVariant>,
}

/// What a [`StepsNav`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepsNavEvent {
    /// The user went back to a finished step: its index.
    #[args(index)]
    Change(u32),
}

/// A step path: finished steps fill ink with a check, the current one rings vermilion, going back draws the track in again.
#[component]
pub fn StepsNav(props: StepsNavProps, cx: Scope<StepsNavEvent>) -> impl IntoElement {
    let row = move || props.variant.get() == StepsNavVariant::Row;
    let current = signal(props.current.get_untracked() as usize);
    effect(move || current.set(props.current.get() as usize));
    let total = move || props.steps.with(Vec::len);
    let name = move |i: usize| props.steps.with(|t| t.get(i).cloned().unwrap_or_default());
    let about = move |i: usize| props.descriptions.with(|t| t.get(i).cloned().unwrap_or_default());
    let said = move |i: usize| {
        let place = props.step.with(|s| s.replace("{n}", &(i + 1).to_string()).replace("{total}", &total().to_string()).replace("{step}", &name(i)));
        if i < current.get() { props.done.with(|d| d.replace("{step}", &place)) } else { place }
    };
    let stop = move |i: usize| {
        let done = move || i < current.get();
        let here = move || i == current.get();
        let fill = animated_value(if done() { 1.0 } else { 0.0 });
        effect(move || animate(&fill, if done() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        state_transition(view())
            .accessible(true)
            .role(AccessibilityRole::Button)
            .label(move || said(i))
            .accessibility_state(move || AccessibilityState { disabled: !done(), selected: here(), ..AccessibilityState::default() })
            .on_press(move || {
                if done() {
                    current.set(i);
                    cx.emit(StepsNavEvent::Change(i as u32));
                }
            })
            .on_key_down(move |e: &KeyEvent| {
                if done() && matches!(e.key.as_ref(), "Enter" | " ") {
                    current.set(i);
                    cx.emit(StepsNavEvent::Change(i as u32));
                }
            })
            .focusable(true)
            .flex_row()
            .items_center()
            .gap(space::S3)
            .min_h(touch_height(size::CONTROL))
            .style_when(row, |s| s.flex_col().gap(space::S1))
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(
                view()
                    .relative()
                    .size(size::CONTROL_SMALL)
                    .items_center()
                    .justify_center()
                    .border(stroke::BORDER)
                    .border_color(move || if here() { color::accent() } else if done() { color::foreground() } else { color::border() })
                    .bg(color::card)
                    .child(view().absolute().inset(space::S0).bg(color::foreground).bind_transform(TransformKind::Scale, &fill))
                    .child(view().text_color(color::background).style_when(move || !done(), |s| s.hidden()).child(icon().glyph(IconGlyph::Check).size(Size::Small)))
                    .child(typeset(text(format!("{}", i + 1)), text::MICRO).text_color(move || if here() { color::accent() } else { color::muted_foreground() }).style_when(done, |s| s.hidden())),
            )
            .child(
                view()
                    .flex_1()
                    .gap(space::S1)
                    .child(typeset(text(move || name(i)), text::LABEL).uppercase().text_color(move || if here() || done() { color::foreground() } else { color::muted_foreground() }))
                    .child(typeset(text(move || about(i)), text::BODY).text_color(color::muted_foreground).style_when(row, |s| s.hidden())),
            )
    };
    let track = move |i: usize| {
        let lit = animated_value(if i < current.get_untracked() { 1.0 } else { 0.0 });
        effect(move || animate(&lit, if i < current.get() { 1.0 } else { 0.0 }, motion::SLOW, motion::OUT));
        view()
            .relative()
            .bg(color::border)
            .style_when(row, |s| s.flex_1().h(stroke::BORDER).mt(size::CONTROL_SMALL / 2.0))
            .style_when(move || !row(), |s| s.w(stroke::BORDER).h(space::S4).ml(size::CONTROL_SMALL / 2.0))
            .child(view().absolute().inset(space::S0).bg(color::accent).origin_top_left().bind_transform(TransformKind::Scale, &lit))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .gap(space::S3)
        .child(scroll().horizontal().w_full().scrollbar(ScrollbarSetting::Hidden).child(dynamic(move || {
            let n = total();
            view().style_when(row, |s| s.flex_row().items_start().min_w(space::S9 * 2.5 * n as f32)).children((0..n).flat_map(move |i| {
                let line = (i + 1 < n).then(|| track(i).into_element());
                std::iter::once(stop(i).into_element()).chain(line)
            }))
        })))
        .child(
            typeset(text(move || about(current.get())), text::BODY)
                .p(space::S3)
                .border_l(stroke::BORDER)
                .border_color(color::accent)
                .bg(color::muted)
                .text_color(color::foreground)
                .style_when(move || !row(), |s| s.hidden()),
        )
}
