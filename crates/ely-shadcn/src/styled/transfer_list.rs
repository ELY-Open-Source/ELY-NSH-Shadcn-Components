//! 0038 TransferList: two framed lists with move keys between them, checked rows travelling across (reference image 6 patch bay, image 3 CHECKBOX).

use std::f32::consts::{FRAC_PI_2, PI};

use nsh_core::{AutoCapitalize, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        text_field::{entry, field_height},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The words of a [`TransferList`]: titles, key labels for screen readers, the filter, the count and the empty line.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct TransferListWords {
    /// The left list's title.
    pub source: SharedString,
    /// The right list's title.
    pub target: SharedString,
    /// The key moving the checked rows right.
    pub add: SharedString,
    /// The key moving the checked rows left.
    pub remove: SharedString,
    /// The key moving every row right.
    pub add_all: SharedString,
    /// The key moving every row left.
    pub remove_all: SharedString,
    /// The filter's placeholder.
    pub search: SharedString,
    /// The count in a list's header: `{n}` checked of `{total}`.
    pub count: SharedString,
    /// A list's line while it shows no row.
    pub empty: SharedString,
}

/// The props of [`TransferList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TransferListProps {
    /// Every row's label, in order.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The rows in the right list; the control keeps what is moved until the app sets another list.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The words.
    #[prop(default)]
    pub words: Prop<TransferListWords>,
    /// The row height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No moving; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TransferList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferListEvent {
    /// Rows moved: the right list's rows, in the items' order.
    Change(Vec<String>),
}

/// Rows shown before a list scrolls.
const ROWS: f32 = 5.0;

/// The narrowest a transfer list sets its two panels side by side, the keys between them.
const FOLD: f32 = size::PANEL_HEADER.0 * 8.0 + size::CONTROL.0 + space::S3.0 * 2.0;

