//! 0190 Notification: something that happened, when, and what can be done about it, with a dot while it is unread.

use std::time::Duration;

use nsh_core::{TransformKind, element::after_answer, prelude::*};

use crate::{
    Size,
    motion::{animate, duration, spring},
    styled::{
        button::{ButtonVariant, button},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{self, says},
        text::typeset,
        toolbar::apart,
    },
    tokens::{color, motion, radius, shadow, size, space, text},
};

/// The look of a [`Notification`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NotificationVariant {
    /// A card that comes in from the right.
    #[default]
    Default,
    /// A row without a surface of its own, for a list.
    Row,
}

/// The props of [`Notification`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NotificationProps {
    /// What happened.
    pub title: Prop<SharedString>,
    /// The detail; empty shows none.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// When it happened, in words.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The action buttons' labels, at most two; the first is the main one.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// What screen readers call the dismiss button; empty shows no button.
    #[prop(default)]
    pub dismiss: Prop<SharedString>,
    /// What screen readers say for the unread dot.
    #[prop(default)]
    pub unread: Prop<SharedString>,
    /// It is unread: a dot before the title, which stands in medium type.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NotificationVariant>,
}

/// What a [`Notification`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NotificationEvent {
    /// An action button was pressed: its index.
    #[args(index)]
    Action(u32),
    /// The dismiss button was pressed and the card has left; the app takes the notification away.
    Dismiss,
}

/// The most action buttons.
const ACTIONS: usize = 2;

/// A notice's way in, and its way out before the app hears of it.
#[derive(Clone, Copy)]
pub(crate) struct Arrival {
    shown: AnimatedValue,
    leaving: Stored<bool>,
}

impl Arrival {
    /// On its way in, or there at once when it does not move.
    pub(crate) fn new(moves: bool) -> Self {
        let shown = animated_value(if moves { 0.0 } else { 1.0 });
        if moves {
            animate(&shown, 1.0, motion::BASE, motion::OUT);
        }
        Self { shown, leaving: stored(false) }
    }

    /// Bound to `element`, which starts and ends `x` and `y` points off its place.
    pub(crate) fn bind(self, element: View, x: Points, y: Points) -> View {
        let off = |by: Points| self.shown.interpolate(&[0.0, 1.0], &[by.0, 0.0]);
        element.bind_opacity(&self.shown).bind_transform(TransformKind::TranslateX, &off(x)).bind_transform(TransformKind::TranslateY, &off(y))
    }

    /// Leaves, then `report`s once; it comes back when the app keeps it.
    pub(crate) fn leave(self, report: impl FnOnce() + 'static) {
        if self.leaving.replace(true) {
            return;
        }
        animate(&self.shown, 0.0, motion::FAST, motion::IN);
        set_timeout(Duration::from_millis(duration(motion::FAST)() as u64), move || {
            report();
            after_answer(move || {
                self.leaving.replace(false);
                animate(&self.shown, 1.0, motion::BASE, motion::OUT);
            });
        });
    }
}

/// A notice screen readers hear as an alert, except in a list.
#[component]
pub fn Notification(props: NotificationProps, cx: Scope<NotificationEvent>) -> impl IntoElement {
    let row = move || props.variant.get() == NotificationVariant::Row;
    let arrival = Arrival::new(!untracked(row));
    let dot = animated_value(if props.lit.get_untracked() { 1.0 } else { 0.0 });
    effect(move || spring(&dot, if props.lit.get() { 1.0 } else { 0.0 }, motion::SNAP));
    // It stands in the padding, so that the words stay where they are once it goes.
    let mark = view()
        .absolute()
        .top(space::S4 + (text::BODY.line_height - space::S2) / 2.0)
        .left(space::S2)
        .size(space::S2)
        .rounded(radius::FULL)
        .bg(color::primary)
        .accessible(move || props.lit.get() && props.unread.with(|u| says(u)))
        .label(props.unread)
        .bind_transform(TransformKind::Scale, &dot);
    let title = typeset(text(props.title), text::BODY).flex_1().text_color(color::foreground).style_when(move || props.lit.get(), |s| s.font_weight(FontWeight(text::LABEL.weight)));
    let head = view()
        .flex_row()
        .items_start()
        .gap(space::S2)
        .child(title)
        .child(when(move || props.time.with(|t| says(t)), move || typeset(text(props.time).number_of_lines(1), text::CAPTION).max_w(relative(0.5)).line_height(text::BODY.line_height).tabular_nums().text_color(color::muted_foreground)));
    let body = dynamic(move || props.body.with(|b| says(b)).then(|| typeset(text(props.body), text::BODY).text_color(color::muted_foreground)));
    let actions = dynamic(move || {
        // Each keeps the index the app gave it, whatever is empty before it.
        let labels: Vec<_> = props.actions.get().into_iter().take(ACTIONS).enumerate().filter(|(_, label)| says(label)).collect();
        (!labels.is_empty()).then(|| {
            view().flex_row().flex_wrap().gap_x(space::S2).gap_y(apart(size::CONTROL_SMALL)).pt(space::S2).children(labels.into_iter().map(|(i, label)| {
                button()
                    .label(label)
                    .variant(if i == 0 { ButtonVariant::Default } else { ButtonVariant::Outline })
                    .size(Size::Small)
                    .on_press(move || cx.emit(NotificationEvent::Action(i as u32)))
            }))
        })
    });
    let dismiss = dynamic(move || {
        let button = || icon_button().glyph(IconGlyph::Close).label(props.dismiss).variant(IconButtonVariant::Ghost).size(Size::Small);
        // Its glyph lines up with the first line.
        props.dismiss.with(|d| says(d)).then(|| button().my(-space::S1_5).mr(-space::S2).on_press(move || arrival.leave(move || cx.emit(NotificationEvent::Dismiss))))
    });
    let content = view()
        .role(move || if row() { AccessibilityRole::Group } else { AccessibilityRole::Alert })
        .label(props.title)
        .w_full()
        .flex_row()
        .items_start()
        .gap(space::S2)
        .py(space::S4)
        .pl(space::S6)
        .pr(space::S4)
        .child(mark)
        .child(view().flex_1().gap(space::S0_5).child(head).child(body).child(actions))
        .child(dismiss);
    arrival
        .bind(look::card(content), space::S6, space::S0)
        .style_when(move || !row(), |s| s.shadow(shadow::MD))
        .style_when(row, |s| s.rounded(|| radius::NONE).border(|| space::S0).bg(|| AdaptiveColor::TRANSPARENT).shadow_none())
}
