//! 0338 SwingControl: how late every other note of a bar comes, shown as notes that a drag pushes off their places.

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    behavior::dial::steps,
    motion::{animate, state_transition},
    styled::{
        crossfader::choice,
        look::{choices, named, raised, ringed, says},
        text::{fill, typeset},
    },
    tokens::{color, motion, opacity, radius, shadow, space, stroke, text},
};

/// The look of a [`SwingControl`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SwingControlVariant {
    /// A strip with a border.
    #[default]
    Outline,
    /// A strip with a quiet fill.
    Secondary,
}

/// The props of [`SwingControl`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwingControlProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The swing, 0 for straight to 1 for 75 percent.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The grid names, eighths first.
    #[prop(default)]
    pub grids: Prop<Vec<SharedString>>,
    /// The grid in use: its index.
    #[prop(default)]
    pub grid: Prop<u32>,
    /// The readout with `{value}`, the word for no swing, and the name of the choice of grids.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SwingControlVariant>,
    /// The height of the strip: 48, 64 or 80 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SwingControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwingControlEvent {
    /// The swing changed.
    #[args(swing)]
    Change(f32),
    /// Another grid was chosen.
    #[args(index)]
    Grid(u32),
}

/// One percent of swing as a share of the range.
const STEP: f32 = 0.04;

/// The length of a note as a share of its pair's.
const NOTE: f32 = 0.2;

/// How far a pair's second note moves at most, as a share of the pair.
const REACH: f32 = 0.25;

/// A drag along the strip swings the notes; with the focus, Left and Right do and 0 sets them straight.
#[component]
pub fn SwingControl(props: SwingControlProps, cx: Scope<SwingControlEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S12,
        Size::Default => space::S16,
        Size::Large => space::S16 + space::S4,
    };
    let quiet = move || props.variant.get() == SwingControlVariant::Secondary;
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let (amount, grid, wide) = (signal(0.0f32), signal(0u32), signal(0.0f32));
    effect(move || amount.set(props.value.get().max(0.0).min(1.0)));
    effect(move || grid.set(props.grid.get()));
    let offered = choices(props.grids);
    // The grid in use: the chosen one while it has a name, else the first that has.
    let current = move || offered.with(|o| o.iter().map(|g| g.0).find(|&at| at == grid.get() as usize).or(o.first().map(|g| g.0)).unwrap_or(grid.get() as usize));
    let pairs = move || if current() == 0 { 4 } else { 8 };
    let drag = animated_value(0.0);
    effect(move || animate(&drag, amount.get() * wide.get(), motion::BASE, motion::OUT));
    let commit = move |to: f32| {
        let to = ((to / STEP).round() * STEP).clamp(0.0, 1.0);
        amount.set(to);
        animate(&drag, to * wide.get_untracked(), motion::FAST, motion::OUT);
        cx.emit(SwingControlEvent::Change(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys, move |_| commit(amount.get_untracked() + STEP));
        on_key_with("left", keys, move |_| commit(amount.get_untracked() - STEP));
        on_key_with("0", keys, move |_| commit(0.0));
    });
    let percent = move || (50.0 + amount.get() * 25.0).round();
    let straight = move || amount.get() == 0.0;
    let readout = move || if straight() { word(1) } else { fill(&word(0), &[("value", &format!("{:.0}", percent()))]) };
    let notes = move || {
        let (w, n) = (wide.get(), pairs());
        let pair = w / n as f32;
        let shift = drag.interpolate(&[0.0, w.max(1.0)], &[0.0, pair * REACH]);
        let note = move |at: f32| {
            let high = space::S6;
            view().absolute().left(px(at * pair) + space::S1).top((tall() - high) / 2.0 - stroke::BORDER).w(px(pair * NOTE)).h(high).rounded(radius::CHECK)
        };
        let line = move |k: i32| view().absolute().left(px(k as f32 * pair)).top(space::S0).bottom(space::S0).w(stroke::BORDER).bg(color::border);
        view()
            .absolute()
            .inset(space::S0)
            .children((1..n).map(line))
            .children((0..n).map(move |k| note(k as f32).bg(|| color::primary().opacity(opacity::REST))))
            .children((0..n).map(move |k| note(k as f32 + 0.5).border(stroke::BORDER).border_color(color::input)))
            .children((0..n).map(move |k| note(k as f32 + 0.5).bg(color::primary).bind_transform(TransformKind::TranslateX, &shift)))
            .into_element()
    };
    let strip = steps(state_transition(view()), move |by| commit(amount.get_untracked() + by * STEP))
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(50.0), max: Some(75.0), now: Some(percent()), text: Some(readout()).filter(|w| says(w)).map(|w| w.to_string().into()), ..Default::default() }))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .relative()
        .w_full()
        .h(move || touch_height(tall()))
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(move || if quiet() { AdaptiveColor::TRANSPARENT } else { color::input() })
        .bg(move || if quiet() { color::muted() } else { raised() })
        .style_when(move || !quiet(), |s| s.shadow(shadow::XS))
        .cursor(Cursor::EwResize)
        .focus_visible(ringed)
        .on_layout(move |b: &Bounds<Points>| wide.set((b.size.width - stroke::BORDER * 2.0).0))
        .pan_values(Some(&drag), None)
        .on_pan_end(move |e: &PanEvent| commit(e.value_x.expect("a swing strip's pan binds X") / wide.get_untracked().max(1.0)))
        .child(dynamic(notes));
    let pick = move |at: usize| {
        let i = offered.with_untracked(|o| o[at].0);
        grid.set(i as u32);
        cx.emit(SwingControlEvent::Grid(i as u32));
    };
    let grids = choice(move || SharedString::from(format!("{} {}", props.label.get(), word(2)).trim_end().to_string()), move || offered.with(|o| o.iter().map(|g| g.1.clone()).collect()), move || offered.with(|o| o.iter().position(|g| g.0 == current()).unwrap_or(o.len())), pick);
    let figure = move || typeset(text(readout).number_of_lines(1), text::STAT).max_w(relative(1.0)).tabular_nums().text_color(move || if straight() { color::muted_foreground() } else { color::foreground() });
    let head = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(space::S2)
        .style_when(move || readout().is_empty() && offered.with(Vec::is_empty), |s| s.hidden())
        .child(named(readout, figure))
        .child(view().flex_row().flex_wrap().max_w(relative(1.0)).items_center().gap(space::S3).child(when(move || !offered.with(Vec::is_empty) && !word(2).is_empty(), move || typeset(text(move || word(2)).number_of_lines(1), text::BODY).max_w(relative(1.0)).text_color(color::muted_foreground))).child(grids));
    view().w_full().gap(space::S3).child(head).child(strip)
}