/// Two checkable lists, the left one filterable: the keys move the checked rows or all rows across; on narrow screens the lists stack.
#[component]
pub fn TransferList(props: TransferListProps, cx: Scope<TransferListEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let right = signal(props.value.get_untracked());
    effect(move || right.set(props.value.get()));
    let checked = signal(Vec::<SharedString>::new());
    let query = signal(String::new());
    let side_rows = move |target: bool| {
        props.items.with(|items| {
            items
                .iter()
                .filter(|i| right.with(|r| r.contains(i)) == target)
                .filter(|i| target || query.with(|q| i.to_lowercase().contains(&q.to_lowercase())))
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let shift = move |target: bool, all: bool| {
        let moving: Vec<SharedString> = side_rows(!target).into_iter().filter(|i| all || checked.with_untracked(|c| c.contains(i))).collect();
        if moving.is_empty() {
            return;
        }
        let next: Vec<SharedString> = props.items.with_untracked(|items| {
            items.iter().filter(|i| if moving.contains(i) { target } else { right.with_untracked(|r| r.contains(i)) }).cloned().collect()
        });
        checked.update(|c| c.retain(|i| !moving.contains(i)));
        right.set(next.clone());
        cx.emit(TransferListEvent::Change(next.iter().map(ToString::to_string).collect()));
    };
    let label = text::LABEL;
    let line = move || touch_height(field_height(size.get()));
    let row = move |name: ReadSignal<SharedString>, _index: ReadSignal<usize>| {
        let on = move || checked.with(|c| c.contains(&name.get()));
        let (tick, pop) = (animated_value(0.0), animated_value(0.0));
        effect(move || animate(&tick, if on() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        animate(&pop, 1.0, motion::BASE, motion::OUT);
        state_transition(
            nsh_base::checkbox()
                .checked(move || on())
                .disabled(disabled)
                .accessibility_label(move || Some(name.get()))
                .on_change(move |next: &bool| {
                    let item = name.get_untracked();
                    checked.update(|c| {
                        c.retain(|i| *i != item);
                        if *next {
                            c.push(item);
                        }
                    });
                })
                .flex_row()
                .items_center()
                .gap(space::S2)
                .h(line)
                .px(space::S3)
                .bg(move || if on() { color::muted() } else { color::card() })
                .hover(|s| s.bg(color::muted))
                .focus_visible(|s| s.bg(color::muted))
                .bind_transform(TransformKind::ScaleY, &pop),
        )
        .child(
            view()
                .size(size::ICON_SMALL)
                .items_center()
                .justify_center()
                .rounded(radius::KEY)
                .border(stroke::BORDER)
                .border_color(move || if disabled.get() { color::disabled() } else { color::foreground() })
                .bg(move || if on() { color::foreground() } else { color::card() })
                .text_color(color::background)
                .child(view().bind_transform(TransformKind::Scale, &tick).child(icon().glyph(IconGlyph::Check).size(Size::Small))),
        )
        .child(
            text(name)
                .number_of_lines(1)
                .font_family(label.font)
                .font_weight(FontWeight(label.weight))
                .text_size(label.size)
                .uppercase()
                .text_color(move || if disabled.get() { color::disabled() } else { color::card_foreground() }),
        )
    };
    let wide = signal(0.0_f32);
    let beside = move || wide.get() >= FOLD;
    let panel = move |target: bool| {
        let rows = computed(move || side_rows(target));
        let count = move || {
            let total = rows.with(Vec::len);
            let n = rows.with(|r| r.iter().filter(|i| checked.with(|c| c.contains(i))).count());
            SharedString::from(props.words.with(|w| w.count.replace("{n}", &n.to_string()).replace("{total}", &total.to_string())))
        };
        let title = move || props.words.with(|w| if target { w.target.clone() } else { w.source.clone() });
        view()
            .flex_grow(1.0)
            .style_when(beside, |s| s.flex_1())
            .min_w(size::PANEL_HEADER * 4.0)
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(move || if disabled.get() { color::disabled() } else { color::foreground() })
            .bg(color::card)
            .overflow_hidden()
            .role(AccessibilityRole::List)
            .label(title)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .h(size::PANEL_HEADER)
                    .px(space::S3)
                    .gap(space::S2)
                    .bg(color::primary)
                    .text_color(color::primary_foreground)
                    .font_family(label.font)
                    .font_weight(FontWeight(label.weight))
                    .text_size(label.size)
                    .child(text(title).number_of_lines(1).flex_grow(1.0).uppercase())
                    .child(text(count)),
            )
            .child((!target).then(|| {
                view().flex_row().items_center().gap(space::S2).h(line).px(space::S3).border_b(stroke::HAIRLINE).border_color(color::border).child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small)).child(entry(
                    nsh_base::input()
                        .value(query)
                        .placeholder(move || props.words.with(|w| w.search.to_string()))
                        .label(move || props.words.with(|w| w.search.clone()))
                        .disabled(disabled)
                        .auto_capitalize(AutoCapitalize::None)
                        .auto_correct(false)
                        .on_change(move |q: &str| query.set(q.to_string())),
                    size,
                    Prop::from(false),
                ))
            }))
            .child(
                scroll().h(move || line() * ROWS).child(each(move || rows.get(), SharedString::clone, row)).child(dynamic(move || {
                    rows.with(Vec::is_empty).then(|| {
                        text(move || props.words.with(|w| w.empty.clone()))
                            .p(space::S3)
                            .font_family(label.font)
                            .text_size(label.size)
                            .text_color(color::muted_foreground)
                            .uppercase()
                    })
                })),
            )
    };
    let glyph = side(Size::Default);
    let turn = move || if beside() { 0.0 } else { FRAC_PI_2 };
    let key = move |word: fn(&TransferListWords) -> SharedString, target: bool, all: bool| {
        state_transition(
            nsh_base::button()
                .accessibility_label(move || Some(props.words.with(word)))
                .disabled(disabled)
                .on_press(move || shift(target, all))
                .hit_slop(touch_slop(nsh_core::Size::new(glyph, glyph)))
                .flex_row()
                .items_center()
                .justify_center()
                .size(size::CONTROL)
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .bg(if all { color::primary } else { color::card })
                .text_color(if all { color::primary_foreground } else { color::card_foreground })
                .hover(|s| s.bg(color::accent).text_color(color::accent_foreground))
                .focus(|s| s.border_color(color::ring)),
        )
        .child(view().rotate(move || Radians(if target { turn() } else { turn() + PI })).child(icon().glyph(IconGlyph::ArrowRight).size(Size::Small)))
    };
    let keys = view()
        .gap(space::S2)
        .justify_center()
        .style_when(move || !beside(), |s| s.flex_row())
        .child(key(|w| w.add.clone(), true, false))
        .child(key(|w| w.add_all.clone(), true, true))
        .child(key(|w| w.remove.clone(), false, false))
        .child(key(|w| w.remove_all.clone(), false, true));
    view()
        .gap(space::S3)
        .items_stretch()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .style_when(beside, |s| s.flex_row().items_stretch())
        .child(panel(false))
        .child(keys)
        .child(panel(true))
}
