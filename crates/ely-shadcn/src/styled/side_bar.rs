//! 0164 SideBar: the destinations of an app in groups down its side, folding to a strip of icons.

use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
        look::{heading, ringed, says},
        nav_item::nav_item,
        text::typeset,
        tooltip::bubble,
    },
    tokens::{TypeStyle, color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`SideBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SideBarVariant {
    /// Flush with the app's edge, a line between it and the page.
    #[default]
    Default,
    /// A rounded card with a shadow, off the app's edges.
    Floating,
}

/// The props of [`SideBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SideBarProps {
    /// What screen readers call it and the button that folds it.
    pub label: Prop<SharedString>,
    /// The headings of the groups.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// The destinations.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The group of each destination, an index in `sections`; those without one come first.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// The icon of each destination; one without shows the first two letters of its name while folded.
    #[prop(default)]
    pub glyphs: Prop<Vec<IconGlyph>>,
    /// The index of the destination the user is at.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A status line at the foot; empty shows none.
    #[prop(default)]
    pub footer: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SideBarVariant>,
}

/// What a [`SideBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SideBarEvent {
    /// A destination was chosen: its index.
    #[args(index)]
    Navigate(u32),
}

/// The width of the open bar: 240 pt.
const WIDTH: f32 = space::S16.0 * 3.75;

/// The first two letters of a name, for a mark without an icon.
pub(crate) fn code(name: &str) -> SharedString {
    name.chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>().into()
}

/// The button that folds a bar to its icons and opens it again; screen readers hear `label`, expanded or not.
pub(crate) fn folder(label: impl Fn() -> SharedString + Copy + 'static, open: impl Fn() -> bool + Copy + 'static, flip: impl Fn() + 'static) -> nsh_base::ButtonElement {
    let side = touch_height(height(Size::Small));
    let button = nsh_base::button().accessibility_label(move || Some(label())).expanded(move || Some(open())).on_press(flip).size(side).items_center().justify_center();
    face(button, || ButtonVariant::Ghost).text_color(color::muted_foreground).child(icon().glyph(IconGlyph::PanelLeft).size(Size::Small))
}

/// Fades `element` in as it is made: what a bar shows once it is folded or open.
pub(crate) fn faded_in(element: View) -> View {
    let shown = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    animate(&shown, 1.0, motion::BASE, motion::OUT);
    element.bind_opacity(&shown)
}

/// Rows of links under their headings; the folded bar keeps their icons, and names them under a pointer.
#[component]
pub fn SideBar(props: SideBarProps, cx: Scope<SideBarEvent>) -> impl IntoElement {
    let folded = signal(false);
    let current = linked_signal(move || props.current.get() as usize);
    let name = move |i: usize| props.items.with(|t| t.get(i).cloned().unwrap_or_default());
    let glyph = move |i: usize| props.glyphs.with(|g| g.get(i).copied());
    let go = move |i: usize| {
        current.set(i);
        cx.emit(SideBarEvent::Navigate(i as u32));
    };
    // The group of destination `i`: 0 without one, else the place of its heading from 1.
    let group_of = move |i: usize| props.members.with(|m| m.get(i).map(|g| *g as usize)).filter(|g| *g < props.sections.with(Vec::len)).map_or(0, |g| g + 1);
    let members = move |g: usize| (0..props.items.with(Vec::len)).filter(|i| group_of(*i) == g && says(&name(*i))).collect::<Vec<_>>();
    let groups = move || (0..=props.sections.with(Vec::len)).filter(|g| !members(*g).is_empty()).collect::<Vec<_>>();
    let mark = move |i: usize| {
        let on = move || current.get() == i;
        let link = nsh_base::link()
            .current(on)
            .accessibility_label(move || Some(name(i)))
            .on_press(move || go(i))
            .tooltip(bubble(Prop::bind(move || name(i)), || false).placement(Placement::Right))
            .size(touch_height(size::CONTROL_SMALL))
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
            .bg(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::accent).text_color(color::foreground))
            .focus_visible(ringed)
            .child(dynamic(move || match glyph(i) {
                Some(glyph) => icon().glyph(glyph).size(Size::Small).into_element(),
                None => typeset(text(move || code(&name(i))), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }).into_element(),
            }));
        state_transition(link)
    };
    let row = move |i: usize| nav_item().label(move || name(i)).glyph(move || glyph(i)).current(move || current.get() == i).on_press(move || go(i));
    let group = move |narrow: bool, g: usize, place: ReadSignal<usize>| {
        let title = move || g.checked_sub(1).and_then(|at| props.sections.with(|t| t.get(at).cloned())).unwrap_or_default();
        view()
            .role(AccessibilityRole::Group)
            .label(title)
            .gap(space::S0_5)
            .child(dynamic(move || (!narrow && says(&title())).then(|| text(title).number_of_lines(1).style_with(heading))))
            .child(dynamic(move || (narrow && place.get() > 0).then(|| view().h(stroke::BORDER).mx(space::S1).mb(space::S1_5).bg(color::border))))
            .child(each(move || members(g), |i: &usize| *i, move |i, _| {
                let i = i.get_untracked();
                if narrow { mark(i).into_element() } else { row(i).into_element() }
            }))
    };
    let foot = move || {
        dynamic(move || {
            (!folded.get() && props.footer.with(|f| says(f))).then(|| {
                view().px(space::S4).py(space::S3).border_t(stroke::BORDER).border_color(color::border).child(typeset(text(props.footer).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground))
            })
        })
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .h_full()
        .w(move || if folded.get() { touch_height(size::CONTROL_SMALL) + space::S2 * 2.0 } else { px(WIDTH) })
        .flex_shrink(0.0)
        .overflow_hidden()
        .bg(color::background)
        .border_color(color::border)
        .style_with(move |s| match props.variant.get() {
            SideBarVariant::Default => s.border_r(stroke::BORDER),
            SideBarVariant::Floating => s.border(stroke::BORDER).rounded(radius::LG).bg(color::card).shadow(shadow::SM),
        })
        .child(view().flex_row().p(space::S2).child(folder(move || props.label.get(), move || !folded.get(), move || folded.update(|f| *f = !*f))))
        .child(scroll().flex_1().child(dynamic(move || {
            let narrow = folded.get();
            faded_in(view()).px(space::S2).pb(space::S2).gap(space::S3).child(each(groups, |g: &usize| *g, move |g, place| group(narrow, g.get_untracked(), place)))
        })))
        .child(foot())
}
