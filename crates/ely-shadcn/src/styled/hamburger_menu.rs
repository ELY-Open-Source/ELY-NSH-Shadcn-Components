//! 0180 HamburgerMenu: the app's destinations behind three bars on small screens, a drawer from the side or a panel below (reference image 6 header strip, image 2 channel strip).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`HamburgerMenu`]; `drawer` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HamburgerMenuVariant {
    /// A drawer slides in from the leading side over the screen.
    #[default]
    Drawer,
    /// A panel unfolds below the key, pushing the page down.
    Panel,
}

/// The props of [`HamburgerMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HamburgerMenuProps {
    /// What screen readers hear on the key while closed.
    pub open: Prop<SharedString>,
    /// What screen readers hear on the key while open.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// The destinations.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The destination the user is at.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The line at the foot of the menu.
    #[prop(default)]
    pub footer: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HamburgerMenuVariant>,
}

/// What a [`HamburgerMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HamburgerMenuEvent {
    /// A destination was chosen: its index.
    #[args(index)]
    Navigate(u32),
}

/// A hamburger menu: the three bars fold into a cross as the menu opens.
#[component]
pub fn HamburgerMenu(props: HamburgerMenuProps, cx: Scope<HamburgerMenuEvent>) -> impl IntoElement {
    let drawer = move || props.variant.get() == HamburgerMenuVariant::Drawer;
    let shown = signal(false);
    let current = signal(props.current.get_untracked() as usize);
    effect(move || current.set(props.current.get() as usize));
    let fold = animated_value(0.0);
    effect(move || animate(&fold, if shown.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let reach = space::S1.0 + stroke::BORDER.0;
    let key = move || {
        let bar = |shift: f32, turn: f32| view().w(space::S5).h(stroke::BORDER).bg(color::foreground).bind_transform(TransformKind::TranslateY, &fold.interpolate(&[0.0, 1.0], &[0.0, shift])).bind_transform(TransformKind::Rotate, &fold.interpolate(&[0.0, 1.0], &[0.0, turn]));
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(if shown.get() { props.close.get() } else { props.open.get() }))
            .on_press(move || shown.update(|s| *s = !*s))
            .size(touch_height(size::CONTROL_LARGE))
            .items_center()
            .justify_center()
            .gap(space::S1)
            .rounded(radius::KEY)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(bar(reach, std::f32::consts::FRAC_PI_4))
            .child(view().w(space::S5).h(stroke::BORDER).bg(color::accent).bind_opacity(&fold.interpolate(&[0.0, 1.0], &[1.0, 0.0])))
            .child(bar(-reach, -std::f32::consts::FRAC_PI_4))
    };
    let entry = move |i: usize| {
        let here = move || current.get() == i;
        state_transition(nsh_base::link())
            .accessibility_label(move || Some(props.items.with(|t| t.get(i).cloned().unwrap_or_default())))
            .current(move || here())
            .on_press(move || {
                current.set(i);
                shown.set(false);
                cx.emit(HamburgerMenuEvent::Navigate(i as u32));
            })
            .flex_row()
            .items_center()
            .gap(space::S3)
            .h(touch_height(size::CONTROL_LARGE))
            .px(space::S4)
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(format!("{:02}", i + 1)), text::MICRO).text_color(move || if here() { color::accent() } else { color::muted_foreground() }))
            .child(typeset(text(move || props.items.with(|t| t.get(i).cloned().unwrap_or_default())), text::LABEL).uppercase().flex_1().text_color(color::foreground))
            .child(view().w(stroke::FOCUS).h(space::S4).bg(color::accent).style_when(move || !here(), |s| s.hidden()))
    };
    let body = move || {
        view()
            .accessible(true)
            .role(AccessibilityRole::Navigation)
            .label(props.open)
            .child(dynamic(move || view().children((0..props.items.with(Vec::len)).map(entry))))
            .child(typeset(text(props.footer), text::MICRO).uppercase().p(space::S4).text_color(color::muted_foreground))
    };
    view()
        .w_full()
        .child(key())
        .child(dynamic(move || {
            if !drawer() {
                let unfold = animated_value(0.0);
                if !reduce_motion() {
                    unfold.keyframes([Keyframe::new(-space::S3.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                }
                return view().border_t(stroke::BORDER).border_color(color::foreground).bg(color::card).overflow_hidden().style_when(move || !shown.get(), |s| s.hidden()).child(body().bind_transform(TransformKind::TranslateY, &unfold)).into_element();
            }
            nsh_base::sheet()
                .open(move || Some(shown.get()))
                .side(Placement::Left)
                .on_open_change(move |e: &nsh_base::SheetEvent| {
                    if let nsh_base::SheetEvent::OpenChange(next, _) = e {
                        shown.set(*next);
                    }
                })
                .accessibility_label(move || Some(props.open.get()))
                .popup_style(|s| s.w(space::S9 * 6.0).h_full().bg(color::card).border_r(stroke::BORDER).border_color(color::foreground))
                .backdrop_style(|s| s.bg(color::foreground).opacity(0.4))
                .child(view().p(space::S2).border_b(stroke::BORDER).border_color(color::foreground).child(key()))
                .child(body())
                .into_element()
        }))
}
