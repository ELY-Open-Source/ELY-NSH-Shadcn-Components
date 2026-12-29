//! 0038 TransferList: two lists with buttons between them that move the checked rows, or all, across.

use std::f32::consts::FRAC_PI_2;

use nsh_core::{AutoCapitalize, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, live_slop},
    motion::{spring, state_transition},
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, IconVariant, icon},
        look::{dimmed, named, raised, ringed, row, says},
        search_field::{inset, search_row},
        text::typeset,
        text_field::entry,
        tree_select::row_height,
    },
    tokens::{color, motion, radius, shadow, size, space, stroke, text},
};

/// The words of a [`TransferList`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct TransferListWords {
    /// The left list's title.
    pub source: SharedString,
    /// The right list's title.
    pub target: SharedString,
    /// What screen readers call the button moving the checked rows right.
    pub add: SharedString,
    /// What screen readers call the button moving the checked rows left.
    pub remove: SharedString,
    /// What screen readers call the button moving every row right.
    pub add_all: SharedString,
    /// What screen readers call the button moving every row left.
    pub remove_all: SharedString,
    /// The placeholder of the filter over the left list.
    pub search: SharedString,
    /// The count beside a list's title: `{n}` checked of `{total}`.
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
    /// The row height: 28, 32 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No moving.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`TransferList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferListEvent {
    /// Rows moved: the right list's rows, in the items' order.
    Change(Vec<String>),
}

/// Rows shown before a list scrolls; the last one is cut, so that the list is seen to go on.
const ROWS: f32 = 5.5;

/// The least width of a list, and the least room for two side by side.
const LIST: Points = Points(space::S16.0 * 3.0);
const BESIDE: Points = Points(LIST.0 * 2.0 + size::CONTROL.0 + space::S4.0 * 2.0);

