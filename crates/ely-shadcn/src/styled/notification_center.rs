//! 0191 NotificationCenter: a lamp key counting what is unread, opening the list of notifications with mark-all and clear (reference image 6 agent notices, image 8 counter windows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, NotificationVariant, Size, button, notification,
    adaptive::touch_height,
    motion::state_transition,
    styled::{icon::{IconGlyph, icon}, select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`NotificationCenter`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NotificationCenterVariant {
    /// The list drops from the lamp key in a card panel.
    #[default]
    Panel,
    /// The list stands in the page, no key.
    Inline,
}

/// The props of [`NotificationCenter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NotificationCenterProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// What screen readers hear on the lamp key; `{n}` is the unread count.
    #[prop(default)]
    pub open: Prop<SharedString>,
    /// The list's heading.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The mark-all-read and clear keys.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Shown when the list is empty.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The notifications: title, detail and time of each.
    #[prop(default)]
    pub items: Prop<Vec<Vec<SharedString>>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NotificationCenterVariant>,
}

/// What a [`NotificationCenter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NotificationCenterEvent {
    /// All were marked read.
    MarkAll,
    /// All were cleared.
    Clear,
}

/// A notification centre: the count window flips with each change; marking all read puts every lamp out at once.
#[component]
pub fn NotificationCenter(props: NotificationCenterProps, cx: Scope<NotificationCenterEvent>) -> impl IntoElement {
    let inline = move || props.variant.get() == NotificationCenterVariant::Inline;
    let read = signal(Vec::<usize>::new());
    let gone = signal(Vec::<usize>::new());
    let part = move |i: usize, k: usize| props.items.with(|t| t.get(i).and_then(|row| row.get(k)).cloned().unwrap_or_default());
    let live = move || (0..props.items.with(Vec::len)).filter(|i| !gone.with(|g| g.contains(i))).collect::<Vec<_>>();
    let unread = move || live().into_iter().filter(|i| !read.with(|r| r.contains(i))).count();
    let action = move |k: usize| props.actions.with(|a| a.get(k).cloned().unwrap_or_default());
    let list = move || {
        view()
            .accessible(true)
            .role(AccessibilityRole::List)
            .label(props.label)
            .w_full()
            .min_w(space::S9 * 5.0)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .p(space::S3)
                    .border_b(stroke::BORDER)
                    .border_color(color::foreground)
                    .child(typeset(text(props.title), text::LABEL).uppercase().flex_1().role(AccessibilityRole::Header).text_color(color::foreground))
                    .child(button().label(Prop::bind(move || action(0))).variant(ButtonVariant::Quiet).size(Size::Small).disabled(move || unread() == 0).on_press(move || {
                        read.set(live());
                        cx.emit(NotificationCenterEvent::MarkAll);
                    }))
                    .child(button().label(Prop::bind(move || action(1))).variant(ButtonVariant::Quiet).size(Size::Small).disabled(move || live().is_empty()).on_press(move || {
                        gone.set((0..props.items.with(Vec::len)).collect());
                        cx.emit(NotificationCenterEvent::Clear);
                    })),
            )
            .child(dynamic(move || {
                let rows = live();
                if rows.is_empty() {
                    return typeset(text(props.empty), text::BODY).p(space::S5).text_center().text_color(color::muted_foreground).into_element();
                }
                view()
                    .children(rows.into_iter().map(move |i| {
                        notification()
                            .title(part(i, 0))
                            .body(part(i, 1))
                            .time(part(i, 2))
                            .lit(move || !read.with(|r| r.contains(&i)))
                            .variant(NotificationVariant::Row)
                    }))
                    .into_element()
            }))
    };
    let key = move || {
        let flip = animated_value(0.0);
        effect(move || {
            unread();
            if !reduce_motion() {
                flip.keyframes([Keyframe::new(-space::S2.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::FAST).easing(motion::OUT));
            }
        });
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(props.open.with(|o| o.replace("{n}", &unread().to_string())))))
            .relative()
            .size(touch_height(size::CONTROL_LARGE))
            .items_center()
            .justify_center()
            .rounded(radius::KEY)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(color::card)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.border_color(color::ring))
            .child(icon().glyph(IconGlyph::Alert).size(Size::Default))
            .child(
                view()
                    .absolute()
                    .top(-space::S1)
                    .right(-space::S1)
                    .min_w(space::S4)
                    .px(space::S1)
                    .items_center()
                    .rounded(radius::KEY)
                    .overflow_hidden()
                    .bg(color::accent)
                    .style_when(move || unread() == 0, |s| s.hidden())
                    .child(typeset(text(move || unread().to_string()), text::MICRO).bind_transform(TransformKind::TranslateY, &flip).text_color(color::accent_foreground)),
            )
    };
    view().child(dynamic(move || {
        if inline() {
            return view().w_full().rounded(radius::STANDARD).border(stroke::BORDER).border_color(color::foreground).bg(color::card).overflow_hidden().child(list()).into_element();
        }
        nsh_base::popover()
            .placement(Placement::Bottom)
            .align(Align::End)
            .offset(space::S2)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .trigger(key())
            .child(view().max_h(space::S9 * 8.0).child(scroll().child(list())))
            .into_element()
    }))
}
