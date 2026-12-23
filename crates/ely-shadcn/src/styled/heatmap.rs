//! 0219 Heatmap: a value per row and column as cells of one color, stronger where the value is greater.

use nsh_core::{PanActivation, element::TouchClaim, keymap::When, prelude::*};

use crate::{
    adaptive::touch_min,
    motion::animate,
    styled::{
        chart_tooltip::{Entry, Reading, STRONG, card, float},
        line_chart::{chart, extent, figure, header, places, thinned},
        look::ringed,
        text::{measure, typeset},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`Heatmap`]; `cells` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum HeatmapVariant {
    /// Cells of one size, stronger with the value.
    #[default]
    Cells,
    /// Dots of one color, larger with the value.
    Dots,
}

/// The props of [`Heatmap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeatmapProps {
    /// The title; screen readers name the grid by it.
    pub label: Prop<SharedString>,
    /// The rows' names.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The columns' names; where they would run together, every few are shown.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// The values, one list per row; a missing one leaves its cell empty.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The words at the low and the high end of the scale under the grid.
    #[prop(default)]
    pub legend: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<HeatmapVariant>,
}

/// What a [`Heatmap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HeatmapEvent {
    /// A cell was pressed, or picked with Space: its row times the number of columns plus its column.
    #[args(index)]
    Select(u32),
}

/// The steps of the scale under the grid.
const SCALE: usize = 5;

/// How strong a cell is at `share` of the way from the least value to the greatest.
fn strength(share: f32) -> f32 {
    opacity::TINT + (1.0 - opacity::TINT) * share.clamp(0.0, 1.0)
}

/// The arrow keys, how far each moves, down and across, and whether it repeats while held.
const KEYS: [(&str, isize, isize); 6] = [("up", -1, 0), ("down", 1, 0), ("left", 0, -1), ("right", 0, 1), ("home", 0, isize::MIN), ("end", 0, isize::MAX)];

