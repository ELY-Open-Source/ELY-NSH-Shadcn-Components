//! 0174 MegaMenu: the menus of a website's header, each a wide panel of link columns with a featured note beside them.

use std::time::Duration;

use nsh_base::OpenChangeReason;
use nsh_core::{prelude::*, time::now};

use crate::{
    Size,
    adaptive::{touch_height, touch_min, touch_slop},
    motion::state_transition,
    styled::{
        button::{ButtonVariant, button},
        look::{heading, named, popup, popup_away, ringed, says, told},
        menu::{chevron, opener},
        text::typeset,
        toolbar::apart,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`MegaMenu`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MegaMenuVariant {
    /// Link columns, the featured note beside them.
    #[default]
    Default,
    /// Link columns alone, whatever `feature` says.
    Columns,
}

/// The props of [`MegaMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MegaMenuProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the menus.
    #[prop(default)]
    pub triggers: Prop<Vec<SharedString>>,
    /// The headings of each menu's columns.
    #[prop(default)]
    pub columns: Prop<Vec<Vec<SharedString>>>,
    /// The links of every column, the columns counted across all menus in order.
    #[prop(default)]
    pub links: Prop<Vec<Vec<SharedString>>>,
    /// A line under each link, in the shape of `links`; missing ones show nothing.
    #[prop(default)]
    pub notes: Prop<Vec<Vec<SharedString>>>,
    /// The featured note: its title, its text and the label of its button; empty shows none.
    #[prop(default)]
    pub feature: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MegaMenuVariant>,
}

/// What a [`MegaMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MegaMenuEvent {
    /// A link was followed: its column, counted across all menus, and its index in the column.
    #[args(column, link)]
    Open(u32, u32),
    /// The button of the featured note was pressed.
    Feature,
}

/// The width of a column and of the featured note where there is room for them: 208 pt.
const COLUMN: f32 = space::S16.0 * 3.25;

/// How long the pointer may be away before the menu it opened closes.
const LINGER: f32 = motion::SLOW;

/// How long after the pointer opened a menu a press on its name does not close it.
const SETTLE: f32 = motion::EMPHASIS;

