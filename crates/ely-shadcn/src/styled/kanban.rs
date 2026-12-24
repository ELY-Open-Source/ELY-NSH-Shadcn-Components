//! 0153 Kanban: a board of columns whose cards are dragged to their next place, or sent there by their buttons.

use std::{collections::HashMap, sync::Arc, time::Duration};

use nsh_core::{Cursor, DragEvent, DragValue, TouchEvent, TouchPhase, TransformKind, prelude::*};

use crate::{
    ButtonVariant, IconButtonVariant, Size,
    adaptive::touch_height,
    button, icon_button,
    motion::{control_transition, spring},
    styled::{
        icon::IconGlyph,
        look::{appear, card as surface, named, says},
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`Kanban`]; `board` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KanbanVariant {
    /// Muted columns.
    #[default]
    Board,
    /// Open columns with a hairline between them.
    Lanes,
}

/// The props of [`Kanban`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KanbanProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The column titles, in the order the work goes.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The card titles; a column shows its cards in this order until one is moved.
    #[prop(default)]
    pub cards: Prop<Vec<SharedString>>,
    /// Each card's column, an index in `columns`; the board keeps moves until the app sets others.
    #[prop(default)]
    pub lanes: Prop<Vec<u32>>,
    /// The button under each column that asks for a new card; empty shows none.
    #[prop(default)]
    pub add: Prop<SharedString>,
    /// What screen readers hear on the buttons that move a card; `{card}` and `{column}` are the card and where it goes.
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
    /// A card went to another column: its index and the column.
    #[args(card, column)]
    Move(u32, u32),
    /// A card took another place in its column, or one in a new column, after `move`: its index and the place from the top.
    #[args(card, place)]
    Place(u32, u32),
    /// The button under a column was pressed: the column.
    Add(u32),
}

/// The narrowest a column gets; narrower boards scroll sideways.
const COLUMN: Points = px(space::S16.0 * 3.5);

/// The gap between cards.
const GAP: Points = space::S2;

/// How far a lifted card leans, in degrees.
const TILT: f32 = 2.0;

/// The fill of a column: muted in light, half of it in dark, where it would outshine the cards.
pub(crate) fn ground() -> AdaptiveColor {
    AdaptiveColor { light: color::muted().light, dark: color::muted().opacity(opacity::DISABLED).dark }
}

/// What a drag carries: a card of one board, which others do not take.
struct Carried {
    board: Arc<()>,
    card: usize,
}

/// A card in the air, and the column and place among its other cards a drop would give it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lifted {
    card: usize,
    to: Option<(usize, usize)>,
}

/// `order` with `card` before the `place`th of `others`, the other cards of its column, or after them all.
fn placed(order: &[usize], others: &[usize], card: usize, place: usize) -> Vec<usize> {
    let mut next: Vec<usize> = order.iter().copied().filter(|i| *i != card).collect();
    let of = |i: &usize| next.iter().position(|n| n == i);
    let at = match (others.get(place), others.last()) {
        (Some(before), _) => of(before),
        (None, Some(last)) => of(last).map(|at| at + 1),
        (None, None) => None,
    };
    next.insert(at.unwrap_or(next.len()), card);
    next
}

