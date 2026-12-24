//! 0179 AppSwitcher: the apps of a suite behind a button that names the one in use.

use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::state_transition,
    styled::{
        button::ButtonVariant,
        icon::{IconGlyph, IconVariant, icon},
        look::{heading, popup, popup_away, ringed, says, told},
        menu::{DROP, hugged, opener},
        side_bar::code,
        text::typeset,
    },
    tokens::{TypeStyle, color, radius, size, space, stroke, text},
};

/// The look of an [`AppSwitcher`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AppSwitcherVariant {
    /// Tiles three to a row, two on narrow screens.
    #[default]
    Grid,
    /// A row for each app.
    List,
}

/// The props of [`AppSwitcher`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppSwitcherProps {
    /// The heading over the apps; screen readers name the button by it.
    pub label: Prop<SharedString>,
    /// The names of the apps.
    #[prop(default)]
    pub apps: Prop<Vec<SharedString>>,
    /// What each app does; missing lines show nothing.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// The icon of each app; an app without one shows the first two letters of its name.
    #[prop(default)]
    pub glyphs: Prop<Vec<IconGlyph>>,
    /// The index of the app in use.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers say for an app, `{app}` its name; empty says the name.
    #[prop(default)]
    pub open: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AppSwitcherVariant>,
}

/// What an [`AppSwitcher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AppSwitcherEvent {
    /// Another app was chosen: its index.
    #[args(index)]
    Switch(u32),
}

/// The width of the grid: 512 pt.
const GRID: f32 = space::S16.0 * 8.0;

/// The width of the list: 320 pt.
const LIST: f32 = space::S16.0 * 5.0;

/// The app in use has a filled mark and a check; a press on it only closes the menu.
#[component]
pub fn AppSwitcher(props: AppSwitcherProps, cx: Scope<AppSwitcherEvent>) -> impl IntoElement {
    let list = move || props.variant.get() == AppSwitcherVariant::List;
    let compact = || horizontal_size_class() == SizeClass::Compact;
    let (shown, room) = (signal(false), signal(None::<Points>));
    let current = linked_signal(move || props.current.get() as usize);
    let of = move |list: Prop<Vec<SharedString>>, i: usize| list.with(|l| l.get(i).cloned().unwrap_or_default());
    let mark = move |i: usize, side: Points, filled: bool| {
        view()
            .size(side)
            .flex_shrink(0.0)
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .bg(move || if filled { color::primary() } else { color::muted() })
            .text_color(move || if filled { color::primary_foreground() } else { color::foreground() })
            .child(dynamic(move || match props.glyphs.with(|g| g.get(i).copied()) {
                Some(glyph) => icon().glyph(glyph).size(Size::Small).into_element(),
                None => typeset(text(move || code(&of(props.apps, i))), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }).into_element(),
            }))
    };
    let tile = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        let here = move || current.get() == i;
        let words = move || {
            view()
                .style_when(list, |s| s.flex_1().min_w(space::S0))
                .child(typeset(text(move || of(props.apps, i)).number_of_lines(1), text::LABEL))
                .child(dynamic(move || says(&of(props.descriptions, i)).then(|| typeset(text(move || of(props.descriptions, i)), text::CAPTION).text_color(color::muted_foreground))))
        };
        let check = move || dynamic(move || here().then(|| icon().glyph(IconGlyph::Check).size(Size::Small)));
        let side = size::CONTROL_SMALL;
        let link = nsh_base::link()
            .accessibility_label(move || Some(if !props.open.with(|o| says(o)) { of(props.apps, i) } else { SharedString::from(props.open.with(|o| o.replace("{app}", &of(props.apps, i)))) }))
            .current(here)
            .on_press(move || {
                shown.set(false);
                if current.get_untracked() != i {
                    current.set(i);
                    cx.emit(AppSwitcherEvent::Switch(i as u32));
                }
            })
            .min_h(touch_height(size::CONTROL))
            .p(space::S2)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .child(dynamic(move || {
                if list() {
                    view().flex_row().items_center().gap(space::S3).child(mark(i, side, here())).child(words()).child(check())
                } else {
                    view().gap(space::S2).child(view().flex_row().items_start().justify_between().child(mark(i, side, here())).child(check())).child(words())
                }
            }));
        state_transition(link)
    };
    let apps = told(props.apps);
    // Without an app there is nothing to open.
    effect(move || {
        if apps.with(Vec::is_empty) {
            shown.set(false);
        }
    });
    let button = opener(nsh_base::button(), || ButtonVariant::Outline)
        .accessibility_label(move || Some(props.label.get()))
        .hit_slop(touch_slop(nsh_core::Size::new(size::TOUCH_MIN, size::CONTROL_LARGE)))
        .h(size::CONTROL_LARGE)
        .max_w(relative(1.0))
        .pl(space::S2)
        .pr(space::S2_5)
        .child(dynamic(move || {
            let at = current.get();
            says(&of(props.apps, at)).then(|| mark(at, space::S6, true))
        }))
        .child(text(move || Some(of(props.apps, current.get())).filter(|name| says(name)).unwrap_or_else(|| props.label.get())).number_of_lines(1).flex_shrink(1.0))
        .child(icon().glyph(IconGlyph::ChevronsUpDown).variant(IconVariant::Muted).size(Size::Small));
    let popover = nsh_base::popover()
        .max_w(relative(1.0))
        .open(move || Some(shown.get()))
        .on_open_change(move |e: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                shown.set(*next);
            }
        })
        .on_position(move |e: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::Position(_, _, available) = e {
                room.set(Some(available.height));
            }
        })
        .align(Align::Start)
        .offset(DROP)
        .margin(space::S2)
        .popup_style(|s| popup(s).p(space::S0))
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .trigger(button)
        .child(
            scroll().max_h(move || room.get().unwrap_or_else(|| window().height)).child(
                view()
                    .role(AccessibilityRole::Group)
                    .label(props.label)
                    .w(move || px(if list() { LIST } else { GRID }).min(window().width - space::S2 * 2.0 - stroke::BORDER * 2.0))
                    .p(space::S1)
                    .child(text(props.label).style_with(heading))
                    .child(
                        view()
                            .grid()
                            .grid_cols(move || match (list(), compact()) {
                                (true, _) => 1_u16,
                                (_, true) => 2,
                                _ => 3,
                            })
                            .child(each(move || apps.get(), |i: &usize| *i, tile)),
                    ),
            ),
        );
    hugged(popover).style_when(move || apps.with(Vec::is_empty), |s| s.hidden())
}
