//! 0112 Pagination: numbered cells, the current one ink with a vermilion bar dropping in under it, or a compact pager with a mono readout over a strip of page cells (reference image 7 table footers, image 2 step keys).

use nsh_base::{PaginationItem, pagination_items};
use nsh_core::{AccessibilityCurrent, AccessibilityState, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`Pagination`]; `cells` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PaginationVariant {
    /// Previous, numbered page cells with ellipses, Next.
    #[default]
    Cells,
    /// Previous, a readout of the page over a strip of page cells, Next: a pager for narrow screens.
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

/// The most cells shown at once, the first and last included.
const VISIBLE: u32 = 7;

/// Most cells the compact strip draws; longer sets share cells.
const STRIP: u32 = 24;

/// Pages a press, Return or Space picks; the current cell's bar drops in over `BASE`.
#[component]
pub fn Pagination(props: PaginationProps, cx: Scope<PaginationEvent>) -> impl IntoElement {
    let (page, total) = (props.page, props.total);
    let compact = move || props.variant.get() == PaginationVariant::Compact;
    let side = move || touch_height(size::CONTROL);
    let last = move || total.get().max(1);
    let pick = move |to: u32| {
        if to != page.get_untracked() && (1..=last()).contains(&to) {
            cx.emit(PaginationEvent::Change(to));
        }
    };
    let items = computed(move || if compact() { Vec::new() } else { pagination_items(page.get(), last(), VISIBLE) });
    let cell = move |item: ReadSignal<PaginationItem>, _: ReadSignal<usize>| {
        dynamic(move || match item.get() {
            PaginationItem::Ellipsis(_) => view()
                .w(side())
                .h(side())
                .items_center()
                .justify_center()
                .label(props.ellipsis.get())
                .text_color(color::muted_foreground)
                .child(typeset(text("…"), text::LABEL))
                .into_element(),
            PaginationItem::Page(number) => {
                let current = move || page.get() == number;
                let bar = animated_value(if current() && !reduce_motion() { 0.0 } else { 1.0 });
                animate(&bar, 1.0, motion::BASE, motion::OUT);
                state_transition(view())
                    .role(AccessibilityRole::Button)
                    .label(move || props.page_label.with(|l| SharedString::from(l.replace("{n}", &number.to_string()))))
                    .accessibility_state(move || AccessibilityState { selected: current(), current: current().then_some(AccessibilityCurrent::Page), ..AccessibilityState::default() })
                    .on_press(move || pick(number))
                    .w(side())
                    .h(side())
                    .items_center()
                    .justify_center()
                    .border(stroke::BORDER)
                    .border_color(move || if current() { color::primary() } else { color::border() })
                    .bg(move || if current() { color::primary() } else { AdaptiveColor::TRANSPARENT })
                    .text_color(move || if current() { color::primary_foreground() } else { color::muted_foreground() })
                    .hover(|s| s.text_color(color::foreground).border_color(color::foreground))
                    .focus_visible(|s| s.border_color(color::ring))
                    .child(typeset(text(format!("{number:02}")), text::LABEL))
                    .child(dynamic(move || {
                        current().then(|| {
                            view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(color::primary).origin_bottom().bind_transform(TransformKind::ScaleY, &bar)
                        })
                    }))
                    .into_element()
            }
        })
    };
    let step = move |forward: bool| {
        let to = move || if forward { page.get() + 1 } else { page.get().saturating_sub(1) };
        let blocked = move || !(1..=last()).contains(&to());
        state_transition(view())
            .role(AccessibilityRole::Button)
            .label(move || if forward { props.next.get() } else { props.previous.get() })
            .disabled(blocked)
            .on_press(move || pick(to()))
            .w(side())
            .h(side())
            .items_center()
            .justify_center()
            .border(stroke::BORDER)
            .border_color(color::border)
            .text_color(move || if blocked() { color::muted_foreground() } else { color::foreground() })
            .hover(|s| s.border_color(color::foreground))
            .focus_visible(|s| s.border_color(color::ring))
            .child(icon().glyph(IconGlyph::ArrowRight).size(Size::Small).scale_x(if forward { 1.0 } else { -1.0 }))
    };
    let shown = animated_value(0.0);
    effect(move || animate(&shown, page.get() as f32 / last() as f32, motion::BASE, motion::OUT));
    let cells = move || last().min(STRIP);
    view()
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S1)
        .child(step(false))
        .child(each(items, |i: &PaginationItem| match i {
            PaginationItem::Page(p) => i64::from(*p),
            PaginationItem::Ellipsis(r) => -i64::from(r.start),
        }, cell))
        .child(dynamic(move || {
            compact().then(|| {
                view()
                    .px(space::S3)
                    .gap(space::S1)
                    .items_center()
                    .child(typeset(text(move || format!("{:02} / {:02}", page.get(), last())), text::LABEL).text_color(color::foreground))
                    .child(dynamic(move || {
                        let (n, pitch) = (cells(), stroke::BORDER.0 + stroke::BORDER.0);
                        let wide = n as f32 * pitch;
                        let strip = move |tone: fn() -> AdaptiveColor| {
                            canvas(move || {
                                let mut p = Painter::new().fill_color(nsh_core::prelude::color(tone()));
                                for i in 0..n {
                                    p = p.fill_rect(i as f32 * pitch, 0.0, stroke::BORDER.0, space::S1.0);
                                }
                                p
                            })
                            .absolute()
                            .inset(space::S0)
                        };
                        view()
                            .w(px(wide))
                            .h(space::S1)
                            .overflow_hidden()
                            .child(strip(color::border))
                            .child(strip(color::primary).bind_transform(TransformKind::TranslateX, &shown.interpolate(&[0.0, 1.0], &[-wide, 0.0])))
                    }))
            })
        }))
        .child(step(true))
}
