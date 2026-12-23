//! 0195 Tour: a guided walk across several controls, a bubble at each with its place in the tour and back, next and skip keys (reference image 1 numbered callouts, image 5 sequencer steps).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, button,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Tour`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TourVariant {
    /// Card bubbles ruled in ink.
    #[default]
    Card,
    /// Ink bubbles with bone type.
    Ink,
}

/// The props of [`Tour`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TourProps {
    /// The key that starts the tour.
    pub start: Prop<SharedString>,
    /// The controls it visits: their visible names.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// The title of each stop.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// The explanation at each stop.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The place readout; `{n}` and `{total}` fill in.
    #[prop(default)]
    pub counter: Prop<SharedString>,
    /// The back, next, skip and done keys.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TourVariant>,
}

/// What a [`Tour`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TourEvent {
    /// The tour moved to a stop: its index.
    #[args(index)]
    Step(u32),
    /// The done key ended the tour.
    Finish,
    /// The skip key or a press outside left the tour.
    Skip,
}

/// A tour: the vermilion progress rule under the controls grows stop by stop; each bubble drops in at its control.
#[component]
pub fn Tour(props: TourProps, cx: Scope<TourEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == TourVariant::Ink;
    let at = signal(None::<usize>);
    let total = move || props.targets.with(Vec::len);
    let key = move |k: usize| props.keys.with(|t| t.get(k).cloned().unwrap_or_default());
    let pick = move |t: &Prop<Vec<SharedString>>, i: usize| t.with(|v| v.get(i).cloned().unwrap_or_default());
    let go = move |i: usize| {
        at.set(Some(i));
        cx.emit(TourEvent::Step(i as u32));
    };
    let progress = animated_value(0.0);
    effect(move || animate(&progress, at.get().map_or(0.0, |i| (i + 1) as f32 / total().max(1) as f32), motion::SLOW, motion::OUT));
    let fg = move || if ink() { color::background() } else { color::foreground() };
    let bubble = move |i: usize| {
        let last = move || i + 1 >= total();
        view()
            .accessible(true)
            .role(AccessibilityRole::Dialog)
            .label(move || pick(&props.titles, i))
            .w(space::S9 * 5.0)
            .gap(space::S2)
            .p(space::S3)
            .bg(move || if ink() { color::foreground() } else { color::card() })
            .child(typeset(text(move || props.counter.with(|c| c.replace("{n}", &(i + 1).to_string()).replace("{total}", &total().to_string()))), text::MICRO).uppercase().text_color(color::accent))
            .child(typeset(text(move || pick(&props.titles, i)), text::LABEL).uppercase().role(AccessibilityRole::Header).text_color(fg))
            .child(typeset(text(move || pick(&props.bodies, i)), text::BODY).text_color(fg))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(view().flex_1().items_start().child(button().label(Prop::bind(move || key(2))).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || {
                        at.set(None);
                        cx.emit(TourEvent::Skip);
                    })))
                    .child(button().label(Prop::bind(move || key(0))).variant(ButtonVariant::Outline).size(Size::Small).disabled(move || i == 0).on_press(move || go(i.saturating_sub(1))))
                    .child(button().label(Prop::bind(move || if last() { key(3) } else { key(1) })).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || {
                        if last() {
                            at.set(None);
                            cx.emit(TourEvent::Finish);
                        } else {
                            go(i + 1);
                        }
                    })),
            )
    };
    let stop = move |i: usize| {
        let here = move || at.get() == Some(i);
        let control = state_transition(nsh_base::button())
            .accessibility_label(move || Some(pick(&props.targets, i)))
            .on_press(move || go(i))
            .h(touch_height(size::CONTROL))
            .px(space::S3)
            .items_center()
            .justify_center()
            .rounded(radius::KEY)
            .border(move || if here() { stroke::FOCUS } else { stroke::BORDER })
            .border_color(move || if here() { color::accent() } else { color::foreground() })
            .bg(color::card)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(move || pick(&props.targets, i)), text::LABEL).uppercase().text_color(color::foreground));
        nsh_base::popover()
            .open(move || Some(here()))
            .on_open_change(move |e: &nsh_base::PopoverEvent| {
                if let nsh_base::PopoverEvent::OpenChange(false, _) = e {
                    if here() {
                        at.set(None);
                        cx.emit(TourEvent::Skip);
                    }
                }
            })
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(space::S2)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .trigger(control)
            .child(bubble(i))
    };
    view()
        .w_full()
        .gap(space::S3)
        .child(view().self_start().child(button().label(props.start).variant(ButtonVariant::Primary).on_press(move || go(0))))
        .child(dynamic(move || view().flex_row().flex_wrap().gap(space::S3).children((0..total()).map(stop))))
        .child(view().h(stroke::BORDER).bg(color::border).child(view().size_full().bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &progress)))
}
