//! 0158 Comparison: products side by side on their features, one recommended, one to be chosen.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    badge,
    motion::{spring, state_transition},
    styled::{
        data_table::{PAD, frame, ringed_inside},
        icon::{IconGlyph, IconVariant, icon, side},
        look::{raised, ringed, says, told},
        stat_card::spoken,
        text::{measure, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`Comparison`]; `table` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ComparisonVariant {
    /// One table, the features down its side, which stay in view as it scrolls sideways.
    #[default]
    Table,
    /// A card for each product with its own list of features, stacked where they do not fit side by side.
    Columns,
}

/// The props of [`Comparison`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComparisonProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The product names.
    #[prop(default)]
    pub products: Prop<Vec<SharedString>>,
    /// The feature names, one row each.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// The cells: a list per feature, a text per product.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The words for included and not included: a cell with one of them shows a check or a minus, and screen readers hear the word.
    #[prop(default)]
    pub marks: Prop<Vec<SharedString>>,
    /// The badge of the recommended product; empty recommends none.
    #[prop(default)]
    pub recommended: Prop<SharedString>,
    /// The recommended product's index.
    #[prop(default)]
    pub pick: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ComparisonVariant>,
}

/// What a [`Comparison`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComparisonEvent {
    /// A product was chosen: its index.
    Select(u32),
}

/// The widest the column of features gets; longer names wrap.
const FEATURE: f32 = space::S16.0 * 2.25;

/// The narrowest a product's card gets.
const CARD: Points = px(space::S16.0 * 3.25);

