//! 0187 HoverCard: a preview of what a name points at, shown while the pointer rests on it: a code plate, its title, a line and readouts (reference image 2 module rack, image 8 readout windows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`HoverCard`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HoverCardVariant {
    /// A card with its readouts in a ruled row.
    #[default]
    Card,
    /// A compact card: plate, title and line only.
    Compact,
}

/// The props of [`HoverCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HoverCardProps {
    /// The name that shows the card.
    pub trigger: Prop<SharedString>,
    /// The card's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The line under the title.
    #[prop(default)]
    pub subtitle: Prop<SharedString>,
    /// The description.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The readouts' values.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The readouts' names.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HoverCardVariant>,
}

/// What a [`HoverCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HoverCardEvent {
    /// The name was pressed.
    Press,
}

/// A hover card: the name's dashed rule draws solid while the card is up; the readouts rise in one after another.
#[component]
pub fn HoverCard(props: HoverCardProps, cx: Scope<HoverCardEvent>) -> impl IntoElement {
    let compact = move || props.variant.get() == HoverCardVariant::Compact;
    let shown = signal(false);
    let rule = animated_value(0.0);
    effect(move || animate(&rule, if shown.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let name = state_transition(nsh_base::link())
        .accessibility_label(move || Some(props.trigger.get()))
        .on_press(move || cx.emit(HoverCardEvent::Press))
        .self_start()
        .min_h(touch_height(size::CONTROL_SMALL))
        .justify_center()
        .focus_visible(|s| s.bg(color::muted))
        .child(typeset(text(props.trigger), text::LABEL).uppercase().text_color(color::foreground))
        .child(
            view()
                .relative()
                .h(stroke::BORDER)
                .border_b(stroke::HAIRLINE)
                .border_dashed()
                .border_color(color::muted_foreground)
                .child(view().absolute().inset(space::S0).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &rule)),
        );
    let code = move || props.title.with(|t| t.chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>());
    let readout = move |i: usize| {
        let lift = animated_value(0.0);
        if !reduce_motion() {
            lift.keyframes([Keyframe::new(space::S2.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE + motion::FAST * i as f32).easing(motion::OUT));
        }
        view()
            .flex_1()
            .gap(space::S1)
            .p(space::S2)
            .border_l(if i > 0 { stroke::HAIRLINE } else { space::S0 })
            .border_color(color::border)
            .bind_transform(TransformKind::TranslateY, &lift)
            .child(typeset(text(move || props.values.with(|v| v.get(i).cloned().unwrap_or_default())), text::LABEL).text_color(color::foreground))
            .child(typeset(text(move || props.labels.with(|v| v.get(i).cloned().unwrap_or_default())), text::MICRO).uppercase().text_color(color::muted_foreground))
    };
    nsh_base::hover_card()
        .on_open_change(move |e: &nsh_base::HoverCardEvent| {
            if let nsh_base::HoverCardEvent::OpenChange(next, _) = e {
                shown.set(*next);
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(space::S2)
        .popup_style(popup)
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .trigger(name)
        .child(
            view()
                .w(space::S9 * 5.0)
                .child(
                    view()
                        .flex_row()
                        .gap(space::S3)
                        .p(space::S3)
                        .child(view().size(size::CONTROL_LARGE).items_center().justify_center().rounded(radius::KEY).bg(color::foreground).child(typeset(text(code), text::LABEL).uppercase().text_color(color::background)))
                        .child(
                            view()
                                .flex_1()
                                .gap(space::S1)
                                .child(typeset(text(props.title), text::LABEL).uppercase().text_color(color::foreground))
                                .child(typeset(text(props.subtitle), text::MICRO).text_color(color::muted_foreground))
                                .child(typeset(text(props.body), text::BODY).text_color(color::foreground).style_when(compact, |s| s.hidden())),
                        ),
                )
                .child(dynamic(move || view().flex_row().border_t(stroke::HAIRLINE).border_color(color::border).style_when(compact, |s| s.hidden()).children((0..props.values.with(Vec::len)).map(readout)))),
        )
}
