//! 0183 Drawer: a panel that slides in from an edge of the screen, for work beside the page.

use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{named, scrim_style},
        text::typeset,
    },
    tokens::{color, opacity, radius, shadow, space, stroke, text},
};

/// The edge a [`Drawer`] comes from; `right` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DrawerVariant {
    /// The right edge.
    #[default]
    Right,
    /// The left edge.
    Left,
    /// Alias 0184 Sheet: the bottom edge, with a handle that moves it between half and nearly full height.
    Bottom,
}

/// The props of [`Drawer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DrawerProps {
    /// Shown while true; the app sets it to false on `close`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title.
    pub title: Prop<SharedString>,
    /// What screen readers call the close button.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// What screen readers call the handle of the `bottom` look.
    #[prop(default)]
    pub grabber: Prop<SharedString>,
    /// The edge it comes from.
    #[prop(default)]
    pub variant: Prop<DrawerVariant>,
    /// The body; it scrolls when it is taller than the panel, and what has `mt-auto` stands at its end.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What a [`Drawer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrawerEvent {
    /// The close button, Escape, a press beside it or, from the bottom, a swipe down asked it to close.
    Close,
}

/// The share of the screen a panel at a side takes, up to `WIDTH`.
const SHARE: f32 = 0.85;
const WIDTH: f32 = 6.0 * space::S16.0;

/// The widest the title and the body get in a panel at the bottom.
const COLUMN: f32 = 10.0 * space::S16.0;

/// The share of the screen a panel at the bottom takes when it is raised; half of it is too little on a screen lower than `LOW`.
const RAISED: SheetDetent = SheetDetent::Fraction(Percentage(0.92));
const LOW: f32 = 9.0 * space::S16.0;

/// A modal panel over the page; it slides out the way it came in.
#[component]
pub fn Drawer(props: DrawerProps, cx: Scope<DrawerEvent>) -> impl IntoElement {
    let bottom = move || props.variant.get() == DrawerVariant::Bottom;
    let column = move || view().w_full().style_when(bottom, |s| s.max_w(px(COLUMN)).self_center());
    // The glyph, not its button, stands as far from the edge as the title.
    let bar = column()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .pl(space::S6)
        .pr(space::S4)
        .py(space::S3)
        .child(typeset(text(props.title), text::TITLE).flex_1().role(AccessibilityRole::Header))
        .child(named(
            move || props.close.get(),
            move || icon_button().glyph(IconGlyph::Close).label(props.close).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(move || cx.emit(DrawerEvent::Close)),
        ));
    let body = scroll().flex_1().child(column().min_h(relative(1.0)).gap(space::S4).px(space::S6).pt(space::S1).pb(space::S6).child(props.children));
    let ring = format!("rounded-full focus-visible:ring-[{}px] focus-visible:ring-ring/{}", stroke::RING.0, opacity::RING * 100.0);
    nsh_base::sheet()
        .open(move || Some(props.open.get()))
        .side(move || match props.variant.get() {
            DrawerVariant::Right => Placement::Right,
            DrawerVariant::Left => Placement::Left,
            DrawerVariant::Bottom => Placement::Bottom,
        })
        .on_open_change(move |e: &nsh_base::SheetEvent| {
            if let nsh_base::SheetEvent::OpenChange(false, _) = e {
                cx.emit(DrawerEvent::Close);
            }
        })
        .accessibility_label(move || Some(props.title.get()))
        .close_on_swipe(bottom)
        .detents(move || if bottom() { vec![SheetDetent::Medium, RAISED] } else { vec![] })
        .default_detent((window().height.0 < LOW).then_some(RAISED))
        .grabber(move || bottom() && !props.grabber.with(|g| g.is_empty()))
        .grabber_accessibility_label(move || Some(props.grabber.get()))
        .grabber_class(Some(SharedString::from(ring)))
        .grabber_style(|s| s.self_center().w(space::S16).h(touch_height(space::S5)).items_center().justify_center())
        .grabber_content(view().w(space::S10).h(space::S1).rounded(radius::FULL).bg(color::input))
        .backdrop_style(scrim_style)
        .popup_style(move |s| {
            let s = s.bg(color::popover).text_color(color::popover_foreground).border_color(color::border).shadow(shadow::LG);
            let beside = |s: StyleRefinement| s.w(relative(SHARE)).max_w(px(WIDTH)).h_full().py_safe_area();
            match props.variant.get() {
                DrawerVariant::Right => beside(s).border_l(stroke::BORDER),
                DrawerVariant::Left => beside(s).border_r(stroke::BORDER),
                DrawerVariant::Bottom => s.w_full().border_t(stroke::BORDER).rounded_t(radius::LG).pb_safe_area(),
            }
        })
        .child(bar)
        .child(body)
}
