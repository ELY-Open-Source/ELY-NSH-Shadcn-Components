//! 0151 Timeline: timed events on a rail, the current one pulsing, a pressed one opening its detail (reference image 5 sequencer rail, image 6 status LEDs).

use nsh_core::{AccessibilityState, KeyEvent, TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::{measure, typeset},
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`Timeline`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TimelineVariant {
    /// Times left of a vertical rail of square nodes.
    #[default]
    Rail,
    /// Times above each event, the rail drawn as a ruled ledger.
    Ledger,
}

/// The props of [`Timeline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimelineProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The event titles, oldest first.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// Each event's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each event's detail, shown while it is open.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The tag on the current event.
    #[prop(default)]
    pub now: Prop<SharedString>,
    /// The current event's index; later events show hollow.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TimelineVariant>,
}

/// What a [`Timeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TimelineEvent {
    /// An event was opened: its index.
    Select(u32),
}

/// A vertical timeline: done nodes fill ink, the current node rings vermilion and breathes, an open event's detail drops in.
#[component]
pub fn Timeline(props: TimelineProps, cx: Scope<TimelineEvent>) -> impl IntoElement {
    let open = signal(None::<usize>);
    let ledger = move || props.variant.get() == TimelineVariant::Ledger;
    let pulse = animated_value(1.0);
    if !reduce_motion() {
        pulse.keyframes([Keyframe::new(1.0), Keyframe::new(0.35), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::OUT).infinite());
    }
    let gutter = signal(size::CONTROL.0 * 1.5);
    effect(move || gutter.set(props.times.with(|t| t.iter().map(|s| measure(s, text::BODY) + stroke::BORDER.0).fold(size::CONTROL.0 * 1.5, f32::max)).min(size::CONTROL.0 * 3.0)));
    let event = move |title: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let at = move || index.get();
        let time = move || props.times.with(|t| t.get(at()).cloned().unwrap_or_default());
        let detail = move || props.details.with(|d| d.get(at()).cloned().unwrap_or_default());
        let state = move || (at() as u32).cmp(&props.current.get());
        let is_open = move || open.get() == Some(at());
        let drop = animated_value(0.0);
        effect(move || animate(&drop, if is_open() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        let node = view()
            .size(space::S3)
            .border(stroke::BORDER)
            .border_color(move || if state().is_eq() { color::accent() } else { color::foreground() })
            .bg(move || if state().is_lt() { color::foreground() } else if state().is_eq() { color::accent() } else { color::card() })
            .bind_opacity(&pulse.interpolate(&[0.35, 1.0], &[0.35, 1.0]))
            .style_when(move || !state().is_eq(), |s| s.opacity(1.0));
        let tall = signal(0.0_f32);
        let rail = canvas(move || {
            let (x, h, w) = (space::S4.0 / 2.0, tall.get(), stroke::BORDER.0);
            let below = if props.events.with(Vec::len) == at() + 1 { None } else if state().is_lt() { Some(color::foreground()) } else { Some(color::border()) };
            let mut p = Painter::new();
            if at() > 0 {
                p = p.fill_color(nsh_core::prelude::color(color::foreground())).begin_path().rect(bounds(point(px(x - w / 2.0), px(0.0)), nsh_core::prelude::size(px(w), space::S1))).fill();
            }
            if let Some(ink) = below {
                let top = space::S1.0 + space::S3.0;
                p = p.fill_color(nsh_core::prelude::color(ink)).begin_path().rect(bounds(point(px(x - w / 2.0), px(top)), nsh_core::prelude::size(px(w), px((h - top).max(0.0))))).fill();
            }
            p
        })
        .absolute()
        .inset(space::S0)
        .on_layout(move |b: &Bounds<Points>| tall.set(b.size.height.0));
        state_transition(view())
            .accessible(true)
            .role(AccessibilityRole::Button)
            .label(move || format!("{} {}", time(), title.get()))
            .accessibility_state(move || AccessibilityState { expanded: Some(is_open()), ..AccessibilityState::default() })
            .on_press(move || {
                open.set(if is_open() { None } else { Some(at()) });
                cx.emit(TimelineEvent::Select(at() as u32));
            })
            .flex_row()
            .gap(space::S3)
            .min_h(touch_height(size::CONTROL))
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(time), text::BODY).w(move || px(gutter.get())).pt(space::S1).text_right().text_color(color::muted_foreground).style_when(ledger, |s| s.hidden()))
            .child(view().relative().items_center().w(space::S4).pt(space::S1).child(rail).child(node))
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .pb(space::S3)
                    .gap(space::S1)
                    .border_b(move || if ledger() { stroke::HAIRLINE } else { space::S0 })
                    .border_color(color::border)
                    .child(typeset(text(time), text::MICRO).text_color(color::muted_foreground).style_when(move || !ledger(), |s| s.hidden()))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap(space::S2)
                            .child(typeset(text(title), text::LABEL).uppercase().number_of_lines(1).flex_shrink(1.0).min_w(space::S0).text_color(move || if state().is_gt() { color::muted_foreground() } else { color::foreground() }))
                            .child(typeset(text(props.now), text::MICRO).uppercase().px(space::S1).bg(color::accent).text_color(color::accent_foreground).style_when(move || !state().is_eq(), |s| s.hidden())),
                    )
                    .child(
                        typeset(text(detail), text::BODY)
                            .text_color(color::muted_foreground)
                            .bind_opacity(&drop)
                            .bind_transform(TransformKind::TranslateY, &drop.interpolate(&[0.0, 1.0], &[-space::S1.0, 0.0]))
                            .style_when(move || !is_open(), |s| s.hidden()),
                    ),
            )
    };
    let step = move |e: &KeyEvent| {
        let count = props.events.with(Vec::len);
        let next = match (e.key.as_ref(), open.get_untracked()) {
            ("ArrowDown", Some(at)) if at + 1 < count => at + 1,
            ("ArrowUp", Some(at)) if at > 0 => at - 1,
            ("ArrowDown" | "ArrowUp", None) if count > 0 => props.current.get_untracked().min(count as u32 - 1) as usize,
            _ => return,
        };
        open.set(Some(next));
        cx.emit(TimelineEvent::Select(next as u32));
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .on_key_down(step)
        .w_full()
        .child(each(props.events, SharedString::clone, event))
}
