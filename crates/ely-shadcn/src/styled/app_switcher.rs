//! 0179 AppSwitcher: the suite's apps behind one key, each a coded tile, the one in use marked (reference image 2 module rack, image 1 numbered callouts).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`AppSwitcher`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AppSwitcherVariant {
    /// Tiles in a grid of three, each with its description.
    #[default]
    Grid,
    /// One row per app: the code plate, the name, the description.
    Strip,
}

/// The props of [`AppSwitcher`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AppSwitcherProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The apps.
    #[prop(default)]
    pub apps: Prop<Vec<SharedString>>,
    /// What each app does.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// The app in use.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers hear on an app; `{app}` is its name.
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

/// The first two letters of an app, on its plate.
fn code(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).take(2).collect()
}

/// An app switcher: the key's four squares turn a quarter as the tiles drop in.
#[component]
pub fn AppSwitcher(props: AppSwitcherProps, cx: Scope<AppSwitcherEvent>) -> impl IntoElement {
    let strip = move || props.variant.get() == AppSwitcherVariant::Strip;
    let shown = signal(false);
    let current = signal(props.current.get_untracked() as usize);
    effect(move || current.set(props.current.get() as usize));
    let turn = animated_value(0.0);
    effect(move || animate(&turn, if shown.get() { std::f32::consts::FRAC_PI_2 } else { 0.0 }, motion::BASE, motion::OUT));
    let name = move |i: usize| props.apps.with(|a| a.get(i).cloned().unwrap_or_default());
    let plate = move |i: usize, here: bool| {
        view()
            .size(size::CONTROL)
            .items_center()
            .justify_center()
            .rounded(radius::KEY)
            .bg(if here { color::accent() } else { color::foreground() })
            .child(typeset(text(code(&name(i))), text::LABEL).uppercase().text_color(if here { color::accent_foreground() } else { color::background() }))
    };
    let tile = move |i: usize| {
        let here = current.get() == i;
        state_transition(nsh_base::link())
            .accessibility_label(move || Some(SharedString::from(props.open.with(|o| o.replace("{app}", &name(i))))))
            .current(here)
            .on_press(move || {
                shown.set(false);
                if current.get() != i {
                    current.set(i);
                    cx.emit(AppSwitcherEvent::Switch(i as u32));
                }
            })
            .gap(space::S2)
            .p(space::S3)
            .min_h(touch_height(size::CONTROL_LARGE))
            .rounded(radius::MICRO)
            .border(stroke::HAIRLINE)
            .border_color(if here { color::accent() } else { color::border() })
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .style_when(strip, |s| s.flex_row().items_center().gap(space::S3).w_full())
            .style_when(move || !strip(), |s| s.w(space::S9 * 3.0))
            .child(plate(i, here))
            .child(
                view()
                    .flex_1()
                    .gap(space::S1)
                    .child(typeset(text(name(i)), text::LABEL).uppercase().text_color(color::foreground))
                    .child(typeset(text(props.descriptions.with(|d| d.get(i).cloned().unwrap_or_default())), text::MICRO).text_color(color::muted_foreground)),
            )
    };
    let squares = view()
        .flex_row()
        .flex_wrap()
        .w(space::S4)
        .gap(stroke::BORDER)
        .bind_transform(TransformKind::Rotate, &turn)
        .children((0..4).map(|k| view().size(space::S2 - stroke::HAIRLINE).bg(if k == 0 { color::accent() } else { color::foreground() })));
    let key = state_transition(nsh_base::button())
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(touch_height(size::CONTROL_LARGE))
        .px(space::S3)
        .rounded(radius::KEY)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .hover(|s| s.bg(color::muted))
        .focus_visible(|s| s.border_color(color::ring))
        .child(squares)
        .child(typeset(text(move || name(current.get())), text::LABEL).uppercase().text_color(color::foreground));
    nsh_base::popover()
        .open(move || Some(shown.get()))
        .on_open_change(move |e: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                shown.set(*next);
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(space::S1)
        .popup_style(popup)
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .trigger(key)
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::Group)
                .label(props.label)
                .p(space::S2)
                .gap(space::S2)
                .max_w(space::S9 * 10.0)
                .style_when(move || !strip(), |s| s.flex_row().flex_wrap())
                .style_when(strip, |s| s.w(space::S9 * 7.0))
                .child(typeset(text(props.label), text::MICRO).uppercase().w_full().pb(space::S1).border_b(stroke::HAIRLINE).border_color(color::border).text_color(color::muted_foreground))
                .child(dynamic(move || view().gap(space::S2).style_when(move || !strip(), |s| s.flex_row().flex_wrap()).children((0..props.apps.with(Vec::len)).map(tile)))),
        )
}
