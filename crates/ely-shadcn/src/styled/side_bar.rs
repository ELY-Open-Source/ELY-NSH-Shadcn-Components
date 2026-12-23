//! 0164 SideBar: the sections of an app in grouped rows down the side, folding to a strip of module codes (reference image 2 channel strip labels, image 6 side rack).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, icon_button,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon::IconGlyph, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`SideBar`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SideBarVariant {
    /// A card panel ruled in ink at its edge.
    #[default]
    Panel,
    /// An ink panel with bone rows.
    Ink,
}

/// The props of [`SideBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SideBarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The group headings.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// The destinations.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each destination's group, an index in `sections`.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// The destination the user is at.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers hear on the fold key: to fold, then to unfold.
    #[prop(default)]
    pub toggle: Prop<Vec<SharedString>>,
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

/// A side rack: folding fades the names out, the vermilion rail slides to the chosen row.
#[component]
pub fn SideBar(props: SideBarProps, cx: Scope<SideBarEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == SideBarVariant::Ink;
    let face = move || if ink() { color::background() } else { color::foreground() };
    let quiet = move || if ink() { color::muted() } else { color::muted_foreground() };
    let folded = signal(false);
    let names = animated_value(1.0);
    effect(move || animate(&names, if folded.get() { 0.0 } else { 1.0 }, motion::BASE, motion::OUT));
    let current = signal(props.current.get_untracked());
    effect(move || current.set(props.current.get()));
    let tops = signal(Vec::<f32>::new());
    let heads = signal(Vec::<f32>::new());
    let y = animated_value(0.0);
    effect(move || {
        let at = current.get() as usize;
        let head = props.members.with(|m| m.get(at).copied()).and_then(|g| heads.with(|h| h.get(g as usize).copied()));
        if let (Some(top), Some(head)) = (tops.with(|t| t.get(at).copied()), head) {
            animate(&y, head + top, motion::BASE, motion::OUT);
        }
    });
    let name = move |i: usize| props.items.with(|t| t.get(i).cloned().unwrap_or_default());
    let code = move |i: usize| name(i).chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>();
    let row = move |i: usize| {
        let on = move || current.get() as usize == i;
        state_transition(nsh_base::link())
            .current(on)
            .accessibility_label(move || Some(name(i)))
            .on_press(move || {
                current.set(i as u32);
                cx.emit(SideBarEvent::Navigate(i as u32));
            })
            .on_layout(move |b: &Bounds<Points>| {
                tops.update(|t| {
                    if t.len() <= i {
                        t.resize(i + 1, 0.0);
                    }
                    t[i] = b.origin.y.0;
                })
            })
            .flex_row()
            .items_center()
            .gap(space::S3)
            .h(touch_height(size::CONTROL))
            .px(space::S3)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(
                typeset(text(move || code(i)), text::MICRO)
                    .uppercase()
                    .w(space::S5)
                    .text_center()
                    .rounded(radius::KEY)
                    .border(stroke::HAIRLINE)
                    .border_color(move || if on() { color::accent() } else { quiet() })
                    .text_color(move || if on() { color::accent() } else { quiet() }),
            )
            .child(typeset(text(move || name(i)), text::LABEL).uppercase().number_of_lines(1).flex_1().text_color(move || if on() { face() } else { quiet() }).bind_opacity(&names).style_when(folded, |s| s.hidden()))
    };
    let group = move |g: usize| {
        let heading = move || props.sections.with(|t| t.get(g).cloned().unwrap_or_default());
        let rows = props.members.with(|m| m.iter().enumerate().filter(|(_, at)| **at as usize == g).map(|(i, _)| i).collect::<Vec<_>>());
        view()
            .accessible(true)
            .role(AccessibilityRole::Group)
            .label(heading)
            .on_layout(move |b: &Bounds<Points>| {
                heads.update(|h| {
                    if h.len() <= g {
                        h.resize(g + 1, 0.0);
                    }
                    h[g] = b.origin.y.0;
                })
            })
            .pt(space::S3)
            .child(typeset(text(heading), text::MICRO).uppercase().px(space::S3).pb(space::S1).text_color(quiet).bind_opacity(&names).style_when(folded, |s| s.hidden()))
            .child(view().mx(space::S3).h(stroke::HAIRLINE).bg(quiet).style_when(move || !folded.get(), |s| s.hidden()))
            .children(rows.into_iter().map(row))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .h_full()
        .w(move || if folded.get() { size::CONTROL_LARGE + space::S6 } else { space::S9 * 4.0 })
        .bg(move || if ink() { color::foreground() } else { color::card() })
        .border_r(stroke::BORDER)
        .border_color(color::foreground)
        .child(
            view().flex_row().justify_end().p(space::S1).border_b(stroke::HAIRLINE).border_color(quiet).child(
                view().rotate(move || Radians(if folded.get() { 0.0 } else { std::f32::consts::PI })).child(
                    icon_button()
                        .glyph(IconGlyph::ArrowRight)
                        .label(Prop::bind(move || props.toggle.with(|t| t.get(usize::from(folded.get())).cloned().unwrap_or_default())))
                        .variant(IconButtonVariant::Quiet)
                        .on_press(move || folded.update(|f| *f = !*f)),
                ),
            ),
        )
        .child(
            scroll().flex_1().child(
                view()
                    .relative()
                    .pb(space::S3)
                    .child(dynamic(move || view().children((0..props.sections.with(Vec::len)).map(group))))
                    .child(view().absolute().top(space::S0).left(space::S0).w(stroke::BORDER).h(touch_height(size::CONTROL)).bg(color::accent).bind_transform(TransformKind::TranslateY, &y)),
            ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .p(space::S3)
                .border_t(stroke::HAIRLINE)
                .border_color(quiet)
                .style_when(move || props.footer.with(|f| f.is_empty()), |s| s.hidden())
                .child(view().size(space::S2).bg(color::accent))
                .child(typeset(text(props.footer), text::MICRO).uppercase().number_of_lines(1).text_color(quiet).bind_opacity(&names).style_when(folded, |s| s.hidden())),
        )
}
