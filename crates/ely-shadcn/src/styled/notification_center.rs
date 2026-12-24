//! 0191 NotificationCenter: a bell with the number of unread notifications, opening their list.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::spring,
    styled::{
        badge::badge,
        button::{ButtonVariant, button, face},
        icon::{IconGlyph, icon},
        look::{self, either, named, says},
        notification::{NotificationVariant, notification},
        popover::Side,
        text::typeset,
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`NotificationCenter`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NotificationCenterVariant {
    /// A bell button; the list opens under it.
    #[default]
    Default,
    /// The list in the page, without the bell.
    Inline,
}

/// The props of [`NotificationCenter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NotificationCenterProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// What screen readers call the bell; `{n}` is the number of unread notifications.
    #[prop(default)]
    pub open: Prop<SharedString>,
    /// The heading over the list.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The labels of the button that marks all as read and of the one that clears the list.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Shown while there are no notifications.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The notifications in order: the title, the detail and the time of each. One with a new title or detail is unread.
    #[prop(default)]
    pub items: Prop<Vec<Vec<SharedString>>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NotificationCenterVariant>,
}

/// What a [`NotificationCenter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NotificationCenterEvent {
    /// All were marked as read.
    MarkAll,
    /// All were cleared; the app empties `items`.
    Clear,
}

/// The title and the detail of a notification, which tell it from the others wherever it stands in the list.
type Id = (SharedString, SharedString);

fn id(item: &[SharedString]) -> Id {
    let part = |i: usize| item.get(i).cloned().unwrap_or_default();
    (part(0), part(1))
}

/// The highest number the bell shows.
const MOST: usize = 99;

/// The keyboard focus goes into the list as it opens; what was marked or cleared stays so while the app's list changes.
#[component]
pub fn NotificationCenter(props: NotificationCenterProps, cx: Scope<NotificationCenterEvent>) -> impl IntoElement {
    let (read, gone) = (signal(Vec::<Id>::new()), signal(Vec::<Id>::new()));
    let ids = computed(move || props.items.with(|items| items.iter().map(|item| id(item)).collect::<Vec<_>>()));
    // One the app took away and brings back later is new again.
    effect(move || {
        let now = ids.get();
        untracked(|| {
            for list in [read, gone] {
                if list.with(|l| l.iter().any(|i| !now.contains(i))) {
                    list.update(|l| l.retain(|i| now.contains(i)));
                }
            }
        });
    });
    let kept = computed(move || {
        let gone = gone.get();
        props.items.with(|items| items.iter().filter(|item| item.first().is_some_and(|t| says(t)) && !gone.contains(&id(item))).cloned().collect::<Vec<_>>())
    });
    let unread = computed(move || read.with(|read| kept.with(|k| k.iter().filter(|item| !read.contains(&id(item))).count())));
    let action = move |i: usize| Prop::bind(move || props.actions.with(|a| a.get(i).cloned().unwrap_or_default()));
    let called = move || either(props.title.get(), || props.label.get());
    let headed = move || props.title.with(|t| says(t)) || says(&action(0).get());
    let list = move || {
        let head = move || view()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(space::S2)
            .pl(space::S4)
            .pr(space::S2)
            .py(space::S2)
            .child(view().flex_1().child(when(move || props.title.with(|t| says(t)), move || typeset(text(props.title).number_of_lines(1), text::LABEL).role(AccessibilityRole::Header).text_color(color::foreground))))
            .child(named(move || action(0).get(), move || {
                view().max_w(relative(0.5)).child(button().label(action(0)).variant(ButtonVariant::Ghost).size(Size::Small).disabled(move || unread.get() == 0).on_press(move || {
                    read.set(ids.get_untracked());
                    cx.emit(NotificationCenterEvent::MarkAll);
                }))
            }));
        let row = move |item: ReadSignal<Vec<SharedString>>, index: ReadSignal<usize>| {
            let part = move |i: usize| Prop::bind(move || item.with(|item| item.get(i).cloned().unwrap_or_default()));
            view()
                .style_when(move || index.get() > 0, |s| s.border_t(stroke::BORDER).border_color(color::border))
                .child(notification().title(part(0)).body(part(1)).time(part(2)).lit(move || item.with(|item| !read.with(|r| r.contains(&id(item))))).variant(NotificationVariant::Row))
        };
        let nothing = move || typeset(text(props.empty), text::BODY).px(space::S4).py(space::S10).text_center().text_color(color::muted_foreground);
        let foot = move || {
            view().p(space::S1_5).border_t(stroke::BORDER).border_color(color::border).child(button().label(action(1)).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || {
                gone.set(ids.get_untracked());
                cx.emit(NotificationCenterEvent::Clear);
            }))
        };
        view()
            .flex_shrink(1.0)
            .child(when(headed, head))
            .child(
                scroll()
                    .flex_shrink(1.0)
                    .style_when(headed, |s| s.border_t(stroke::BORDER).border_color(color::border))
                    .child(view().role(AccessibilityRole::List).label(props.label).child(each(kept, |item: &Vec<SharedString>| id(item), row)))
                    .child(when(move || kept.with(Vec::is_empty) && props.empty.with(|e| says(e)), nothing)),
            )
            .child(when(move || !kept.with(Vec::is_empty) && says(&action(1).get()), foot))
    };
    let bell = move || {
        let (pop, before) = (animated_value(1.0), stored(unread.get_untracked()));
        effect(move || {
            let now = unread.get();
            if now > before.replace(now) {
                pop.set(0.0);
                spring(&pop, 1.0, motion::SNAP);
            }
        });
        let count = dynamic(move || {
            let n = unread.get();
            (n > 0).then(|| {
                let shown = if n > MOST { format!("{MOST}+") } else { n.to_string() };
                view()
                    .absolute()
                    .top(-space::S1_5)
                    .right(-space::S1_5)
                    .pointer_events(PointerEvents::None)
                    .accessibility_elements_hidden(true)
                    .bind_transform(TransformKind::Scale, &pop)
                    .child(badge().label(shown).size(Size::Small))
            })
        });
        let button = nsh_base::button()
            .accessibility_label(move || Some(either(props.open.with(|o| o.replace("{n}", &unread.get().to_string())).into(), || props.label.get())))
            .hit_slop(touch_slop(nsh_core::Size::new(size::CONTROL, size::CONTROL)))
            .relative()
            .self_start()
            .items_center()
            .justify_center()
            .size(size::CONTROL);
        face(button, || ButtonVariant::Outline).child(icon().glyph(IconGlyph::Bell).size(Size::Small)).child(count)
    };
    let (side, panel) = (Side::new(), element_ref());
    dynamic(move || {
        if props.variant.get() == NotificationCenterVariant::Inline {
            return look::card(view()).w_full().overflow_hidden().child(list()).into_element();
        }
        nsh_base::popover()
            .on_open(move || {
                if is_desktop() {
                    panel.focus();
                }
            })
            .on_position(move |e: &nsh_base::PopoverEvent| {
                if let nsh_base::PopoverEvent::Position(at, ..) = e {
                    side.set(*at);
                }
            })
            .align(Align::End)
            .offset(space::S1)
            .margin(space::S4)
            .popup_style(move |s| side.popup(s).p(space::S0).w(space::S16 * 6.0).max_w(relative(1.0)))
            .popup_starting_style(move |s| side.away(s))
            .popup_ending_style(move |s| side.away(s))
            .trigger(bell())
            .child(list().element_ref(&panel).focusable(true).role(AccessibilityRole::Dialog).label(called).max_h(space::S16 * 7.0))
            .into_element()
    })
}