/// Two lists of rows to check, the left one filtered as it is typed over; one above the other where there is no room beside.
#[component]
pub fn TransferList(props: TransferListProps, cx: Scope<TransferListEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let right = signal(props.value.get_untracked());
    effect(move || right.set(props.value.get()));
    let checked = signal(Vec::<SharedString>::new());
    let query = signal(String::new());
    let searched = move || props.words.with(|w| says(&w.search));
    effect(move || {
        if !searched() {
            query.set(String::new());
        }
    });
    let side_rows = move |target: bool| {
        props.items.with(|items| {
            items
                .iter()
                .filter(|i| right.with(|r| r.contains(i)) == target)
                .filter(|i| says(i) && (target || query.with(|q| i.to_lowercase().contains(&q.trim().to_lowercase()))))
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let (source, target) = (computed(move || side_rows(false)), computed(move || side_rows(true)));
    let rows_of = move |on_right: bool| if on_right { target } else { source };
    let moving = move |to_right: bool, all: bool| rows_of(!to_right).get().into_iter().filter(|i| all || checked.with(|c| c.contains(i))).collect::<Vec<_>>();
    let shift = move |to_right: bool, all: bool| {
        let moved = untracked(|| moving(to_right, all));
        if moved.is_empty() {
            return;
        }
        let next: Vec<SharedString> = props.items.with_untracked(|items| {
            items.iter().filter(|i| if moved.contains(i) { to_right } else { right.with_untracked(|r| r.contains(i)) }).cloned().collect()
        });
        checked.update(|c| c.retain(|i| !moved.contains(i)));
        right.set(next.clone());
        cx.emit(TransferListEvent::Change(next.iter().map(ToString::to_string).collect()));
    };
    let option = move |name: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        let on = move || checked.with(|c| c.contains(&name.get()));
        let pop = animated_value(if untracked(on) { 1.0 } else { 0.0 });
        effect(move || spring(&pop, if on() { 1.0 } else { 0.0 }, motion::SNAP));
        let square = state_transition(view())
            .size(size::ICON_SMALL)
            .items_center()
            .justify_center()
            .rounded(radius::CHECK)
            .border(stroke::BORDER)
            .border_color(move || if on() { color::primary() } else { color::input() })
            .bg(move || if on() { color::primary() } else { raised() })
            .shadow(shadow::XS)
            .text_color(color::primary_foreground)
            .child(view().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(IconGlyph::Check).size(Size::Small)));
        let line = nsh_base::checkbox()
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
            .style_with(move |s| row(s, size.get()))
            .border(stroke::BORDER)
            .border_color(AdaptiveColor::TRANSPARENT)
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .indicator(square)
            .child(typeset(text(name).number_of_lines(1), text::BODY).flex_1().text_color(color::foreground));
        state_transition(line)
    };
    let wide = signal(0.0_f32);
    let beside = move || wide.get() >= BESIDE.0;
    let panel = move |on_right: bool| {
        let rows = rows_of(on_right);
        let count = move || {
            let (n, total) = rows.with(|r| (r.iter().filter(|i| checked.with(|c| c.contains(i))).count(), r.len()));
            SharedString::from(props.words.with(|w| w.count.replace("{n}", &n.to_string()).replace("{total}", &total.to_string())))
        };
        let title = move || props.words.with(|w| if on_right { w.target.clone() } else { w.source.clone() });
        let filter = move || {
            let field = nsh_base::input()
                .value(query)
                .placeholder(move || props.words.with(|w| w.search.to_string()))
                .label(move || props.words.with(|w| w.search.clone()))
                .disabled(disabled)
                .auto_capitalize(AutoCapitalize::None)
                .auto_correct(false)
                .on_change(move |q: &str| query.set(q.to_string()));
            search_row(view(), size).child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small)).child(entry(field, size, Prop::from(false)))
        };
        let empty = move || (rows.with(Vec::is_empty) && props.words.with(|w| !w.empty.is_empty())).then(|| typeset(text(move || props.words.with(|w| w.empty.clone())), text::BODY).py(space::S6).text_center().text_color(color::muted_foreground));
        view()
            .style_when(beside, |s| s.flex_1().min_w(LIST))
            .style_when(move || disabled.get(), dimmed)
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(color::input)
            .bg(raised)
            .shadow(shadow::XS)
            .overflow_hidden()
            .role(AccessibilityRole::List)
            .label(title)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(space::S2)
                    .h(size::CONTROL_LARGE)
                    .px(move || inset(size.get()))
                    .border_b(stroke::BORDER)
                    .border_color(color::border)
                    .child(typeset(text(title).number_of_lines(1), text::LABEL).flex_shrink(1.0).text_color(color::foreground))
                    .child(typeset(text(count).number_of_lines(1), text::CAPTION).tabular_nums().text_color(color::muted_foreground)),
            )
            .child((!on_right).then(|| when(searched, filter)))
            .child(
                scroll()
                    .h(move || touch_height(row_height(size.get())) * ROWS + if on_right && beside() { space::S0 } else { space::S1 * 2.0 })
                    .style_when(move || on_right && beside(), |s| s.flex_1())
                    .child(view().p(space::S1).child(each(move || rows.get(), SharedString::clone, option)).child(dynamic(empty))),
            )
    };
    let turned = move || Radians(if beside() { 0.0 } else { FRAC_PI_2 });
    let button = move |word: fn(&TransferListWords) -> SharedString, to_right: bool, all: bool| {
        let glyph = if to_right { IconGlyph::ChevronRight } else { IconGlyph::ChevronLeft };
        let arrow = move || icon().glyph(glyph).size(Size::Small);
        // Two chevrons, one over the other's edge, move everything.
        let still = move || disabled.get() || moving(to_right, all).is_empty();
        let press = move || {
            let arrows = view().flex_row().rotate(turned).child(arrow()).child(all.then(|| view().ml(-space::S2_5).child(arrow())));
            let button = nsh_base::button()
                .accessibility_label(move || Some(props.words.with(word)))
                .disabled(still)
                .on_press(move || shift(to_right, all))
                .hit_slop(move || live_slop(still(), nsh_core::Size::new(size::CONTROL, size::CONTROL)))
                .size(size::CONTROL)
                .items_center()
                .justify_center();
            face(button, || ButtonVariant::Outline).child(arrows)
        };
        named(move || props.words.with(word), press)
    };
    let buttons = view()
        .gap(space::S2)
        .items_center()
        .justify_center()
        .style_when(move || !beside(), |s| s.flex_row())
        .child(button(|w| w.add.clone(), true, false))
        .child(button(|w| w.add_all.clone(), true, true))
        .child(button(|w| w.remove.clone(), false, false))
        .child(button(|w| w.remove_all.clone(), false, true));
    view()
        .w_full()
        .gap(space::S4)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .style_when(beside, |s| s.flex_row().items_stretch())
        .child(panel(false))
        .child(buttons)
        .child(panel(true))
}