/// A board: a mouse drags a card at once and a finger after a long press, Escape puts it back, and the cards around its next place spring apart.
#[component]
pub fn Kanban(props: KanbanProps, cx: Scope<KanbanEvent>) -> impl IntoElement {
    let board = Arc::new(());
    let muted = move || props.variant.get() == KanbanVariant::Board;
    let width = computed(move || props.columns.with(Vec::len));
    let title = move |c: usize| props.columns.with(|t| t.get(c).cloned().unwrap_or_default());
    let name = move |i: usize| props.cards.with(|t| t.get(i).cloned().unwrap_or_default());
    let lanes = signal(props.lanes.get_untracked());
    effect(move || lanes.set(props.lanes.get()));
    let order = signal(Vec::<usize>::new());
    effect(move || {
        let count = props.cards.with(Vec::len);
        order.update(|o| {
            o.retain(|i| *i < count);
            let new: Vec<usize> = (0..count).filter(|i| !o.contains(i)).collect();
            o.extend(new);
        });
    });
    let lane = move |i: usize| lanes.with(|l| l.get(i).map(|c| *c as usize));
    let members = move |c: usize| order.with(|o| o.iter().copied().filter(|i| lane(*i) == Some(c) && says(&name(*i))).collect::<Vec<_>>());
    let others = move |c: usize, card: usize| untracked(|| members(c)).into_iter().filter(|i| *i != card).collect::<Vec<_>>();
    // The size of each card, the point it was taken by, the one in the air, the one that lands and from where, and the slot one left.
    let sizes = signal(HashMap::<usize, nsh_core::Size<Points>>::new());
    let grab = signal(Point::<Points>::default());
    let lifted = signal(None::<Lifted>);
    let landing = signal(None::<(usize, Point<Points>)>);
    let left = signal(None::<(usize, usize, f32)>);
    let settling = stored(None::<Spawned<()>>);
    let tall = move |i: usize| sizes.with_untracked(|s| s.get(&i).map_or(0.0, |s| s.height.0));
    let slot = move |i: usize| tall(i) + GAP.0;
    let put = move |card: usize, c: usize, place: usize| {
        let (from, rest) = (untracked(|| lane(card)), others(c, card));
        let was = untracked(|| members(c)).iter().position(|i| *i == card);
        batch(|| {
            order.update(|o| *o = placed(o, &rest, card, place));
            lanes.update(|l| {
                if let Some(at) = l.get_mut(card) {
                    *at = c as u32;
                }
            });
        });
        if from != Some(c) {
            cx.emit(KanbanEvent::Move(card as u32, c as u32));
        }
        if was != Some(place) {
            cx.emit(KanbanEvent::Place(card as u32, place as u32));
        }
    };
    let send = move |card: usize, from: usize, to: usize| {
        let place = untracked(|| members(from)).iter().position(|i| *i == card).unwrap_or_default();
        left.set(Some((from, place, slot(card))));
        put(card, to, others(to, card).len());
    };
    // The place in column `c`, whose cards begin at `start`, that stands nearest to the card held at `at`.
    let nearest = move |c: usize, start: Point<Points>, card: usize, at: Point<Points>| {
        let held = (at.y - start.y - grab.get_untracked().y).0;
        let mut top = 0.0;
        others(c, card).into_iter().filter(|i| {
            let above = top + slot(*i) / 2.0 < held;
            top += slot(*i);
            above
        }).count()
    };
    let beside = move |c: usize, back: bool| if back { c.checked_sub(1) } else { (c + 1 < width.get()).then_some(c + 1) };
    let towards = move |i: usize, to: usize| props.shift.with(|s| fill(s, &[("card", &name(i)), ("column", &title(to))]));
    let step = move |i: usize, c: usize, back: bool| {
        beside(c, back).map(|to| {
            let label = move || towards(i, to);
            named(label, move || icon_button()
                .glyph(if back { IconGlyph::ArrowLeft } else { IconGlyph::ArrowRight })
                .label(Prop::bind(label))
                .variant(IconButtonVariant::Ghost)
                .size(Size::Small)
                .on_press(move || send(i, c, to)))
        })
    };
    let words = move |i: usize| typeset(text(move || name(i)), text::BODY).flex_shrink(1.0).text_color(color::card_foreground);
    let face = move |element: View| surface(element).rounded(radius::LG).shadow(shadow::XS).p(space::S3);
    let card = move |i: usize, c: usize, place: ReadSignal<usize>, carried: DragValue| {
        // How far the card gives way to the one in the air: up where that left, down where it would land.
        let give = computed(move || {
            let l = lifted.get()?;
            if l.card == i {
                return Some(0.0);
            }
            let home = untracked(|| if lane(l.card) == Some(c) { members(c).iter().position(|m| *m == l.card) } else { None });
            let after = home.is_some_and(|home| place.get() > home);
            let at = place.get() - usize::from(after);
            let up = if l.to.is_some() && after { slot(l.card) } else { 0.0 };
            let down = if l.to.is_some_and(|(to, before)| to == c && at >= before) { slot(l.card) } else { 0.0 };
            Some(down - up)
        });
        let shift = animated_value(0.0);
        // A drop lays the cards out where they already stand.
        effect(move || match give.get() {
            Some(to) => spring(&shift, to, motion::SNAP),
            None => shift.set(0.0),
        });
        let before = left.get_untracked();
        effect(move || {
            let gone = left.get();
            if let Some((from, at, room)) = gone.filter(|_| gone != before)
                && from == c
                && place.get_untracked() >= at
            {
                shift.set(room);
                spring(&shift, 0.0, motion::GENTLE);
            }
        });
        let (x, y, lean, lift) = (animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0));
        let lands = move || landing.with(|l| l.is_some_and(|(card, _)| card == i));
        effect(move || {
            if let Some((_, from)) = landing.get().filter(|(card, _)| *card == i) {
                for (value, start) in [(&x, from.x.0), (&y, from.y.0), (&lean, TILT)] {
                    value.set(start);
                    spring(value, 0.0, motion::GENTLE);
                }
            }
        });
        effect(move || spring(&lift, if lifted.with(|l| l.is_some_and(|l| l.card == i)) { TILT } else { 0.0 }, motion::SNAP));
        // The core puts what follows the pointer with its corner there; it stands as it was taken.
        let preview = view()
            .translate_x(move || -grab.get().x)
            .translate_y(move || -grab.get().y)
            .child(face(view()).w(move || sizes.with(|s| s.get(&i).map_or(COLUMN, |s| s.width))).shadow(shadow::XL).bind_transform(TransformKind::Rotate, &lift).child(words(i)));
        let steps = move || control_transition(view())
            .flex_row()
            .items_center()
            .style_when(is_desktop(), |s| {
                s.absolute()
                    .top(space::S1)
                    .right(space::S1)
                    .rounded(radius::MD)
                    .bg(color::card)
                    .opacity(0.0)
                    // A card carried over this one shows none of its buttons.
                    .group_hover(move |s| s.opacity(move || if lifted.with(|l| l.is_none_or(|l| l.to.is_none())) { 1.0_f32 } else { 0.0 }))
            })
            .focus_within(|s| s.opacity(1.0))
            .style_when(!is_desktop(), |s| s.justify_end().h(touch_height(size::CONTROL_SMALL)).gap(space::S3).px(space::S1_5).mb(-space::S1_5))
            .children(step(i, c, true))
            .children(step(i, c, false));
        let me = element_ref();
        let body = face(view())
            .role(AccessibilityRole::Group)
            .label(move || name(i))
            .group()
            .cursor(Cursor::Grab)
            .app_class(Some(SharedString::from("data-dragging:opacity-0")))
            .on_layout(move |b: &Bounds<Points>| {
                sizes.update(|s| {
                    s.insert(i, b.size);
                })
            })
            .element_ref(&me)
            .on_touch(move |e: &TouchEvent| {
                let Some(at) = e.points.first().map(|p| p.page).filter(|_| e.phase == TouchPhase::Start) else { return };
                lifted.set(None);
                spawn(async move {
                    if let Some(here) = me.measure().await {
                        grab.set(at - here.page);
                    }
                });
            })
            .drag_value(carried)
            .drag_preview(preview)
            .bind_transform(TransformKind::TranslateX, &x)
            .bind_transform(TransformKind::TranslateY, &y)
            .bind_transform(TransformKind::Rotate, &lean)
            .child(words(i))
            .child(when(move || [true, false].into_iter().filter_map(|back| beside(c, back)).any(|to| says(&towards(i, to))), steps));
        let sent = left.get_untracked().is_some() && !untracked(lands);
        view()
            .z_index(move || i32::from(lands()))
            .bind_transform(TransformKind::TranslateY, &shift)
            .child(if sent { appear(view()).child(body) } else { body })
    };
    let column = move |c: usize, board: Arc<()>| {
        let start = signal(Point::<Points>::default());
        let taken = {
            let board = board.clone();
            move |v: &DragValue| v.downcast_ref::<Carried>().filter(|c| Arc::ptr_eq(&c.board, &board)).map(|c| c.card)
        };
        let (takes, over, dropped) = (taken.clone(), taken.clone(), taken);
        let guest = computed(move || lifted.get().filter(|l| l.to.is_some_and(|(to, _)| to == c) && lane(l.card) != Some(c)).map(|l| l.card));
        let count = computed(move || members(c).len());
        let heading = view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(size::CONTROL_SMALL)
            .px(space::S2)
            .child(view().flex_shrink(1.0).child(named(move || title(c), move || typeset(text(move || title(c)).number_of_lines(1), text::LABEL).role(AccessibilityRole::Header).text_color(color::foreground))))
            .child(typeset(text(move || count.get().to_string()), text::CAPTION).tabular_nums().text_color(color::muted_foreground));
        let cards = view()
            .gap(GAP)
            .pb(move || guest.get().map_or(space::S0, |card| px(slot(card))))
            .on_layout(move |b: &Bounds<Points>| start.set(b.origin))
            .child(each(move || members(c), |i: &usize| *i, move |i: ReadSignal<usize>, place: ReadSignal<usize>| {
                let i = i.get_untracked();
                card(i, c, place, DragValue::new(Carried { board: board.clone(), card: i }))
            }))
            .child(dynamic(move || {
                (count.get() == 0 && guest.get().is_none())
                    .then(|| view().h(space::S16).items_center().justify_center().child(named(move || props.empty.get(), move || typeset(text(props.empty), text::BODY).text_color(color::muted_foreground))))
            }));
        let add = dynamic(move || {
            props.add.with(|a| says(a))
                .then(|| button().label(props.add).icon(IconGlyph::Plus).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || cx.emit(KanbanEvent::Add(c as u32))).justify_start().px(space::S2))
        });
        view()
            .role(AccessibilityRole::List)
            .label(move || title(c))
            .flex_1()
            .basis(space::S0)
            .min_w(COLUMN)
            .gap(GAP)
            .p(space::S2)
            .rounded(move || if muted() { radius::XL } else { radius::NONE })
            .border_l(move || if muted() || c == 0 { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .bg(move || if muted() { ground() } else { AdaptiveColor::TRANSPARENT })
            .can_drop(move |v: &DragValue| takes(v).is_some())
            .on_drag_over(move |e: &DragEvent| {
                let Some(card) = over(&e.value) else { return };
                let next = Some(Lifted { card, to: Some((c, nearest(c, start.get_untracked(), card, e.position))) });
                if lifted.get_untracked() != next {
                    lifted.set(next);
                }
            })
            .on_drag_leave(move |_: &DragEvent| lifted.update(|l| *l = l.map(|l| Lifted { to: None, ..l })))
            .on_drop(move |e: &DragEvent| {
                let Some(card) = dropped(&e.value) else { return };
                let place = nearest(c, start.get_untracked(), card, e.position);
                let top: f32 = others(c, card).into_iter().take(place).map(slot).sum();
                let from = e.position - grab.get_untracked() - start.get_untracked() - Point::new(space::S0, px(top));
                lifted.set(None);
                landing.set(Some((card, from)));
                if let Some(clock) = settling.replace(Some(set_timeout(Duration::from_millis(motion::SLOW as u64), move || landing.set(None)))) {
                    clock.cancel();
                }
                put(card, c, place);
            })
            .child(heading)
            .child(cards)
            .child(add)
    };
    let gap = move || if muted() { space::S3 } else { space::S0 };
    let viewport = signal(0.0_f32);
    let whole = move || px(viewport.get().max((COLUMN + gap()).0 * width.get() as f32 - gap().0));
    scroll().horizontal().w_full().on_layout(move |b: &Bounds<Points>| viewport.set(b.size.width.0)).child(
        view()
            .role(AccessibilityRole::Group)
            .label(props.label)
            .flex_row()
            .w(whole)
            .gap(gap)
            .child(dynamic(move || (0..width.get()).map(|c| column(c, board.clone())).collect::<Vec<_>>())),
    )
}
