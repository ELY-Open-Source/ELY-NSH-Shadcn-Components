//! 0027 Select: one value from a list, a field box whose chevron turns as its list drops (reference image 3 DROPDOWN).

use nsh_base::{SelectEntry, SelectItem, SelectValue};
use nsh_core::{TransformKind, element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, duration, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        text_field::{caption, entry_type, field_box, field_height},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Select`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SelectVariant {
    /// The field box; the list drops below it with its group headings and a clear key.
    #[default]
    Outline,
    /// A hairline under the value only.
    Quiet,
    /// Alias 0028 NativeSelect: the list opens over the box at the chosen row, as the platform's pop-up button.
    Native,
}

/// The props of [`Select`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SelectProps {
    /// The label above the box, shown upper case; screen readers name the select by it.
    pub label: Prop<SharedString>,
    /// The choices, in order, each with its group heading if any.
    #[prop(default)]
    pub items: Prop<Vec<SelectItem>>,
    /// The chosen item's value; the select keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<Option<SharedString>>,
    /// Shown while nothing is chosen.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers call the clear key; empty, no clear key.
    #[prop(default)]
    pub clear: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SelectVariant>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No opening; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Select`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SelectEvent {
    /// The chosen value changed: the new value, empty once cleared.
    Change(String),
}

/// Theme colors of a list row by state: the highlight muted, the chosen row ink, disabled rows gray.
pub(crate) const ROW: &str = "text-card-foreground focus:bg-muted aria-selected:bg-primary aria-selected:text-primary-foreground disabled:text-ely-disabled";

/// The look of a dropped list: a card in a 2 pt border that fades and drops one step in (R4).
pub(crate) fn popup(style: StyleRefinement) -> StyleRefinement {
    let Easing::Bezier(x1, y1, x2, y2) = motion::OUT else {
        unreachable!("motion::OUT is a cubic Bézier")
    };
    style
        .bg(color::card)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .rounded(radius::MICRO)
        .overflow_hidden()
        .transition()
        .duration(duration(motion::BASE))
        .ease_bezier(x1, y1, x2, y2)
}

/// Where a dropped list starts and ends: clear, one step up.
pub(crate) fn popup_away(style: StyleRefinement) -> StyleRefinement {
    style.opacity(0.0).translate_y(-space::S1)
}

/// A list row at `size`: label type, as tall as the box; its state colors fade over `FAST` (R4).
pub(crate) fn row(style: StyleRefinement, size: Size) -> StyleRefinement {
    let label = text::LABEL;
    state_transition(style)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(touch_height(field_height(size)))
        .px(space::S3)
        .font_family(label.font)
        .font_weight(FontWeight(label.weight))
        .text_size(label.size)
        .uppercase()
}

/// A group heading in a list: muted label type over a hairline.
pub(crate) fn heading(style: StyleRefinement) -> StyleRefinement {
    let label = text::LABEL;
    style
        .px(space::S3)
        .pt(space::S3)
        .pb(space::S1)
        .border_b(stroke::HAIRLINE)
        .border_color(color::border)
        .font_family(label.font)
        .font_weight(FontWeight(label.weight))
        .text_size(label.size)
        .text_color(color::muted_foreground)
        .uppercase()
}

/// Turns `element` half a turn while `open` (R4).
pub(crate) fn turn(element: View, open: Signal<bool>) -> View {
    let angle = animated_value(0.0);
    effect(move || animate(&angle, if open.get() { 180.0 } else { 0.0 }, motion::BASE, motion::OUT));
    element.bind_transform(TransformKind::Rotate, &angle)
}

/// The chevron's size in a box of `size`.
pub(crate) fn glyph_size(size: Size) -> Size {
    if size == Size::Large { Size::Default } else { Size::Small }
}

/// A labeled drop-down: typeahead and arrows on the box, a sheet on touch screens, the chosen row in ink.
#[component]
pub fn Select(props: SelectProps, cx: Scope<SelectEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let open = signal(false);
    let title = computed(move || {
        let value = chosen.get();
        props.items.with(|items| {
            items
                .iter()
                .find(|i| Some(&i.value) == value.as_ref())
                .map(|i| i.title.clone())
        })
    });
    let cleanable =
        move || variant.get() != SelectVariant::Native && !props.clear.with(|c| c.is_empty());
    let list = dynamic(move || {
        let at = size.get();
        let quiet = variant.get() == SelectVariant::Quiet;
        let entry = entry_type(at);
        let trigger = field_box(view(), size, Prop::from(false), props.disabled)
            .h(touch_height(field_height(at)))
            .when(quiet, |v| {
                v.rounded(radius::NONE)
                    .border(space::S0)
                    .border_b(stroke::HAIRLINE)
                    .border_color(color::border)
                    .bg(color::popover)
            })
            .child(
                text(move || title.get().unwrap_or_else(|| props.placeholder.get()))
                    .number_of_lines(1)
                    .flex_grow(1.0)
                    .flex_shrink(1.0)
                    .font_family(entry.font)
                    .text_size(entry.size)
                    .text_color(move || {
                        if title.with(Option::is_some) {
                            color::card_foreground()
                        } else {
                            color::muted_foreground()
                        }
                    }),
            )
            .child(dynamic(move || {
                (cleanable() && title.with(Option::is_some)).then(|| view().w(space::S5))
            }))
            .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).variant(IconVariant::Muted).size(move || glyph_size(size.get()))));
        let glyph = side(Size::Small);
        nsh_base::select()
            .relative()
            .items(props.items)
            .value(move || SelectValue::Controlled(chosen.get()))
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.label.get()))
            .cover(move || Some(variant.get() == SelectVariant::Native))
            .cleanable(move || cleanable())
            .clear_button_accessibility_label(move || Some(props.clear.get()))
            .clear_button(
                icon()
                    .glyph(IconGlyph::Close)
                    .variant(IconVariant::Muted)
                    .size(Size::Small),
            )
            .clear_button_style(move |s| {
                s.absolute()
                    .top(space::S0)
                    .bottom(space::S0)
                    .right(space::S6)
                    .items_center()
                    .justify_center()
            })
            .clear_button_class("hover:text-foreground")
            .offset(space::S1)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .backdrop_style(|s| s.bg(color::background).opacity(0.6))
            .item_class(ROW)
            .item_style(move |s| row(s, at))
            .group_style(heading)
            .render_item(|e: &SelectEntry| text(e.title.clone()).number_of_lines(1))
            .trigger(state_transition(
                trigger.hit_slop(touch_slop(nsh_core::Size::new(glyph, glyph))),
            ))
            .on_open_change(move |e: &nsh_base::SelectEvent| {
                if let nsh_base::SelectEvent::OpenChange(next, _) = e {
                    open.set(*next);
                }
            })
            .on_change(move |value: &Option<SharedString>| {
                chosen.set(value.clone());
                cx.emit(SelectEvent::Change(
                    value.as_deref().unwrap_or_default().to_string(),
                ));
            })
    });
    view()
        .gap(space::S1)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(list)
}
