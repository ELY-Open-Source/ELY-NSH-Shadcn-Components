//! 0153 Kanban: columns of task cards that step to the neighbouring column by key (reference image 5 sequencer lanes, image 2 channel strips).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, Size, button, icon_button,
    styled::{icon::IconGlyph, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Kanban`]; `board` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KanbanVariant {
    /// Framed columns with ink headers.
    #[default]
    Board,
    /// Open lanes split by rules.
    Lanes,
}

/// The props of [`Kanban`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KanbanProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The column titles, in flow order.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The card titles.
    #[prop(default)]
    pub cards: Prop<Vec<SharedString>>,
    /// Each card's column, an index in `columns`; the board keeps moves until the app sets others.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// The key under each column that asks for a new card; empty shows none.
    #[prop(default)]
    pub add: Prop<SharedString>,
    /// What screen readers hear on a move key; `{card}` and `{column}` are the card and where it goes.
    #[prop(default)]
    pub shift: Prop<SharedString>,
    /// Shown in a column with no cards.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KanbanVariant>,
}

/// What a [`Kanban`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KanbanEvent {
    /// A card moved: its index and its new column.
    #[args(card, column)]
    Move(u32, u32),
    /// A column's add key was pressed: the column.
    Add(u32),
}

/// A board: a moved card pops into its new column with a vermilion edge that fades.
#[component]
pub fn Kanban(props: KanbanProps, cx: Scope<KanbanEvent>) -> impl IntoElement {
    let lanes = signal(props.lanes.get_untracked());
    effect(move || lanes.set(props.lanes.get()));
    let moved = signal(None::<usize>);
    let board = move || props.variant.get() == KanbanVariant::Board;
    let width = move || props.columns.with(Vec::len);
    let title = move |c: usize| props.columns.with(|t| t.get(c).cloned().unwrap_or_default());
    let name = move |i: usize| props.cards.with(|t| t.get(i).cloned().unwrap_or_default());
    let shift = move |i: usize, to: usize| {
        lanes.update(|l| {
            if let Some(slot) = l.get_mut(i) {
                *slot = to as u32;
            }
        });
        moved.set(Some(i));
        cx.emit(KanbanEvent::Move(i as u32, to as u32));
    };
    let step = move |i: usize, c: usize, back: bool| {
        let to = if back { c.checked_sub(1) } else { (c + 1 < width()).then_some(c + 1) };
        to.map(|to| {
            let key = icon_button()
                .glyph(IconGlyph::ArrowRight)
                .label(Prop::bind(move || SharedString::from(props.shift.with(|s| s.replace("{card}", &name(i)).replace("{column}", &title(to))))))
                .variant(IconButtonVariant::Quiet)
                .size(Size::Small)
                .on_press(move || shift(i, to));
            view().rotate(Radians(if back { std::f32::consts::PI } else { 0.0 })).child(key)
        })
    };
    let card = move |i: usize, c: usize| {
        let pop = animated_value(1.0);
        let edge = animated_value(0.0);
        if moved.get_untracked() == Some(i) && !reduce_motion() {
            pop.keyframes([Keyframe::new(0.92), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            edge.keyframes([Keyframe::new(1.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::HOLD).easing(motion::OUT));
        }
        view()
            .accessible(true)
            .role(AccessibilityRole::Group)
            .label(move || name(i))
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .p(space::S2)
            .rounded(radius::KEY)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .bg(color::card)
            .bind_transform(TransformKind::Scale, &pop)
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(space::S1).bg(color::accent).bind_opacity(&edge))
            .children(step(i, c, true))
            .child(typeset(text(move || name(i)), text::LABEL).flex_1().min_w(space::S0).uppercase().text_color(color::foreground))
            .children(step(i, c, false))
    };
    let column = move |c: usize| {
        let members = move || lanes.with(|l| l.iter().enumerate().filter(|(_, at)| **at as usize == c).map(|(i, _)| i).collect::<Vec<_>>());
        view()
            .accessible(true)
            .role(AccessibilityRole::List)
            .label(move || title(c))
            .w(size::CONTROL * 7.0)
            .flex_shrink(0.0)
            .gap(space::S2)
            .p(move || if board() { space::S2 } else { space::S1 })
            .rounded(move || if board() { radius::MICRO } else { radius::NONE })
            .border(move || if board() { stroke::BORDER } else { space::S0 })
            .border_r(move || if board() { stroke::BORDER } else { stroke::HAIRLINE })
            .border_color(move || if board() { color::foreground() } else { color::border() })
            .bg(move || if board() { color::muted() } else { color::background() })
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .px(space::S2)
                    .py(space::S1)
                    .bg(move || if board() { color::foreground() } else { color::background() })
                    .child(typeset(text(move || title(c)), text::MICRO).uppercase().text_color(move || if board() { color::background() } else { color::foreground() }))
                    .child(typeset(text(move || format!("{:02}", members().len())), text::MICRO).text_color(move || if board() { color::background() } else { color::muted_foreground() })),
            )
            .child(dynamic(move || {
                let here = members();
                if here.is_empty() {
                    typeset(text(props.empty), text::MICRO).uppercase().p(space::S4).text_center().border(stroke::HAIRLINE).border_dashed().border_color(color::border).text_color(color::muted_foreground).into_element()
                } else {
                    view().gap(space::S2).children(here.into_iter().map(move |i| card(i, c))).into_element()
                }
            }))
            .child(dynamic(move || (!props.add.with(|a| a.is_empty())).then(|| button().label(props.add).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(KanbanEvent::Add(c as u32))))))
    };
    scroll()
        .horizontal()
        .w_full()
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::Group)
                .label(props.label)
                .flex_row()
                .items_start()
                .gap(move || if board() { space::S3 } else { space::S0 })
                .child(dynamic(move || view().flex_row().items_start().gap(move || if board() { space::S3 } else { space::S0 }).children((0..width()).map(column)))),
        )
}
