//! 0040 IconPicker: the glyph set as key tiles under a filter, the chosen tile inked (reference image 1 icon grid, image 2 key caps).

use nsh_core::{AutoCapitalize, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text_field::{caption, entry, field_box, field_height},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The props of [`IconPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconPickerProps {
    /// The heading above the tiles, shown upper case; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// Each glyph's name, in the order of [`GLYPHS`]: what screen readers say and what the filter matches.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The chosen glyph's index in [`GLYPHS`]; the picker keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The filter's placeholder.
    #[prop(default)]
    pub search: Prop<SharedString>,
    /// The line while no glyph matches the filter.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The tile side: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No choosing; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What an [`IconPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IconPickerEvent {
    /// Another glyph was chosen: its index in [`GLYPHS`].
    #[args(index)]
    Change(u32),
}

/// The glyphs offered, in order.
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

/// The tile side at `size`.
fn tile(size: Size) -> Points {
    match size {
        Size::Small => size::CONTROL,
        Size::Default => size::CONTROL_LARGE,
        Size::Large => space::S8,
    }
}

/// A filter over a wrapping set of tiles the arrow keys move through and choose; matching tiles pop back in as the filter clears.
#[component]
pub fn IconPicker(props: IconPickerProps, cx: Scope<IconPickerEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let query = signal(String::new());
    let shown = computed(move || {
        let q = query.with(|q| q.trim().to_lowercase());
        props.names.with(|names| (0..GLYPHS.len()).filter(|i| names.get(*i).is_some_and(|n| n.to_lowercase().contains(&q))).collect::<Vec<usize>>())
    });
    let label = text::LABEL;
    let tile_of = move |index: ReadSignal<usize>, _at: ReadSignal<usize>| {
        let on = move || chosen.get() as usize == index.get();
        let gone = move || !shown.with(|s| s.contains(&index.get()));
        let (lit, pop) = (animated_value(0.0), animated_value(0.0));
        effect(move || animate(&lit, if on() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        effect(move || if gone() { pop.set(0.0) } else { animate(&pop, 1.0, motion::FAST, motion::OUT) });
        let name = move || props.names.with(|n| n.get(index.get()).cloned());
        state_transition(
            nsh_base::radio()
                .checked(move || on())
                .disabled(move || disabled.get() || gone())
                .accessibility_label(name)
                .on_change(move |_: &bool| {
                    let at = index.get_untracked() as u32;
                    chosen.set(at);
                    cx.emit(IconPickerEvent::Change(at));
                })
                .hit_slop(move || touch_slop(nsh_core::Size::new(tile(size.get()), tile(size.get()))))
                .relative()
                .size(move || tile(size.get()))
                .items_center()
                .justify_center()
                .rounded(radius::KEY)
                .border(stroke::HAIRLINE)
                .border_color(color::border)
                .bg(color::card)
                .text_color(move || if disabled.get() { color::disabled() } else if on() { color::primary_foreground() } else { color::card_foreground() })
                .hover(|s| s.border_color(color::foreground))
                .focus_visible(|s| s.border_color(color::ring))
                .style_when(gone, |s| s.hidden())
                .bind_transform(TransformKind::Scale, &pop),
        )
        .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).right(space::S0).rounded(radius::KEY).bg(color::primary).bind_transform(TransformKind::Scale, &lit))
        .child(icon().glyph(move || GLYPHS[index.get()]).variant(IconVariant::Current).size(move || if size.get() == Size::Large { Size::Default } else { Size::Small }))
    };
    let filter = nsh_base::input()
        .value(query)
        .placeholder(move || props.search.get().to_string())
        .label(props.search)
        .disabled(disabled)
        .auto_capitalize(AutoCapitalize::None)
        .auto_correct(false)
        .on_change(move |q: &str| query.set(q.to_string()));
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(
            field_box(view(), size, Prop::from(false), disabled)
                .h(move || touch_height(field_height(size.get())))
                .child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small))
                .child(entry(filter, size, Prop::from(false))),
        )
        .child(
            nsh_base::radio_group()
                .accessibility_label(move || Some(props.label.get()))
                .flex_row()
                .flex_wrap()
                .gap(space::S1)
                .child(each(move || (0..GLYPHS.len()).collect::<Vec<usize>>(), |i: &usize| *i, tile_of)),
        )
        .child(dynamic(move || {
            shown.with(Vec::is_empty).then(|| {
                text(props.empty)
                    .font_family(label.font)
                    .font_weight(FontWeight(label.weight))
                    .text_size(label.size)
                    .text_color(color::muted_foreground)
                    .uppercase()
            })
        }))
}
