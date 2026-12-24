//! 0180 HamburgerMenu: the app's destinations behind three bars, in a drawer from the side or in a panel that unfolds below.

use nsh_core::{TransformKind, element::linked_signal, prelude::*};

use crate::{
    adaptive::touch_slop,
    motion::animate,
    styled::{
        button::{ButtonVariant, face},
        look::{choices, says, scrim_style},
        menu::hugged,
        nav_item::nav_item,
        text::typeset,
    },
    tokens::{self, color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`HamburgerMenu`]; `drawer` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HamburgerMenuVariant {
    /// A drawer slides in from the left over the page.
    #[default]
    Drawer,
    /// A panel unfolds below the button and moves the page down.
    Panel,
}

/// The props of [`HamburgerMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HamburgerMenuProps {
    /// What screen readers call the button while the menu is closed, and the menu.
    pub open: Prop<SharedString>,
    /// What screen readers call the button while the menu is open; empty keeps `open`.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// The destinations.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The index of the destination the user is at.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A line at the foot of the menu; empty shows none.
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

/// The width of the drawer: 320 pt, less on a narrower screen.
const WIDTH: f32 = space::S16.0 * 5.0;

/// The bars of the menu icon on its grid: their length and how far the outer ones are from the middle one.
const BAR: (f32, f32) = (16.0, 6.0);

/// How far the outer bars turn to cross, in degrees.
const CROSS: f32 = 45.0;

/// A button whose bars cross while its menu is open; a choice closes the menu.
#[component]
pub fn HamburgerMenu(props: HamburgerMenuProps, cx: Scope<HamburgerMenuEvent>) -> impl IntoElement {
    let shown = signal(false);
    let current = linked_signal(move || props.current.get());
    let crossed = animated_value(0.0);
    effect(move || animate(&crossed, if shown.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let button = move || {
        let scale = tokens::icon::DEFAULT.0 / tokens::icon::PATH_GRID;
        let (length, apart) = (px(BAR.0 * scale), BAR.1 * scale);
        let bar = move || view().absolute().w(length).h(px(tokens::icon::STROKE * scale)).rounded(radius::FULL).bg(color::foreground);
        let outer = move |side: f32| {
            bar()
                .bind_transform(TransformKind::TranslateY, &crossed.interpolate(&[0.0, 1.0], &[apart * side, 0.0]))
                .bind_transform(TransformKind::Rotate, &crossed.interpolate(&[0.0, 1.0], &[0.0, -CROSS * side]))
        };
        let button = nsh_base::button()
            .accessibility_label(move || Some(if shown.get() && props.close.with(|c| says(c)) { props.close.get() } else { props.open.get() }))
            .on_press(move || shown.update(|s| *s = !*s))
            .hit_slop(touch_slop(nsh_core::Size::new(size::CONTROL, size::CONTROL)))
            .size(size::CONTROL)
            .items_center()
            .justify_center();
        face(button, || ButtonVariant::Ghost).child(outer(-1.0)).child(bar().bind_opacity(&crossed.interpolate(&[0.0, 1.0], &[1.0, 0.0]))).child(outer(1.0))
    };
    let places = choices(props.items);
    let any = move || !places.with(Vec::is_empty);
    let item = move |place: ReadSignal<(usize, SharedString)>, _: ReadSignal<usize>| {
        nav_item().label(move || place.with(|p| p.1.clone())).current(move || current.get() as usize == place.with(|p| p.0)).on_press(move || {
            let at = place.with_untracked(|p| p.0) as u32;
            current.set(at);
            shown.set(false);
            cx.emit(HamburgerMenuEvent::Navigate(at));
        })
    };
    let list = move || view().role(AccessibilityRole::Navigation).label(props.open).gap(space::S1).child(each(move || places.get(), |p: &(usize, SharedString)| p.0, item));
    let foot = move || dynamic(move || props.footer.with(|f| says(f)).then(|| typeset(text(props.footer), text::BODY).px(space::S2).py(space::S2).text_color(color::muted_foreground)));
    // Without a destination there is nothing to open.
    effect(move || {
        if !any() {
            shown.set(false);
        }
    });
    when(any, move || dynamic(move || {
        if props.variant.get() == HamburgerMenuVariant::Panel {
            let panel = move || {
                let unfold = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
                animate(&unfold, 1.0, motion::BASE, motion::OUT);
                view()
                    .pt(space::S2)
                    .gap(space::S2)
                    .bind_opacity(&unfold)
                    .bind_transform(TransformKind::TranslateY, &unfold.interpolate(&[0.0, 1.0], &[-space::S2.0, 0.0]))
                    .child(list())
                    .child(foot())
            };
            return view().w_full().child(hugged(button())).child(when(shown, panel)).into_element();
        }
        let drawer = nsh_base::sheet()
            .open(move || Some(shown.get()))
            .side(Placement::Left)
            .on_open_change(move |e: &nsh_base::SheetEvent| {
                if let nsh_base::SheetEvent::OpenChange(next, _) = e {
                    shown.set(*next);
                }
            })
            .accessibility_label(move || Some(props.open.get()))
            .popup_style(|s| {
                s.w(px(WIDTH))
                    .max_w(relative(0.85))
                    .h_full()
                    .gap(space::S2)
                    .pt_safe_area_plus(space::S3)
                    .pb_safe_area_plus(space::S3)
                    .pl_safe_area_plus(space::S3)
                    .pr(space::S3)
                    .bg(color::background)
                    .text_color(color::foreground)
                    .border_r(stroke::BORDER)
                    .border_color(color::border)
                    .shadow(shadow::LG)
            })
            .backdrop_style(scrim_style)
            .child(hugged(button()))
            .child(scroll().flex_1().child(list()))
            .child(foot());
        hugged(button()).child(drawer).into_element()
    }))
}
