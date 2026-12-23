//! 0183 Drawer: a panel that slides over the screen from an edge for work beside the page, its title bar with a close key (reference image 2 side rack, image 6 header strip).

use nsh_core::prelude::*;

use crate::{
    IconButtonVariant, icon_button,
    adaptive::touch_height,
    styled::{icon::IconGlyph, text::typeset},
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`Drawer`]; `right` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DrawerVariant {
    /// From the trailing edge.
    #[default]
    Right,
    /// From the leading edge.
    Left,
    /// Alias 0184 Sheet: from the bottom, a grab handle on top that moves it between half and full height.
    Bottom,
}

/// The props of [`Drawer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title bar's text.
    pub title: Prop<SharedString>,
    /// What screen readers hear on the close key.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// What screen readers hear on the bottom look's grab handle.
    #[prop(default)]
    pub grabber: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DrawerVariant>,
    /// The body.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What a [`Drawer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrawerEvent {
    /// The close key, Escape, the backdrop or a swipe asked it to close.
    Close,
}

/// A drawer: the panel slides in from its edge over a dimmed page; the bottom look rests at half height and springs between heights.
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    let bottom = move || props.variant.get() == DrawerVariant::Bottom;
    let side = move || match props.variant.get() {
        DrawerVariant::Right => Placement::Right,
        DrawerVariant::Left => Placement::Left,
        DrawerVariant::Bottom => Placement::Bottom,
    };
    let bar = view()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .min_h(touch_height(size::PANEL_HEADER))
        .pl(space::S4)
        .pr(space::S2)
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .child(view().w(stroke::FOCUS).h(space::S4).bg(color::accent))
        .child(typeset(text(props.title), text::TITLE).uppercase().flex_1().role(AccessibilityRole::Header).text_color(color::card_foreground))
        .child(icon_button().glyph(IconGlyph::Close).label(props.close).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(DrawerEvent::Close)));
    nsh_base::sheet()
        .open(move || Some(props.open.get()))
        .side(side)
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(false, _) = e {
                cx.emit(DrawerEvent::Close);
            }
        })
        .accessibility_label(move || Some(props.title.get()))
        .grabber(bottom)
        .grabber_accessibility_label(move || Some(props.grabber.get()))
        .grabber_style(|s| s.self_center().w(space::S7).h(stroke::FOCUS).my(space::S2).rounded(radius::PILL).bg(color::muted_foreground))
        .detents(move || if bottom() { vec![SheetDetent::Medium, SheetDetent::Large] } else { Vec::new() })
        .popup_style(move |s| {
            let s = s.bg(color::card).border_color(color::foreground);
            match props.variant.get() {
                DrawerVariant::Right => s.w_full().max_w(space::S9 * 6.0).h_full().border_l(stroke::BORDER),
                DrawerVariant::Left => s.w_full().max_w(space::S9 * 6.0).h_full().border_r(stroke::BORDER),
                DrawerVariant::Bottom => s.w_full().border_t(stroke::BORDER).rounded_t(radius::STANDARD),
            }
        })
        .backdrop_style(|s| s.bg(color::foreground).opacity(0.4))
        .child(bar)
        .child(view().flex_1().p(space::S4).gap(space::S3).child(props.children))
}
