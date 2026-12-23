//! 0353 DevicePanel: the front of a device, its name and serial number over its controls, with a power button that dims them.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    motion::animate,
    styled::{
        badge::{BadgeVariant, badge},
        button::{ButtonVariant, face, height},
        form::frame,
        icon::{IconGlyph, icon},
        look::named,
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`DevicePanel`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DevicePanelVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`DevicePanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DevicePanelProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The serial number.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The model name, the serial number with `{n}`, the power button's name, and the word shown while it is off.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DevicePanelVariant>,
    /// The room around its parts, 16, 24 or 32 pt, and the size of its power button.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The controls.
    pub children: Prop<Children>,
}

/// What a [`DevicePanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DevicePanelEvent {
    /// Power turned on or off.
    #[args(on)]
    Power(bool),
}

/// The power button turns the device on and off; its controls stand dimmed while it is off.
#[component]
pub fn DevicePanel(props: DevicePanelProps, cx: Scope<DevicePanelEvent>) -> impl IntoElement {
    let room = move || match props.size.get() {
        Size::Small => space::S4,
        Size::Default => space::S6,
        Size::Large => space::S8,
    };
    let plain = move || props.variant.get() == DevicePanelVariant::Plain;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let powered = signal(true);
    let shown = animated_value(1.0);
    let side = move || height(props.size.get());
    let toggle = move || nsh_base::toggle()
        .pressed(powered)
        .accessibility_label(move || Some(word(2)))
        .on_change(move |on: &bool| {
            powered.set(*on);
            animate(&shown, if *on { 1.0 } else { opacity::DISABLED }, motion::SLOW, motion::OUT);
            cx.emit(DevicePanelEvent::Power(*on));
        })
        .hit_slop(move || touch_slop(nsh_core::Size::new(side(), side())))
        .size(side)
        .items_center()
        .justify_center();
    let power = move || face(toggle(), move || if powered.get() { ButtonVariant::Default } else { ButtonVariant::Outline }).rounded(|| radius::FULL).child(icon().glyph(IconGlyph::Power).size(Size::Small));
    let name = view()
        .flex_1()
        .gap(space::S0_5)
        .child(typeset(text(move || word(0)), text::TITLE).text_color(color::foreground))
        .child(typeset(text(move || word(1).replace("{n}", &format!("{:06}", props.value.get()))), text::BODY).tabular_nums().text_color(color::muted_foreground));
    let header = view()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .pb(room)
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .child(name)
        .child(dynamic(move || (!powered.get()).then(|| badge().label(move || word(3)).variant(BadgeVariant::Secondary))))
        .child(named(move || word(2), power));
    frame(view(), plain)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .p(move || if plain() { space::S0 } else { room() })
        .gap(room)
        .child(header)
        .child(view().bind_opacity(&shown).child(props.children))
}