/// The products are the radio buttons of one group: a press or the arrow keys choose, and the dot of the chosen one springs in.
#[component]
pub fn Comparison(props: ComparisonProps, cx: Scope<ComparisonEvent>) -> impl IntoElement {
    let chosen = signal(None::<usize>);
    let products = told(props.products);
    let features = told(props.features);
    let name = move |p: usize| props.products.with(|t| t.get(p).cloned().unwrap_or_default());
    let feature = move |f: usize| props.features.with(|t| t.get(f).cloned().unwrap_or_default());
    let value = move |f: usize, p: usize| props.values.with(|v| v.get(f).and_then(|row| row.get(p)).cloned().unwrap_or_default());
    let best = move |p: usize| props.pick.get() as usize == p && props.recommended.with(|r| says(r));
    let cell = move |f: usize, p: usize| {
        dynamic(move || {
            let word = value(f, p);
            if !says(&word) {
                return view().into_element();
            }
            match props.marks.with(|m| m.iter().position(|mark| *mark == word)) {
                Some(0) => icon().glyph(IconGlyph::Check).label(Some(word)).size(Size::Small).into_element(),
                Some(_) => icon().glyph(IconGlyph::Minus).label(Some(word)).variant(IconVariant::Muted).size(Size::Small).into_element(),
                None => typeset(text(word), text::BODY).tabular_nums().into_element(),
            }
        })
    };
    let choice = move |p: usize| {
        nsh_base::radio()
            .checked(move || chosen.get() == Some(p))
            .accessibility_label(move || Some(if best(p) { format!("{} {}", name(p), props.recommended.get()).into() } else { name(p) }))
            .on_change(move |_: &bool| {
                chosen.set(Some(p));
                cx.emit(ComparisonEvent::Select(p as u32));
            })
            .group()
            .text_color(color::foreground)
    };
    let ring = move |p: usize| {
        let on = move || chosen.get() == Some(p);
        let lit = animated_value(0.0);
        effect(move || spring(&lit, if on() { 1.0 } else { 0.0 }, motion::SNAP));
        state_transition(view())
            .size(side(Size::Small))
            .flex_shrink(0.0)
            .items_center()
            .justify_center()
            .rounded(radius::FULL)
            .border(stroke::BORDER)
            .border_color(move || if on() { color::primary() } else { color::input() })
            .bg(raised)
            .child(view().size(space::S2).rounded(radius::FULL).bg(color::primary).bind_transform(nsh_core::TransformKind::Scale, &lit))
    };
    let tag = move |p: usize| dynamic(move || best(p).then(|| badge().label(props.recommended).size(Size::Small)));
    // The least width of the features' column and of a product's.
    let widths = computed(move || {
        let widest = |list: Prop<Vec<SharedString>>, style| list.with(|l| l.iter().map(|w| measure(w, style)).fold(0.0, f32::max));
        let heads = (widest(props.products, text::LABEL) + (space::S2 + side(Size::Small)).0).max(if products.with(|p| p.iter().any(|p| best(*p))) { measure(&props.recommended.get(), text::MONO) + space::S3.0 } else { 0.0 });
        let cells = features.with(|f| products.with(|p| f.iter().flat_map(|f| p.iter().map(|p| value(*f, *p))).filter(|w| !props.marks.with(|m| m.contains(w))).map(|w| measure(&w, text::BODY)).fold(heads, f32::max)));
        (widest(props.features, text::BODY).min(FEATURE) + PAD.0 * 2.0 + stroke::BORDER.0, (cells + PAD.0 * 2.0).ceil())
    });
    let table = move || {
        let viewport = signal(0.0_f32);
        let whole = move || px(viewport.get().max(widths.get().0 + widths.get().1 * products.with(Vec::len) as f32));
        // The names stay at the left edge, over what scrolls under them.
        let side = move |content: AnyElement| view().sticky().left(space::S0).z_index(1).flex_grow(1.0).basis(move || px(widths.get().0)).justify_center().px(PAD).py(space::S2_5).bg(color::card).child(content);
        let column = move |element: View, p: usize| state_transition(element).flex_grow(1.0).basis(move || px(widths.get().1)).bg(move || if chosen.get() == Some(p) { color::muted() } else { AdaptiveColor::TRANSPARENT });
        let head = move |p: usize| {
            let title = view().flex_row().items_center().gap(space::S2).child(ring(p)).child(typeset(text(move || name(p)).number_of_lines(1), text::LABEL));
            let radio = state_transition(choice(p)).min_h(touch_height(size::CONTROL_LARGE)).flex_1().items_center().justify_end().gap(space::S1_5).p(PAD).hover(|s| s.bg(color::accent)).focus_visible(ringed_inside).child(view().flex_row().child(tag(p))).child(title);
            column(view(), p).child(radio)
        };
        let row = move |f: usize| {
            let cells = move || products.get().into_iter().map(|p| column(view(), p).items_center().justify_center().px(PAD).py(space::S2_5).child(cell(f, p))).collect::<Vec<_>>();
            view()
                .flex_row()
                .border_t(stroke::BORDER)
                .border_color(color::border)
                .child(side(typeset(text(move || feature(f)), text::BODY).text_color(color::muted_foreground).into_element()))
                .child(dynamic(cells))
        };
        let heads = nsh_base::radio_group().accessibility_label(move || Some(props.label.get())).flex_row().child(side(view().into_element())).child(dynamic(move || products.get().into_iter().map(head).collect::<Vec<_>>()));
        let body = view().w(whole).child(heads).child(dynamic(move || features.get().into_iter().map(row).collect::<Vec<_>>()));
        frame(view()).w_full().child(scroll().horizontal().on_layout(move |b: &Bounds<Points>| viewport.set(b.size.width.0)).child(body)).into_element()
    };
    let cards = move || {
        let card = move |p: usize| {
            let on = move || chosen.get() == Some(p);
            let row = move |f: usize| {
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(space::S3)
                    .child(typeset(text(move || feature(f)), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground))
                    .child(cell(f, p))
            };
            let title = view().flex_row().items_center().gap(space::S2).min_h(space::S6).child(ring(p)).child(typeset(text(move || name(p)).number_of_lines(1), text::TITLE).flex_grow(1.0).flex_shrink(1.0)).child(view().flex_shrink(1.0).child(tag(p)));
            // The card is one radio button, which hides what it holds from screen readers.
            let heard = move || features.get().into_iter().map(|f| spoken([feature(f), value(f, p)])).collect::<Vec<_>>().join(", ");
            let radio = choice(p)
                .accessibility_description(heard)
                .flex_1()
                .basis(CARD)
                .gap(space::S4)
                .p(space::S5)
                .rounded(radius::XL)
                .border(stroke::BORDER)
                .border_color(move || if on() { color::primary() } else { color::border() })
                .bg(move || if on() { color::primary().opacity(opacity::CHOSEN) } else { color::card() })
                .shadow(shadow::SM)
                .focus_visible(ringed)
                .child(title)
                .child(view().gap(space::S2_5).child(dynamic(move || features.get().into_iter().map(row).collect::<Vec<_>>())));
            state_transition(radio)
        };
        nsh_base::radio_group()
            .accessibility_label(move || Some(props.label.get()))
            .flex_row()
            .flex_wrap()
            .gap(space::S4)
            .child(dynamic(move || products.get().into_iter().map(card).collect::<Vec<_>>()))
            .into_element()
    };
    view().w_full().child(dynamic(move || if props.variant.get() == ComparisonVariant::Table { table() } else { cards() }))
}
