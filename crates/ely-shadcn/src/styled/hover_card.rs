//! 0187 HoverCard: a name in a sentence and, while a pointer rests on it, a card with what it stands for.

use nsh_core::{platform::InputModality, prelude::*};

use crate::{
    styled::{
        link::link,
        look::{choices, says},
        popover::Side,
        text::typeset,
    },
    tokens::{color, radius, size, space, text},
};

/// The look of a [`HoverCard`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HoverCardVariant {
    /// The description and the figures under the title.
    #[default]
    Default,
    /// The initials, the title and its line alone, for people.
    Compact,
}

/// The props of [`HoverCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoverCardProps {
    /// The name in the page; screen readers hear a link.
    pub trigger: Prop<SharedString>,
    /// The card's title; its initials stand beside it.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The line under the title.
    #[prop(default)]
    pub subtitle: Prop<SharedString>,
    /// The description; empty shows none.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The figures, up to three.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// What each figure counts, in the same order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HoverCardVariant>,
}

/// What a [`HoverCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HoverCardEvent {
    /// The name was pressed; on touch screens this also shows or hides the card.
    Press,
}

/// The most figures.
const FIGURES: usize = 3;

/// The first letters of the first two words of `name`.
fn initials(name: &str) -> String {
    name.split(|c: char| !c.is_alphanumeric()).filter_map(|word| word.chars().next()).take(2).collect()
}

/// The card also shows while the keyboard is on the name; Escape, or the pointer or the focus leaving, takes it away.
#[component]
pub fn HoverCard(props: HoverCardProps, cx: Scope<HoverCardEvent>) -> impl IntoElement {
    let compact = move || props.variant.get() == HoverCardVariant::Compact;
    let (open, side, name) = (signal(false), Side::new(), element_ref());
    name.on_focus_in(move || {
        if untracked(input_modality) == Some(InputModality::Keyboard) {
            open.set(true);
        }
    });
    name.on_focus_out(move || open.set(false));
    let trigger = link().text(props.trigger).element_ref(&name).self_start().max_w(relative(1.0)).on_press(move || cx.emit(HoverCardEvent::Press));
    let line = |content: Prop<SharedString>, muted: bool| {
        dynamic(move || {
            let color = move || if muted { color::muted_foreground() } else { color::popover_foreground() };
            content.with(|c| says(c)).then(|| typeset(text(content), text::BODY).text_color(color))
        })
    };
    let head = view()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .child(when(move || props.title.with(|t| !initials(t).is_empty()), move || {
            view()
                .size(size::CONTROL_LARGE)
                .items_center()
                .justify_center()
                .rounded(radius::FULL)
                .bg(color::muted)
                .accessibility_elements_hidden(true)
                .child(typeset(text(move || SharedString::from(props.title.with(|t| initials(t)))), text::LABEL).text_color(color::muted_foreground))
        }))
        .child(view().flex_1().child(when(move || props.title.with(|t| says(t)), move || typeset(text(props.title).number_of_lines(1), text::LABEL))).child(line(props.subtitle, true)));
    let figures = choices(props.values);
    let figures = dynamic(move || {
        // Each keeps the label the app gave it, whatever is empty before it.
        let figures = figures.get();
        (!compact() && !figures.is_empty()).then(|| {
            view().flex_row().gap(space::S4).children(figures.into_iter().take(FIGURES).map(|(i, value)| {
                let label = move || props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
                view()
                    .flex_1()
                    .child(typeset(text(value).number_of_lines(1), text::LABEL).tabular_nums())
                    .child(when(move || says(&label()), move || typeset(text(label).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground)))
            }))
        })
    });
    nsh_base::hover_card()
        .max_w(relative(1.0))
        .open(move || Some(open.get()))
        .on_open_change(move |e: &nsh_base::HoverCardEvent| {
            if let nsh_base::HoverCardEvent::OpenChange(next, _) = e {
                open.set(*next);
            }
        })
        .on_position(move |e: &nsh_base::HoverCardEvent| {
            if let nsh_base::HoverCardEvent::Position(at, ..) = e {
                side.set(*at);
            }
        })
        .align(Align::Start)
        .offset(space::S1)
        .margin(space::S4)
        .popup_style(move |s| side.popup(s).w(space::S16 * if compact() { 4.0 } else { 5.0 }).max_w(relative(1.0)))
        .popup_starting_style(move |s| side.away(s))
        .popup_ending_style(move |s| side.away(s))
        .trigger(trigger)
        .child(view().gap(space::S3).p(space::S3).child(head).child(dynamic(move || (!compact()).then(|| line(props.body, false)))).child(figures))
}
