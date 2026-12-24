//! 0195 Tour: a walk through the controls of an app, a bubble at each that says what it is for.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        button::{ButtonVariant, button, face, height},
        coachmark::colors,
        look::{either, named, ringed, says, told},
        popover::Side,
        text::typeset,
    },
    tokens::{color, opacity, radius, space, text},
};

/// The look of a [`Tour`]'s bubbles; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TourVariant {
    /// Like the app's other popups.
    #[default]
    Default,
    /// Filled in the primary color, to stand out from the page.
    Primary,
}

/// The props of [`Tour`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TourProps {
    /// The label of the button that starts the tour.
    pub start: Prop<SharedString>,
    /// The labels of the controls it visits, in order.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// The bubble's title at each control.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// The explanation at each control.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The place in the tour: `{n}` of `{total}`.
    #[prop(default)]
    pub counter: Prop<SharedString>,
    /// The labels of the bubble's buttons: back, next, skip, done.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TourVariant>,
}

/// What a [`Tour`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TourEvent {
    /// It went to a control, by the start, back or next button or by a press on the control: its index.
    #[args(index)]
    Step(u32),
    /// The done button at the last control ended it.
    Finish,
    /// The skip button, Escape, a press outside or on the current control left it.
    Skip,
}

/// The keyboard focus goes from bubble to bubble and back to the start button at the end.
#[component]
pub fn Tour(props: TourProps, cx: Scope<TourEvent>) -> impl IntoElement {
    let primary = move || props.variant.get() == TourVariant::Primary;
    let (at, start) = (signal(None::<usize>), element_ref());
    let stops = told(props.targets);
    let before = move |i: usize| stops.with(|s| s.iter().copied().rfind(|s| *s < i));
    let after = move |i: usize| stops.with(|s| s.iter().copied().find(|s| *s > i));
    // A stop that is gone does not open again when it is back.
    effect(move || {
        if at.get().is_some_and(|i| stops.with(|s| !s.contains(&i))) {
            at.set(None);
        }
    });
    let pick = move |list: Prop<Vec<SharedString>>, i: usize| Prop::bind(move || list.with(|l| l.get(i).cloned().unwrap_or_default()));
    let go = move |next: Option<usize>| {
        if let Some(i) = next {
            at.set(Some(i));
            cx.emit(TourEvent::Step(i as u32));
        }
    };
    let leave = move |event: TourEvent| {
        at.set(None);
        cx.emit(event);
        start.focus();
    };
    // A quiet button in the bubble's own text color.
    let quiet = move |label: Prop<SharedString>| {
        let ink = move || colors(primary()).1;
        let button = nsh_base::button()
            .accessibility_label(move || Some(label.get()))
            .items_center()
            .justify_center()
            .h(touch_height(height(Size::Small)))
            .min_w(touch_min())
            .max_w(relative(1.0))
            .px(space::S3)
            .rounded(radius::MD)
            .text_color(ink)
            .hover(move |s| s.bg(move || ink().opacity(opacity::TINT)))
            .focus_visible(ringed)
            .child(typeset(text(label).number_of_lines(1), text::LABEL));
        state_transition(button)
    };
    let stop = move |i: usize| {
        let here = move || at.get() == Some(i);
        let last = move || after(i).is_none();
        let (side, next) = (Side::new(), element_ref());
        let place = move || SharedString::from(props.counter.with(|c| c.replace("{n}", &stops.with(|s| s.iter().filter(|s| **s <= i).count()).to_string()).replace("{total}", &stops.with(Vec::len).to_string())));
        // Without a title it goes by what it points at.
        let title = Prop::bind(move || either(pick(props.titles, i).get(), || pick(props.targets, i).get()));
        let bubble = move || {
            let head = view()
                .flex_row()
                .gap(space::S2)
                .child(typeset(text(title), text::LABEL).flex_1().role(AccessibilityRole::Header).text_color(move || colors(primary()).1))
                .child(when(move || says(&place()), move || typeset(text(place).number_of_lines(1), text::CAPTION).max_w(relative(0.5)).line_height(text::LABEL.line_height).tabular_nums().text_color(move || colors(primary()).2)));
            let foot = view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(space::S2)
                .pt(space::S2)
                .child(view().flex_grow(1.0).max_w(relative(1.0)).items_start().child(named(move || if last() { SharedString::default() } else { pick(props.keys, 2).get() }, move || quiet(pick(props.keys, 2)).ml(-space::S3).on_press(move || leave(TourEvent::Skip)))))
                .child(named(move || if before(i).is_some() { pick(props.keys, 0).get() } else { SharedString::default() }, move || quiet(pick(props.keys, 0)).on_press(move || go(before(i)))))
                .child(named(move || pick(props.keys, if last() { 3 } else { 1 }).get(), move || {
                    button()
                        .element_ref(&next)
                        .label(Prop::bind(move || pick(props.keys, if last() { 3 } else { 1 }).get()))
                        .variant(move || if primary() { ButtonVariant::Secondary } else { ButtonVariant::Default })
                        .size(Size::Small)
                        .on_press(move || if last() { leave(TourEvent::Finish) } else { go(after(i)) })
                }));
            view()
                .role(AccessibilityRole::Dialog)
                .label(title)
                .gap(space::S1)
                .p(space::S3)
                .child(head)
                .child(when(move || says(&pick(props.bodies, i).get()), move || typeset(text(pick(props.bodies, i)), text::BODY).text_color(move || colors(primary()).2)))
                .child(foot)
        };
        let control = nsh_base::button()
            .accessibility_label(move || Some(pick(props.targets, i).get()))
            .items_center()
            .justify_center()
            .h(touch_height(height(Size::Default)))
            .min_w(touch_min())
            .max_w(relative(1.0))
            .px(space::S4);
        let control = face(control, || ButtonVariant::Outline).style_when(here, |s| ringed(s).bg(color::accent)).child(text(pick(props.targets, i)).number_of_lines(1));
        nsh_base::popover()
            .max_w(relative(1.0))
            .open(move || Some(here()))
            .on_open_change(move |e: &nsh_base::PopoverEvent| match e {
                nsh_base::PopoverEvent::OpenChange(true, _) => go(Some(i)),
                nsh_base::PopoverEvent::OpenChange(false, _) if at.get_untracked() == Some(i) => leave(TourEvent::Skip),
                _ => {}
            })
            .on_open(move || {
                if is_desktop() {
                    next.focus();
                }
            })
            .on_position(move |e: &nsh_base::PopoverEvent| {
                if let nsh_base::PopoverEvent::Position(placed, ..) = e {
                    side.set(*placed);
                }
            })
            .align(Align::Start)
            .offset(space::S2)
            .margin(space::S4)
            .popup_style(move |s| side.popup(s).w(space::S16 * 5.0).max_w(relative(1.0)).bg(move || colors(primary()).0))
            .popup_starting_style(move |s| side.away(s))
            .popup_ending_style(move |s| side.away(s))
            .trigger(control)
            .child(bubble())
    };
    view()
        .w_full()
        .items_start()
        .gap(space::S4)
        .child(when(move || stops.with(|s| !s.is_empty()), move || button().element_ref(&start).label(props.start).on_press(move || go(stops.with_untracked(|s| s.first().copied())))))
        .child(dynamic(move || view().w_full().flex_row().flex_wrap().gap(space::S2).children(stops.get().into_iter().map(stop))))
}