/// A grid that fades in once: the pointer, a finger or the arrow keys read a cell, a press or Space picks it and its value stays under the grid.
#[component]
pub fn Heatmap(props: HeatmapProps, cx: Scope<HeatmapEvent>) -> impl IntoElement {
    let (cursor, picked) = (signal(None::<(usize, usize)>), signal(None::<(usize, usize)>));
    let (focused, area) = (signal(false), signal(Size::<Points>::default()));
    let shape = computed(move || (props.rows.with(Vec::len), props.columns.with(Vec::len)));
    let inside = move |cell: &(usize, usize)| cell.0 < shape.get().0 && cell.1 < shape.get().1;
    let value = move |(r, c): (usize, usize)| props.values.with(|v| v.get(r).and_then(|row| row.get(c)).copied().unwrap_or(f64::NAN));
    let digits = computed(move || props.values.with(|v| places(v.iter().flatten().copied())));
    let ends = computed(move || props.values.with(|v| extent(v.iter().flatten().copied())));
    let share = move |cell: (usize, usize)| {
        let (lo, hi) = ends.get().filter(|_| value(cell).is_finite())?;
        Some(if hi > lo { ((value(cell) - lo) / (hi - lo)) as f32 } else { 1.0 })
    };
    let name = |names: Prop<Vec<SharedString>>, i: usize| names.with(|n| n.get(i).cloned().unwrap_or_default());
    let place = move |(r, c): (usize, usize)| SharedString::from(format!("{} · {}", name(props.rows, r), name(props.columns, c)));
    let worth = move |cell: (usize, usize)| figure(value(cell), digits.get(), "");
    let choose = move |cell: (usize, usize)| {
        picked.set(Some(cell));
        cx.emit(HeatmapEvent::Select((cell.0 * shape.get_untracked().1 + cell.1) as u32));
    };
    let under = move |at: Point<Points>| {
        let ((rows, columns), size) = (shape.get_untracked(), area.get_untracked());
        let step = |at: f32, room: f32, count: usize| (room > 0.0 && count > 0).then(|| ((at / room * count as f32).max(0.0) as usize).min(count - 1));
        step(at.y.0, size.height.0, rows).zip(step(at.x.0, size.width.0, columns))
    };
    effect(move || {
        if !focused.get() {
            return;
        }
        let options = || KeyOptions { when: When::NotEditing, repeat: true, ..KeyOptions::default() };
        for (key, down, across) in KEYS {
            on_key_with(key, options(), move |_| {
                let (rows, columns) = shape.get_untracked();
                let moved = |at: usize, by: isize, count: usize| at.saturating_add_signed(by).min(count.saturating_sub(1));
                let next = cursor.get_untracked().or(picked.get_untracked()).map_or((0, 0), |(r, c)| (moved(r, down, rows), moved(c, across, columns)));
                cursor.set((rows * columns > 0).then_some(next));
            });
        }
    });
    let reads = computed(move || focused.get() && cursor.with(Option::is_some));
    effect(move || {
        if reads.get() {
            on_key_with("escape", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| cursor.set(None));
        }
    });
    let cell = move |at: (usize, usize), handle: ElementRef| {
        let framed = move || picked.get() == Some(at);
        let fill = move || share(at).map_or_else(color::muted, |s| color::chart_1().opacity(strength(s)));
        let dot = move || view().w_full().max_w(space::S4).aspect_square().rounded(radius::FULL).bg(color::chart_1).scale(move || share(at).map_or(0.0, |s| strength(s).sqrt()));
        let dots = move || props.variant.get() == HeatmapVariant::Dots;
        view()
            .role(AccessibilityRole::Cell)
            .accessible(true)
            .element_ref(&handle)
            .label(move || SharedString::from(format!("{} {} {}", name(props.rows, at.0), name(props.columns, at.1), worth(at))))
            .accessibility_state(move || AccessibilityState { selected: framed(), ..AccessibilityState::default() })
            .flex_1()
            .min_w(space::S0)
            .items_center()
            .justify_center()
            .rounded(radius::SM)
            .bg(move || if dots() { AdaptiveColor::TRANSPARENT } else { fill() })
            .style_when(move || cursor.get() == Some(at), |s| s.border(stroke::BORDER).border_color(color::ring))
            .style_when(framed, |s| s.border(stroke::LINE).border_color(color::primary))
            .child(when(dots, dot))
    };
    let shown = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
    animate(&shown, 1.0, motion::EMPHASIS, motion::OUT);
    let handles = computed(move || (0..shape.get().0 * shape.get().1).map(|_| element_ref()).collect::<Vec<_>>());
    let cells = dynamic(move || {
        let (rows, columns) = shape.get();
        let handles = handles.get();
        view().flex_1().gap(space::S0_5).bind_opacity(&shown).children((0..rows).map(move |r| {
            let handles = handles.clone();
            view().role(AccessibilityRole::Row).flex_1().min_h(space::S6).flex_row().gap(space::S0_5).children((0..columns).map(move |c| cell((r, c), handles[r * columns + c])))
        }))
    });
    let read = move |e: &ResponderEvent| cursor.set(under(e.location));
    let grid = view()
        .role(AccessibilityRole::Grid)
        .label(props.label)
        .focusable(true)
        .accessibility_active_descendant(move || cursor.get().filter(inside).and_then(|(r, c)| handles.with(|h| h.get(r * shape.get().1 + c).copied())))
        .on_focus(move || focused.set(true))
        .on_blur(move || {
            focused.set(false);
            cursor.set(None);
        })
        .on_layout(move |b: &Bounds<Points>| area.set(b.size))
        .on_mouse_move(move |e: &MouseEvent| cursor.set(under(e.position)))
        .on_mouse_leave(move |_: &MouseEvent| cursor.set(None))
        .claim_touches(TouchClaim::on_pan(PanActivation::horizontal(space::S2, space::S2)))
        .on_responder_grant(read)
        .on_responder_move(read)
        .on_responder_release(move |_: &ResponderEvent| cursor.set(None))
        .on_responder_terminate(move |_: &ResponderEvent| cursor.set(None))
        .on_press(move |e: &PressEvent| {
            let cell = if e.clicks == 0 { cursor.get_untracked().or(Some((0, 0))).filter(inside) } else { under(e.position) };
            if let Some(cell) = cell {
                choose(cell);
            }
        })
        .relative()
        .flex_1()
        .min_h(touch_min())
        .rounded(radius::SM)
        .focus_visible(ringed)
        .child(view().flex_1().pointer_events(PointerEvents::None).child(cells));
    let tip = float(
        move || {
            let ((rows, columns), size) = (shape.get(), area.get());
            let middle = |at: usize, count: usize, room: Points| room * ((at as f32 + 0.5) / count as f32);
            cursor.get().filter(inside).map(|(r, c)| point(middle(c, columns, size.width), middle(r, rows, size.height)))
        },
        card(move || cursor.get().filter(inside).map(|cell| Reading { title: place(cell), entries: vec![Entry { value: worth(cell), ..Entry::default() }] })),
    );
    let beside = computed(move || px(props.rows.with(|r| r.iter().map(|n| measure(n, text::CAPTION)).fold(0.0, f32::max))) + space::S2);
    let quiet = |words: Text| typeset(words.number_of_lines(1), text::CAPTION).text_color(color::muted_foreground);
    let names = move |r: usize| view().flex_1().justify_center().child(quiet(text(move || name(props.rows, r))));
    let heads = move || {
        let count = shape.get().1;
        let widest = props.columns.with(|n| n.iter().map(|n| measure(n, text::CAPTION)).fold(0.0, f32::max));
        thinned(count, widest, area.get().width.0, count).into_iter().map(|at| (at as usize, count)).collect::<Vec<_>>()
    };
    let head = move |c: usize, count: usize| {
        view().absolute().left(relative((c as f32 + 0.5) / count as f32)).w(space::S0).items_center().child(quiet(text(move || name(props.columns, c))).whitespace_nowrap())
    };
    let scale = move || {
        let word = move |i: usize| quiet(text(move || name(props.legend, i)));
        let steps = (0..SCALE).map(|i| {
            let share = i as f32 / (SCALE - 1) as f32;
            view().size(space::S3).rounded(space::S0_5).bg(move || color::chart_1().opacity(strength(share)))
        });
        view().flex_row().items_center().gap(space::S2).child(word(0)).child(view().flex_row().gap(space::S0_5).children(steps)).child(word(1))
    };
    let chosen = move || picked.get().filter(inside);
    let foot = view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(space::S4)
        .min_h(text::CAPTION.line_height)
        .child(
            view()
                .flex_row()
                .flex_shrink(1.0)
                .gap(space::S1_5)
                .child(quiet(text(move || chosen().map(place).unwrap_or_default())).flex_shrink(1.0))
                .child(typeset(text(move || chosen().map(worth).unwrap_or_default()), STRONG).tabular_nums().text_color(color::foreground)),
        )
        .child(when(move || !props.legend.with(Vec::is_empty), scale));
    let plot = view()
        .gap(space::S2)
        .child(view().relative().h(text::CAPTION.line_height).ml(move || beside.get()).child(each(heads, |h| *h, move |h, _| head(h.get_untracked().0, h.get_untracked().1))))
        .child(
            view()
                .flex_row()
                .child(view().w(move || beside.get()).pr(space::S2).gap(space::S0_5).child(each(move || (0..shape.get().0).collect::<Vec<_>>(), |r| *r, move |r, _| names(r.get_untracked()))))
                .child(view().relative().flex_1().child(grid).child(tip)),
        )
        .child(foot);
    chart(header(props.label, Vec::new), plot)
}
