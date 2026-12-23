//! 0163 NavBar: the top bar of an app, its name, its sections and its keys; narrow screens fold the sections into a menu (reference image 1 title block, image 6 header strip).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, icon_button, menu_item,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon::IconGlyph, select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`NavBar`]; `bar` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum NavBarVariant {
    /// A card bar ruled in ink below, the name on an ink plate.
    #[default]
    Bar,
    /// An ink bar with bone sections.
    Ink,
}

/// The props of [`NavBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavBarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The app's name, on the plate at the left.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The sections.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The section the user is in.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers hear on the menu key of narrow screens.
    #[prop(default)]
    pub menu: Prop<SharedString>,
    /// What screen readers hear on the search key; empty shows none.
    #[prop(default)]
    pub search: Prop<SharedString>,
    /// What screen readers hear on the back key; empty shows none.
    #[prop(default)]
    pub back: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NavBarVariant>,
}

/// What a [`NavBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavBarEvent {
    /// A section was chosen: its index.
    #[args(index)]
    Navigate(u32),
    /// The back key was pressed.
    Back,
    /// The search key was pressed.
    Search,
}

/// The narrowest bar that shows the sections in a row.
const FOLD: f32 = space::S9.0 * 10.0;

/// A top bar: one vermilion bar slides and stretches under the current section.
#[component]
pub fn NavBar(props: NavBarProps, cx: Scope<NavBarEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == NavBarVariant::Ink;
    let face = move || if ink() { color::background() } else { color::foreground() };
    let wide = signal(0.0_f32);
    let folded = move || wide.get() < FOLD;
    let current = signal(props.current.get_untracked());
    effect(move || current.set(props.current.get()));
    let spans = signal(Vec::<(f32, f32)>::new());
    let x = animated_value(0.0);
    let w = animated_value(0.0);
    effect(move || {
        let at = current.get() as usize;
        if let Some((left, width)) = spans.with(|s| s.get(at).copied()) {
            animate(&x, left, motion::BASE, motion::OUT);
            animate(&w, width / stroke::HAIRLINE.0, motion::BASE, motion::OUT);
        }
    });
    let go = move |i: usize| {
        current.set(i as u32);
        cx.emit(NavBarEvent::Navigate(i as u32));
    };
    let name = move |i: usize| props.items.with(|t| t.get(i).cloned().unwrap_or_default());
    let section = move |i: usize| {
        let on = move || current.get() as usize == i;
        state_transition(nsh_base::link())
            .current(on)
            .accessibility_label(move || Some(name(i)))
            .on_press(move || go(i))
            .on_layout(move |b: &Bounds<Points>| {
                spans.update(|s| {
                    if s.len() <= i {
                        s.resize(i + 1, (0.0, 0.0));
                    }
                    s[i] = (b.origin.x.0, b.size.width.0);
                })
            })
            .h(touch_height(size::CONTROL_LARGE))
            .justify_center()
            .px(space::S3)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(move || name(i)), text::LABEL).uppercase().text_color(move || if on() { face() } else if ink() { color::muted() } else { color::muted_foreground() }))
    };
    let sections = view()
        .relative()
        .flex_row()
        .flex_1()
        .min_w(space::S0)
        .style_when(folded, |s| s.hidden())
        .child(dynamic(move || view().flex_row().children((0..props.items.with(Vec::len)).map(section))))
        .child(
            view()
                .absolute()
                .bottom(space::S0)
                .left(space::S0)
                .w(stroke::HAIRLINE)
                .h(stroke::BORDER)
                .bg(color::accent)
                .origin_left()
                .bind_transform(TransformKind::TranslateX, &x)
                .bind_transform(TransformKind::ScaleX, &w),
        );
    let menu = nsh_base::menu()
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(space::S1)
        .popup_style(popup)
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .trigger(icon_button().glyph(IconGlyph::Menu).label(props.menu).variant(IconButtonVariant::Quiet))
        .child(dynamic(move || {
            view().min_w(space::S9 * 3.0).py(space::S1).children((0..props.items.with(Vec::len)).map(move |i| menu_item().label(move || name(i)).on_select(move || go(i))))
        }));
    let key = move |glyph: IconGlyph, said: Prop<SharedString>, event: NavBarEvent| {
        icon_button().glyph(glyph).label(said).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(event.clone())).style_when(move || said.with(|s| s.is_empty()), |s| s.hidden())
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .w_full()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .px(space::S2)
        .bg(move || if ink() { color::foreground() } else { color::card() })
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(view().rotate(Radians(std::f32::consts::PI)).child(key(IconGlyph::ArrowRight, props.back, NavBarEvent::Back)))
        .child(view().style_when(move || !folded(), |s| s.hidden()).child(menu))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .px(space::S2)
                .py(space::S1)
                .rounded(radius::KEY)
                .bg(face)
                .child(view().size(space::S2).bg(color::accent))
                .child(typeset(text(props.title), text::TITLE).uppercase().number_of_lines(1).text_color(move || if ink() { color::foreground() } else { color::background() })),
        )
        .child(sections)
        .child(view().flex_1().style_when(move || !folded(), |s| s.hidden()))
        .child(key(IconGlyph::Search, props.search, NavBarEvent::Search))
}
