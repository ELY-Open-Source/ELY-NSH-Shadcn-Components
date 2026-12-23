//! 0186 Popover: a key that opens a titled card tied to it, for detail or small tasks beside the work (reference image 1 callout leaders, image 3 DROPDOWN panel).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, Size, icon_button,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon::{IconGlyph, icon}, select::{popup, popup_away}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Popover`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PopoverVariant {
    /// A card panel with an ink title rule.
    #[default]
    Card,
    /// An ink panel with bone type.
    Ink,
}

/// The props of [`Popover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    /// The key's name.
    pub trigger: Prop<SharedString>,
    /// The card's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// What screen readers hear on the close key.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PopoverVariant>,
    /// The card's body.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// What a [`Popover`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopoverEvent {
    /// It opened (`true`) or closed (`false`).
    Toggle(bool),
}

/// A popover: the key's info glyph turns as the card drops in beside it.
#[component]
pub fn Popover(props: PopoverProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let ink = move || props.variant.get() == PopoverVariant::Ink;
    let open = signal(false);
    let turn = animated_value(0.0);
    effect(move || animate(&turn, if open.get() { std::f32::consts::FRAC_PI_4 } else { 0.0 }, motion::BASE, motion::OUT));
    let set = move |next: bool| {
        open.set(next);
        cx.emit(PopoverEvent::Toggle(next));
    };
    let key = state_transition(nsh_base::button())
        .accessibility_label(move || Some(props.trigger.get()))
        .flex_row()
        .items_center()
        .gap(space::S2)
        .self_start()
        .h(touch_height(size::CONTROL))
        .px(space::S3)
        .rounded(radius::KEY)
        .border(stroke::BORDER)
        .border_color(move || if open.get() { color::accent() } else { color::foreground() })
        .bg(color::card)
        .hover(|s| s.bg(color::muted))
        .focus_visible(|s| s.border_color(color::ring))
        .child(view().bind_transform(TransformKind::Rotate, &turn).child(icon().glyph(IconGlyph::Plus).size(Size::Small)))
        .child(typeset(text(props.trigger), text::LABEL).uppercase().text_color(color::foreground));
    nsh_base::popover()
        .open(move || Some(open.get()))
        .on_open_change(move |e: &nsh_base::PopoverEvent| {
            if let nsh_base::PopoverEvent::OpenChange(next, _) = e {
                set(*next);
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(space::S2)
        .popup_style(popup)
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .trigger(key)
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::Dialog)
                .label(props.title)
                .w(space::S9 * 5.0)
                .bg(move || if ink() { color::foreground() } else { color::card() })
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .pl(space::S3)
                        .border_b(stroke::BORDER)
                        .border_color(move || if ink() { color::background() } else { color::foreground() })
                        .child(view().size(space::S2).bg(color::accent))
                        .child(typeset(text(props.title), text::LABEL).uppercase().flex_1().role(AccessibilityRole::Header).text_color(move || if ink() { color::background() } else { color::foreground() }))
                        .child(icon_button().glyph(IconGlyph::Close).label(props.close).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || set(false))),
                )
                .child(view().p(space::S3).gap(space::S2).text_color(move || if ink() { color::background() } else { color::foreground() }).child(props.children)),
        )
}
