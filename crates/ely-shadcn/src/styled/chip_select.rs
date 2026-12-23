//! 0034 ChipSelect: filter chips that latch, a check snapping in on each chosen one (reference image 2 key caps, image 5 tag row).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text_field::caption,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ChipSelect`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ChipSelectVariant {
    /// Chosen chips turn ink.
    #[default]
    Outline,
    /// Chosen chips turn vermilion.
    Accent,
}

/// The props of [`ChipSelect`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChipSelectProps {
    /// The heading above the chips, shown upper case; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// The chips' labels, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The chosen chips' labels; the set keeps what is chosen until the app sets another list.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ChipSelectVariant>,
    /// The chip height: 24, 16 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ChipSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChipSelectEvent {
    /// The chosen chips changed: their labels, in the items' order.
    Change(Vec<String>),
}

/// The drawn chip height at `size`.
fn chip_height(size: Size) -> Points {
    match size {
        Size::Small => space::S4,
        Size::Default => space::S6,
        Size::Large => size::CONTROL,
    }
}

/// Wrapping chips, each its own toggle; the arrow keys move between them, Space or Return latches one.
#[component]
pub fn ChipSelect(props: ChipSelectProps, cx: Scope<ChipSelectEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let label = text::LABEL;
    let chip = move |name: ReadSignal<SharedString>, _index: ReadSignal<usize>| {
        let on = move || chosen.with(|c| c.contains(&name.get()));
        let check = animated_value(0.0);
        effect(move || animate(&check, if on() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        let fill = move || match variant.get() {
            ChipSelectVariant::Outline => (color::primary(), color::primary_foreground()),
            ChipSelectVariant::Accent => (color::primary(), color::primary_foreground()),
        };
        state_transition(
            nsh_base::toggle()
                .pressed(move || on())
                .disabled(disabled)
                .accessibility_label(move || Some(name.get()))
                .on_change(move |pressed: &bool| {
                    let tag = name.get_untracked();
                    let next: Vec<SharedString> = props.items.with_untracked(|items| {
                        items.iter().filter(|i| if **i == tag { *pressed } else { chosen.with_untracked(|c| c.contains(i)) }).cloned().collect()
                    });
                    chosen.set(next.clone());
                    cx.emit(ChipSelectEvent::Change(next.iter().map(ToString::to_string).collect()));
                })
                .flex_row()
                .items_center()
                .gap(space::S1)
                .h(move || chip_height(size.get()))
                .min_h(move || touch_height(chip_height(size.get())))
                .px(space::S2)
                .rounded(radius::SM)
                .border(stroke::BORDER)
                .border_color(move || if disabled.get() { color::muted_foreground() } else if on() { fill().0 } else { color::input() })
                .bg(move || if on() && !disabled.get() { fill().0 } else { color::card() })
                .text_color(move || if disabled.get() { color::muted_foreground() } else if on() { fill().1 } else { color::card_foreground() })
                .hover(|s| s.border_color(color::foreground))
                .focus_visible(|s| s.border_color(color::ring))
                .child(view().w(move || if on() { size::ICON_SMALL } else { space::S0 }).overflow_hidden().bind_transform(TransformKind::Scale, &check).child(icon().glyph(IconGlyph::Check).size(Size::Small)))
                .child(
                    text(name)
                        .number_of_lines(1)
                        .font_family(label.font)
                        .font_weight(FontWeight(label.weight))
                        .text_size(label.size)
                        ,
                ),
        )
    };
    view()
        .gap(space::S2)
        .flex_shrink(1.0)
        .min_h(auto())
        .max_w(relative(1.0))
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(nsh_base::toggle_group().disabled(disabled).flex_row().flex_wrap().gap(space::S2).child(each(props.items, SharedString::clone, chip)))
}
