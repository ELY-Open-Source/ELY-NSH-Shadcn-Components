//! 0154 CardGrid: cards to choose from in as many equal columns as fit, in rows or packed by height.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{spring, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        look::{raised, ringed, says, told},
        stat_card::spoken,
        text::{measure, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`CardGrid`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CardGridVariant {
    /// Rows of cards of one height.
    #[default]
    Grid,
    /// Alias 0155 Masonry: cards as tall as their text, each in the shortest column.
    Masonry,
}

/// The props of [`CardGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardGridProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The card titles.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// The text under each title; the cards past its end have none.
    #[prop(default)]
    pub meta: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CardGridVariant>,
}

/// What a [`CardGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardGridEvent {
    /// A card was pressed: its index.
    Select(u32),
}

/// The narrowest a card gets.
const COLUMN: f32 = space::S16.0 * 3.25;

/// The gap between cards.
const GAP: Points = space::S3;

/// The room inside a card's edges.
const PAD: Points = space::S4;

/// The cards of each column, every one put in the shortest so far, from their heights.
fn pack(heights: &[f32], columns: usize) -> Vec<Vec<usize>> {
    let mut packed = vec![(0.0_f32, Vec::new()); columns.max(1)];
    for (i, height) in heights.iter().enumerate() {
        let mut shortest = 0;
        for (c, (filled, _)) in packed.iter().enumerate() {
            if *filled < packed[shortest].0 {
                shortest = c;
            }
        }
        packed[shortest].0 += height + GAP.0;
        packed[shortest].1.push(i);
    }
    packed.into_iter().map(|(_, cards)| cards).collect()
}

/// Cards that take presses; the chosen one gets a border in the primary color and a check that springs in.
#[component]
pub fn CardGrid(props: CardGridProps, cx: Scope<CardGridEvent>) -> impl IntoElement {
    let selected = signal(None::<usize>);
    let wide = signal(0.0_f32);
    let shown = told(props.titles);
    let columns = computed(move || ((wide.get() + GAP.0) / (COLUMN + GAP.0)).floor().max(1.0) as usize);
    let of = move |list: Prop<Vec<SharedString>>, i: usize| list.with(|l| l.get(i).cloned().unwrap_or_default());
    let card = move |i: usize| {
        let on = move || selected.get() == Some(i);
        let pop = animated_value(if untracked(on) { 1.0 } else { 0.0 });
        effect(move || spring(&pop, if on() { 1.0 } else { 0.0 }, motion::SNAP));
        let (title, meta) = (move || of(props.titles, i), move || of(props.meta, i));
        let check = view().h(text::LABEL.line_height).justify_center().bind_opacity(&pop).bind_transform(TransformKind::Scale, &pop).child(icon().glyph(IconGlyph::Check).size(Size::Small));
        let button = nsh_base::button()
            .accessibility_label(move || Some(spoken([title(), meta()]).into()))
            .selected(on)
            .on_press(move || {
                selected.set(Some(i));
                cx.emit(CardGridEvent::Select(i as u32));
            })
            .min_h(touch_height(size::CONTROL_LARGE))
            .gap(space::S1)
            .p(PAD)
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(move || if on() { color::primary() } else { color::border() })
            .bg(move || if on() { color::primary().opacity(opacity::CHOSEN) } else { raised() })
            .shadow(shadow::XS)
            .hover(move |s| s.bg(move || if on() { color::primary().opacity(opacity::CHOSEN) } else { color::accent() }))
            .focus_visible(ringed)
            .child(view().flex_row().gap(space::S2).text_color(color::foreground).child(typeset(text(title), text::BODY).style_when(move || says(&meta()), |s| s.font_weight(FontWeight(text::LABEL.weight))).flex_1()).child(check))
            .child(dynamic(move || says(&meta()).then(|| typeset(text(meta), text::BODY).text_color(color::muted_foreground))));
        state_transition(button)
    };
    // The height a card's text needs in a column, by the words it wraps.
    let height = move |i: usize| {
        let type_of = if !says(&of(props.meta, i)) { text::BODY } else { text::LABEL };
        let room = (wide.get() - GAP.0 * (columns.get() - 1) as f32) / columns.get() as f32 - (PAD + stroke::BORDER).0 * 2.0;
        let lines = |words: SharedString, style, room: f32| (measure(&words, style) / room.max(1.0)).ceil();
        let title = lines(of(props.titles, i), type_of, room - (space::S2 + size::ICON_SMALL).0);
        (title + lines(of(props.meta, i), text::BODY, room)) * text::BODY.line_height.0 + PAD.0 * 2.0
    };
    let cards = dynamic(move || {
        if props.variant.get() == CardGridVariant::Grid {
            let tracks = SharedString::from(format!("repeat(auto-fill, minmax({COLUMN}px, 1fr))"));
            return view().grid().grid_template_columns(tracks).gap(GAP).children(shown.get().into_iter().map(card)).into_element();
        }
        let packed = computed(move || {
            let cards = shown.get();
            let columns = pack(&cards.iter().map(|i| height(*i)).collect::<Vec<_>>(), columns.get());
            columns.into_iter().map(|column| column.into_iter().map(|at| cards[at]).collect::<Vec<_>>()).collect::<Vec<_>>()
        });
        view()
            .flex_row()
            .items_start()
            .gap(GAP)
            .child(dynamic(move || packed.get().into_iter().map(|column| view().flex_1().basis(space::S0).gap(GAP).children(column.into_iter().map(card))).collect::<Vec<_>>()))
            .into_element()
    });
    view().role(AccessibilityRole::List).label(props.label).w_full().on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0)).child(cards)
}
