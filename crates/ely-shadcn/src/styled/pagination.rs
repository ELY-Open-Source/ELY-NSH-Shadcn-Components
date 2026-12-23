//! 0112 Pagination: numbered pages between a previous and a next button, or just those two around a readout.

use nsh_base::{PaginationItem, pagination_items};
use nsh_core::{AccessibilityCurrent, AccessibilityState, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, IconVariant, icon},
        text::typeset,
    },
    tokens::{color, size, space, text},
};

/// The look of a [`Pagination`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PaginationVariant {
    /// Previous, the pages with ellipses, Next; with less room the first, current and last page, then the compact look.
    #[default]
    Default,
    /// Previous, the page of the total, Next.
    Compact,
}

/// The props of [`Pagination`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationProps {
    /// The current page, from 1; the app sets it on `change`.
    pub page: Prop<u32>,
    /// How many pages there are.
    pub total: Prop<u32>,
    /// What screen readers call the navigation.
    pub label: Prop<SharedString>,
    /// What screen readers say for Previous.
    pub previous: Prop<SharedString>,
    /// What screen readers say for Next.
    pub next: Prop<SharedString>,
    /// What screen readers say for a page, `{n}` its number.
    pub page_label: Prop<SharedString>,
    /// What screen readers say for an ellipsis.
    pub ellipsis: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PaginationVariant>,
}

/// What a [`Pagination`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaginationEvent {
    /// Another page was picked: its number.
    #[args(page)]
    Change(u32),
}

/// The most pages shown at once, the first and last included.
const VISIBLE: u32 = 5;

/// The cells of Previous and Next.
const STEPS: u32 = 2;

/// The most cells ellipses take.
const ELLIPSES: u32 = 2;

/// The first, the current and the last page, with an ellipsis for each run left out.
fn brief(page: u32, last: u32) -> Vec<PaginationItem> {
    let mut items = vec![PaginationItem::Page(1)];
    if page > 2 {
        items.push(PaginationItem::Ellipsis(2..page));
    }
    if (2..last).contains(&page) {
        items.push(PaginationItem::Page(page));
    }
    if page + 1 < last {
        items.push(PaginationItem::Ellipsis(page + 1..last));
    }
    items.push(PaginationItem::Page(last));
    items
}

/// Pages a press, Return or Space picks, centered in the width given.
#[component]
pub fn Pagination(props: PaginationProps, cx: Scope<PaginationEvent>) -> impl IntoElement {
    let page = props.page;
    let last = move || props.total.get().max(1);
    let side = move || touch_height(size::CONTROL);
    let wide = signal(f32::MAX);
    let fits = move |cells: u32| wide.get() >= cells as f32 * (side() + space::S1).0 - space::S1.0;
    let pick = move |to: u32| {
        if to != page.get_untracked() && (1..=last()).contains(&to) {
            cx.emit(PaginationEvent::Change(to));
        }
    };
    // The pages to show; none in the compact look.
    let items = computed(move || {
        let (page, last) = (page.get(), last());
        if props.variant.get() == PaginationVariant::Compact || !fits(last.min(VISIBLE) + STEPS) {
            None
        } else if last <= VISIBLE || fits(VISIBLE + ELLIPSES + STEPS) {
            Some(pagination_items(page, last, VISIBLE))
        } else {
            Some(brief(page.clamp(1, last), last))
        }
    });
    let compact = move || items.with(Option::is_none);
    let target = move || nsh_base::button().min_w(side).h(side).items_center().justify_center();
    let cell = move |item: ReadSignal<PaginationItem>, _: ReadSignal<usize>| {
        dynamic(move || match item.get() {
            PaginationItem::Ellipsis(_) => view()
                .accessible(true)
                .label(props.ellipsis)
                .size(side)
                .items_center()
                .justify_center()
                .child(icon().glyph(IconGlyph::More).variant(IconVariant::Muted).size(Size::Small))
                .into_element(),
            PaginationItem::Page(number) => {
                let current = move || page.get() == number;
                let button = target()
                    .accessibility_label(move || Some(props.page_label.with(|l| SharedString::from(l.replace("{n}", &number.to_string())))))
                    .accessibility_state(move || AccessibilityState { selected: current(), current: current().then_some(AccessibilityCurrent::Page), ..AccessibilityState::default() })
                    .on_press(move || pick(number))
                    .px(space::S1);
                face(button, move || if current() { ButtonVariant::Outline } else { ButtonVariant::Ghost }).tabular_nums().child(text(number.to_string())).into_element()
            }
        })
    };
    let step = move |forward: bool| {
        let to = move || if forward { page.get() + 1 } else { page.get().saturating_sub(1) };
        let button = target()
            .disabled(move || !(1..=last()).contains(&to()))
            .accessibility_label(move || Some(if forward { props.next.get() } else { props.previous.get() }))
            .on_press(move || pick(untracked(to)));
        face(button, move || if compact() { ButtonVariant::Outline } else { ButtonVariant::Ghost })
            .child(icon().glyph(if forward { IconGlyph::ChevronRight } else { IconGlyph::ChevronLeft }).size(Size::Small))
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .w_full()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(space::S1)
        .child(step(false))
        .child(each(
            move || items.get().unwrap_or_default(),
            |i: &PaginationItem| match i {
                PaginationItem::Page(p) => i64::from(*p),
                PaginationItem::Ellipsis(r) => -i64::from(r.start),
            },
            cell,
        ))
        .child(dynamic(move || compact().then(|| typeset(text(move || format!("{} / {}", page.get(), last())), text::LABEL).tabular_nums().px(space::S2).text_color(color::foreground))))
        .child(step(true))
}