/// Names that open their panel under the pointer or on a press; it closes on a choice, a press outside, Escape, or once the pointer has left it.
#[component]
pub fn MegaMenu(props: MegaMenuProps, cx: Scope<MegaMenuEvent>) -> impl IntoElement {
    let open = signal(None::<usize>);
    let (pointed, leaving) = (stored(None), stored(None::<Spawned<()>>));
    let stay = move || {
        if let Some(clock) = leaving.replace(None) {
            clock.cancel();
        }
    };
    let enter = move |t: usize| {
        stay();
        if open.get_untracked() != Some(t) {
            pointed.replace(Some(now()));
            open.set(Some(t));
        }
    };
    let leave = move || {
        stay();
        leaving.replace(Some(set_timeout(Duration::from_millis(LINGER as u64), move || open.set(None))));
    };
    let compact = || horizontal_size_class() == SizeClass::Compact;
    let first = move |t: usize| props.columns.with(|c| c.iter().take(t).map(Vec::len).sum::<usize>());
    let note = move |at: usize| props.feature.with(|f| f.get(at).cloned().unwrap_or_default());
    // The links with a name in a column counted across all menus, and the columns of menu `t` that have some.
    let linked = move |column: usize| props.links.with(|l| l.get(column).map_or_else(Vec::new, |row| (0..row.len()).filter(|i| says(&row[*i])).collect::<Vec<_>>()));
    let filled = move |t: usize| (0..props.columns.with(|c| c.get(t).map_or(0, Vec::len))).filter(|c| !linked(first(t) + c).is_empty()).collect::<Vec<_>>();
    let featured = move || props.variant.get() == MegaMenuVariant::Default && (says(&note(0)) || says(&note(1)) || says(&note(2)));
    let names = told(props.triggers);
    let menus = computed(move || names.get().into_iter().filter(|t| featured() || !filled(*t).is_empty()).collect::<Vec<_>>());
    effect(move || {
        if open.get().is_some_and(|t| !menus.with(|m| m.contains(&t))) {
            open.set(None);
        }
    });
    let link = move |t: usize, c: usize, i: usize| {
        let column = move || first(t) + c;
        let of = move |list: Prop<Vec<Vec<SharedString>>>| list.with(|l| l.get(column()).and_then(|c| c.get(i)).cloned().unwrap_or_default());
        let link = nsh_base::link()
            .accessibility_label(move || Some(of(props.links)))
            .on_press(move || {
                open.set(None);
                cx.emit(MegaMenuEvent::Open(untracked(column) as u32, i as u32));
            })
            .min_h(touch_height(size::CONTROL_SMALL))
            .justify_center()
            .gap(space::S0_5)
            .p(space::S2)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .child(typeset(text(move || of(props.links)), text::LABEL))
            .child(dynamic(move || says(&of(props.notes)).then(|| typeset(text(move || of(props.notes)), text::BODY).text_color(color::muted_foreground))));
        state_transition(link)
    };
    let column = move |t: usize, c: usize| {
        let title = move || props.columns.with(|cols| cols.get(t).and_then(|row| row.get(c)).cloned().unwrap_or_default());
        view()
            .role(AccessibilityRole::Group)
            .label(title)
            .style_when(move || !compact(), |s| s.w(px(COLUMN)).flex_shrink(1.0))
            .child(dynamic(move || says(&title()).then(|| text(title).style_with(heading))))
            .child(each(move || linked(first(t) + c), |i: &usize| *i, move |i, _| link(t, c, i.get_untracked())))
    };
    let feature = move || {
        view()
            .style_when(move || !compact(), |s| s.w(px(COLUMN)).flex_shrink(1.0))
            .items_start()
            .gap(space::S1)
            .p(space::S4)
            .rounded(radius::MD)
            .bg(color::muted)
            .child(named(move || note(0), move || typeset(text(move || note(0)), text::LABEL)))
            .child(named(move || note(1), move || typeset(text(move || note(1)), text::BODY).text_color(color::muted_foreground)))
            .child(dynamic(move || {
                says(&note(2)).then(|| {
                    button().label(move || note(2)).variant(ButtonVariant::Outline).size(Size::Small).mt(space::S3).on_press(move || {
                        open.set(None);
                        cx.emit(MegaMenuEvent::Feature);
                    })
                })
            }))
    };
    let menu = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let t = index.get_untracked();
        let name = move || props.triggers.with(|n| n.get(t).cloned().unwrap_or_default());
        let (shown, room) = (signal(false), signal(None::<Points>));
        let trigger = opener(nsh_base::button(), || ButtonVariant::Ghost)
            .accessibility_label(move || Some(name()))
            .on_mouse_enter(move |_: &MouseEvent| enter(t))
            .on_mouse_leave(move |_: &MouseEvent| leave())
            .min_w(touch_min())
            .hit_slop(touch_slop(nsh_core::Size::new(size::TOUCH_MIN, size::CONTROL)))
            .h(size::CONTROL)
            .max_w(relative(1.0))
            .gap(space::S1)
            .pl(move || if compact() { space::S2 } else { space::S3 })
            .pr(move || if compact() { space::S1 } else { space::S2 })
            .child(text(name).number_of_lines(1).flex_shrink(1.0))
            .child(chevron(shown));
        let panel = move || {
            scroll().max_h(move || room.get().unwrap_or_else(|| window().height)).child(
                view()
                    .on_mouse_enter(move |_: &MouseEvent| stay())
                    .on_mouse_leave(move |_: &MouseEvent| leave())
                    .p(space::S2)
                    .gap(space::S2)
                    .style_when(move || !compact(), |s| s.flex_row())
                    .child(each(move || filled(t), |c: &usize| *c, move |c, _| column(t, c.get_untracked())))
                    .child(dynamic(move || featured().then(feature))),
            )
        };
        nsh_base::popover()
            .max_w(relative(1.0))
            .open(move || Some(open.get() == Some(t)))
            .on_open_change(move |e: &nsh_base::PopoverEvent| {
                let nsh_base::PopoverEvent::OpenChange(next, reason) = e else { return };
                let settling = pointed.get().is_some_and(|at| now().saturating_duration_since(at) < Duration::from_millis(SETTLE as u64));
                if *next {
                    open.set(Some(t));
                } else if open.get_untracked() == Some(t) && !(settling && *reason == OpenChangeReason::TriggerPress) {
                    open.set(None);
                }
            })
            .on_open(move || shown.set(true))
            .on_close(move || shown.set(false))
            .on_position(move |e: &nsh_base::PopoverEvent| {
                if let nsh_base::PopoverEvent::Position(_, _, available) = e {
                    room.set(Some(available.height));
                }
            })
            .align(Align::Start)
            .offset(space::S3)
            .margin(space::S2)
            .popup_style(|s| popup(s).p(space::S0))
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .trigger(trigger)
            .child(panel())
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_x(move || if compact() { space::S0 } else { space::S1 })
        .gap_y(apart(size::CONTROL))
        .child(each(move || menus.get(), |t: &usize| *t, menu))
}
