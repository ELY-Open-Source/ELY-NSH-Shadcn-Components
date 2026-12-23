//! 0040 IconPicker: one icon of a set, in a grid under a search field.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        look::{dimmed, ringed},
        text::typeset,
        text_field::{caption, entry, field_box, field_height},
    },
    tokens::{color, radius, space, stroke, text},
};

/// The props of [`IconPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconPickerProps {
    /// The heading above the search field; screen readers name the grid by it.
    pub label: Prop<SharedString>,
    /// Each icon's name, in the order of [`GLYPHS`]: what screen readers say and what the search matches.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The chosen icon's index in [`GLYPHS`]; the picker keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The search field's placeholder; screen readers name the field by it, by `label` without it.
    #[prop(default)]
    pub search: Prop<SharedString>,
    /// The line while no icon matches the search.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The side of a cell and the height of the search field: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What an [`IconPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IconPickerEvent {
    /// Another icon was chosen: its index in [`GLYPHS`].
    #[args(index)]
    Change(u32),
}

/// The icons offered, in order.
pub const GLYPHS: [IconGlyph; 22] = [
    IconGlyph::Plus,
    IconGlyph::ArrowRight,
    IconGlyph::ArrowUpRight,
    IconGlyph::ChevronDown,
    IconGlyph::ChevronUp,
    IconGlyph::Check,
    IconGlyph::Close,
    IconGlyph::Copy,
    IconGlyph::Power,
    IconGlyph::Play,
    IconGlyph::Stop,
    IconGlyph::Record,
    IconGlyph::Shift,
    IconGlyph::Command,
    IconGlyph::Option,
    IconGlyph::Enter,
    IconGlyph::Menu,
    IconGlyph::Search,
    IconGlyph::Eye,
    IconGlyph::EyeOff,
    IconGlyph::Alert,
    IconGlyph::Edit,
];

/// A search field over cells the arrow keys move through and choose.
#[component]
pub fn IconPicker(props: IconPickerProps, cx: Scope<IconPickerEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let query = signal(String::new());
    let shown = computed(move || {
        let q = query.with(|q| q.trim().to_lowercase());
        props.names.with(|names| (0..GLYPHS.len()).filter(|i| names.get(*i).is_some_and(|n| !n.trim().is_empty() && n.to_lowercase().contains(&q))).collect::<Vec<usize>>())
    });
    let side = move || touch_height(field_height(size.get()));
    let cell = move |index: usize| {
        let on = move || chosen.get() as usize == index;
        let gone = move || !shown.with(|s| s.contains(&index));
        let button = nsh_base::radio()
            .checked(move || on())
            .disabled(move || disabled.get() || gone())
            .accessibility_label(move || props.names.with(|n| n.get(index).cloned()))
            .on_change(move |_: &bool| {
                chosen.set(index as u32);
                cx.emit(IconPickerEvent::Change(index as u32));
            })
            .size(side)
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(move || if on() { color::primary() } else { AdaptiveColor::TRANSPARENT })
            .bg(move || if on() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
            .hover(|s| s.bg(color::accent).text_color(color::foreground))
            .focus_visible(ringed)
            .style_when(gone, |s| s.hidden())
            .child(icon().glyph(GLYPHS[index]).size(move || if size.get() == Size::Large { Size::Default } else { Size::Small }));
        state_transition(button)
    };
    let field = nsh_base::input()
        .value(query)
        .placeholder(move || props.search.get().to_string())
        .label(move || if props.search.with(|s| s.trim().is_empty()) { props.label.get() } else { props.search.get() })
        .disabled(disabled)
        .auto_capitalize(AutoCapitalize::None)
        .auto_correct(false)
        .on_change(move |q: &str| query.set(q.to_string()));
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            field_box(view(), size, Prop::from(false), disabled)
                .h(side)
                .child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small))
                .child(entry(field, size, Prop::from(false))),
        )
        .child(
            nsh_base::radio_group()
                .accessibility_label(move || Some(props.label.get()))
                .flex_row()
                .flex_wrap()
                .gap(if is_desktop() { space::S1 } else { space::S0 })
                .style_when(move || disabled.get(), dimmed)
                .children((0..GLYPHS.len()).map(cell)),
        )
        .child(dynamic(move || shown.with(Vec::is_empty).then(|| typeset(text(props.empty), text::BODY).py(space::S4).text_center().text_color(color::muted_foreground))))
}
