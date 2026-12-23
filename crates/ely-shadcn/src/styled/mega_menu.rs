//! 0174 MegaMenu: top-level names that open wide panels of link columns beside a featured note (reference image 1 parts list columns, image 6 header strip).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, button,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon::{IconGlyph, icon}, select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`MegaMenu`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MegaMenuVariant {
    /// Card panels, the feature on an ink plate.
    #[default]
    Panel,
    /// Columns only, no feature plate.
    Columns,
}

/// The props of [`MegaMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MegaMenuProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The top-level names.
    #[prop(default)]
    pub triggers: Prop<Vec<SharedString>>,
    /// The column headings of each name's panel.
    #[prop(default)]
    pub columns: Prop<Vec<Vec<SharedString>>>,
    /// The links of every column, columns counted across all panels in order.
    #[prop(default)]
    pub links: Prop<Vec<Vec<SharedString>>>,
    /// The featured note: its title, its text and its key.
    #[prop(default)]
    pub feature: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MegaMenuVariant>,
}

/// What a [`MegaMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MegaMenuEvent {
    /// A link was followed: its column, counted across all panels, and its index in the column.
    #[args(column, link)]
    Open(u32, u32),
    /// The feature's key was pressed.
    Feature,
}

/// A mega menu: the pointer over a name opens its panel, the links under it draw a vermilion underline.
#[component]
pub fn MegaMenu(props: MegaMenuProps, cx: Scope<MegaMenuEvent>) -> impl IntoElement {
    let open = signal(None::<usize>);
    let plain = move || props.variant.get() == MegaMenuVariant::Columns;
    let first = move |t: usize| props.columns.with(|c| c.iter().take(t).map(Vec::len).sum::<usize>());
    let note = move |at: usize| props.feature.with(|f| f.get(at).cloned().unwrap_or_default());
    let link = move |column: usize, i: usize| {
        let hot = signal(false);
        let under = animated_value(0.0);
        effect(move || animate(&under, if hot.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        let name = move || props.links.with(|l| l.get(column).and_then(|c| c.get(i)).cloned().unwrap_or_default());
        state_transition(nsh_base::link())
            .accessibility_label(move || Some(name()))
            .on_press(move || {
                open.set(None);
                cx.emit(MegaMenuEvent::Open(column as u32, i as u32));
            })
            .on_mouse_enter(move |_: &MouseEvent| hot.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hot.set(false))
            .self_start()
            .min_h(touch_height(size::CONTROL_SMALL))
            .justify_center()
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(name), text::BODY).text_color(color::foreground))
            .child(view().h(stroke::BORDER).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &under))
    };
    let column = move |t: usize, c: usize| {
        let at = first(t) + c;
        let heading = move || props.columns.with(|cols| cols.get(t).and_then(|row| row.get(c)).cloned().unwrap_or_default());
        let count = props.links.with(|l| l.get(at).map_or(0, Vec::len));
        view()
            .accessible(true)
            .role(AccessibilityRole::Group)
            .label(heading)
            .flex_1()
            .min_w(space::S9 * 3.0)
            .gap(space::S1)
            .child(typeset(text(heading), text::MICRO).uppercase().pb(space::S1).border_b(stroke::HAIRLINE).border_color(color::border).text_color(color::muted_foreground))
            .children((0..count).map(move |i| link(at, i)))
    };
    let panel = move |t: usize| {
        let count = props.columns.with(|c| c.get(t).map_or(0, Vec::len));
        view()
            .flex_row()
            .flex_wrap()
            .gap(space::S5)
            .p(space::S4)
            .max_w(space::S9 * 16.0)
            .children((0..count).map(move |c| column(t, c)))
            .child(
                view()
                    .min_w(space::S9 * 4.0)
                    .flex_1()
                    .gap(space::S2)
                    .p(space::S4)
                    .rounded(radius::MICRO)
                    .bg(color::foreground)
                    .style_when(plain, |s| s.hidden())
                    .child(view().w(space::S4).h(stroke::BORDER).bg(color::accent))
                    .child(typeset(text(move || note(0)), text::TITLE).uppercase().text_color(color::background))
                    .child(typeset(text(move || note(1)), text::BODY).text_color(color::background))
                    .child(button().label(Prop::bind(move || note(2))).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(MegaMenuEvent::Feature))),
            )
    };
    let entry = move |t: usize| {
        let on = move || open.get() == Some(t);
        let turn = animated_value(0.0);
        effect(move || animate(&turn, if on() { std::f32::consts::PI } else { 0.0 }, motion::BASE, motion::OUT));
        let name = move || props.triggers.with(|n| n.get(t).cloned().unwrap_or_default());
        let trigger = state_transition(nsh_base::button())
            .accessibility_label(move || Some(name()))
            .on_mouse_enter(move |_: &MouseEvent| open.set(Some(t)))
            .flex_row()
            .items_center()
            .gap(space::S1)
            .h(touch_height(size::CONTROL_LARGE))
            .px(space::S3)
            .border_b(stroke::BORDER)
            .border_color(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(name), text::LABEL).uppercase().text_color(color::foreground))
            .child(view().bind_transform(TransformKind::Rotate, &turn).child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small)));
        nsh_base::popover()
            .open(move || Some(on()))
            .on_open_change(move |e: &nsh_base::PopoverEvent| {
                if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                    if *next {
                        open.set(Some(t));
                    } else if on() {
                        open.set(None);
                    }
                }
            })
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(space::S1)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .trigger(trigger)
            .child(panel(t))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .w_full()
        .flex_row()
        .flex_wrap()
        .gap(space::S1)
        .px(space::S2)
        .bg(color::card)
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .child(dynamic(move || view().flex_row().flex_wrap().children((0..props.triggers.with(Vec::len)).map(entry))))
}
