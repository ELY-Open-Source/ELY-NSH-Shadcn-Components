//! 0034 ChipSelect: a set of chips that turn on and off on their own, a check in each one that is on.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, live_slop},
    motion::{spring, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        look::{dimmed, raised, ringed},
        radio_group::ring,
        text::typeset,
        text_field::caption,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`ChipSelect`]'s chosen chips; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChipSelectVariant {
    /// A border in the primary color around a faint fill of it.
    #[default]
    Outline,
    /// Filled in the primary color.
    Solid,
}

/// The props of [`ChipSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChipSelectProps {
    /// The heading above the chips; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// The chips' labels, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The chosen chips' labels; the set keeps what is chosen until the app sets another list.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The look of the chosen chips.
    #[prop(default)]
    pub variant: Prop<ChipSelectVariant>,
    /// The chip height: 24, 32 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ChipSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChipSelectEvent {
    /// The chosen chips changed: their labels, in the items' order.
    Change(Vec<String>),
}

/// A chip's height, the room beside its mark and the type of its word at `size`; on touch screens rows of chips stand 44 pt apart.
fn metrics(size: Size) -> (Points, Points, TypeStyle) {
    let (height, beside, word) = match size {
        Size::Small => (space::S6, space::S1, TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }),
        Size::Default => (size::CONTROL_SMALL, space::S2, text::LABEL),
        Size::Large => (size::CONTROL, space::S2_5, text::LABEL),
    };
    (if is_desktop() { height } else { size::TOUCH_MIN - space::S2 }, beside, word)
}

/// Chips that wrap; the arrow keys move between them, Space or Return turns one on or off.
#[component]
pub fn ChipSelect(props: ChipSelectProps, cx: Scope<ChipSelectEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let metrics = move || metrics(size.get());
    let chip = move |name: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        let on = move || chosen.with(|c| c.contains(&name.get()));
        let filled = move || on() && variant.get() == ChipSelectVariant::Solid;
        let pop = animated_value(if untracked(on) { 1.0 } else { 0.0 });
        effect(move || spring(&pop, if on() { 1.0 } else { 0.0 }, motion::SNAP));
        let paint = move || if filled() { (color::primary_foreground(), color::primary()) } else if on() { (color::primary(), color::primary_foreground()) } else { (raised(), color::foreground()) };
        let mark = state_transition(view())
            .size(move || ring(if size.get() == Size::Small { Size::Small } else { Size::Default }).0)
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .border(stroke::BORDER)
            .border_color(move || if on() { paint().0 } else { color::input() })
            .bg(move || paint().0)
            .text_color(move || paint().1)
            .child(view().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(IconGlyph::Check).size(Size::Small)));
        let chip = nsh_base::toggle()
            .pressed(move || on())
            .disabled(disabled)
            .accessibility_label(move || Some(name.get()))
            .hit_slop(move || live_slop(disabled.get(), nsh_core::Size::new(size::TOUCH_MIN, metrics().0)))
            .min_w(touch_min())
            .on_change(move |pressed: &bool| {
                let tag = name.get_untracked();
                let next: Vec<SharedString> = props.items.with_untracked(|items| {
                    items.iter().filter(|i| if **i == tag { *pressed } else { chosen.with_untracked(|c| c.contains(i)) }).cloned().collect()
                });
                chosen.set(next.clone());
                cx.emit(ChipSelectEvent::Change(next.iter().map(ToString::to_string).collect()));
            })
            .max_w(relative(1.0))
            .flex_row()
            .items_center()
            .gap(space::S1_5)
            .h(move || metrics().0)
            .pl(move || metrics().1)
            .pr(move || metrics().1 + space::S1)
            .rounded(radius::FULL)
            .border(stroke::BORDER)
            .border_color(move || if on() { color::primary() } else { color::input() })
            .bg(move || if filled() { color::primary() } else if on() { color::primary().opacity(opacity::CHOSEN) } else { raised() })
            .text_color(move || if filled() { color::primary_foreground() } else { color::foreground() })
            .shadow(shadow::XS)
            .hover(|s| s.bg(move || if filled() { color::primary().opacity(opacity::HOVER) } else { color::accent() }))
            .focus_visible(ringed)
            .disabled_style(dimmed)
            .child(mark)
            .child(dynamic(move || typeset(text(name).number_of_lines(1), metrics().2).flex_shrink(1.0)));
        state_transition(chip)
    };
    view()
        .gap(space::S3)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(nsh_base::toggle_group().disabled(disabled).flex_row().flex_wrap().gap(space::S2).child(each(props.items, SharedString::clone, chip)))
}
