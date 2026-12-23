//! 0296 InfiniteScroll: a recycled list that asks for more rows as its end nears; its foot steps a row of cells while rows load, closes with a hatched end plate, or names a failure with a retry key (reference image 2 LED rows, image 9 hatched blanks).

use nsh_core::{keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        button::{ButtonVariant, button},
        text::typeset,
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of an [`InfiniteScroll`]; `ledger` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InfiniteScrollVariant {
    /// A numbered gutter ruled off at the left of every row.
    #[default]
    Ledger,
    /// Rows without the gutter.
    Plain,
}

/// The props of [`InfiniteScroll`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InfiniteScrollProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// The rows loaded so far.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// Each row's detail line.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The words: loading, the end, retry.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether more rows are loading.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Whether every row is loaded.
    #[prop(default)]
    pub done: Prop<bool>,
    /// Why the last load failed; empty when it did not.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<InfiniteScrollVariant>,
}

/// What an [`InfiniteScroll`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InfiniteScrollEvent {
    /// The end came near: load the next rows.
    More,
    /// The retry key was pressed after a failure.
    Retry,
}

/// The cells in the loading foot.
const CELLS: usize = 6;

/// Only the rows in view are built, so it holds 100,000 rows; it asks for more once per approach while idle, unfailed and not done; End jumps to the foot.
#[component]
pub fn InfiniteScroll(props: InfiniteScrollProps, cx: Scope<InfiniteScrollEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let failed = move || !props.error.with(|e| e.is_empty());
    let gutter = move || props.variant.get() == InfiniteScrollVariant::Ledger;
    let run = animated_value(0.0);
    effect(move || {
        if props.loading.get() && !reduce_motion() {
            run.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::TICK).easing(motion::LINEAR).infinite());
        } else {
            run.set(0.0);
        }
    });
    let cell = move |i: usize| {
        let part = 1.0 / CELLS as f32;
        view().w(space::S3).h(space::S2).bg(color::primary).bind_opacity(&run.interpolate(&[part * i as f32, part * (i as f32 + 0.5), part * (i + 1) as f32], &[0.2, 1.0, 0.2]))
    };
    let loading = view()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(space::S3)
        .h(touch_height(size::CONTROL_LARGE))
        .style_when(move || !props.loading.get() || failed(), |s| s.hidden())
        .child(view().flex_row().gap(stroke::BORDER).children((0..CELLS).map(cell)))
        .child(typeset(text(move || word(0)), text::LABEL).text_color(color::muted_foreground));
    let end = view()
        .relative()
        .items_center()
        .justify_center()
        .h(touch_height(size::CONTROL_LARGE))
        .overflow_hidden()
        .style_when(move || !props.done.get() || props.loading.get() || failed(), |s| s.hidden())
        .child(view().absolute().inset(space::S0).bg(color::muted))
        .child(typeset(text(move || word(1)), text::LABEL).px(space::S2).bg(color::background).text_color(color::foreground));
    let fault = view()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .min_h(touch_height(size::CONTROL_LARGE))
        .px(space::S4)
        .border_l(stroke::BORDER)
        .border_color(color::destructive)
        .accessible(true)
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .style_when(move || !failed(), |s| s.hidden())
        .child(typeset(text(props.error), text::BODY).flex_1().text_color(color::destructive))
        .child(button().label(move || word(2)).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(InfiniteScrollEvent::Retry)));
    let foot = view().child(loading).child(end).child(fault);
    let rows = element_ref();
    let row = move |at: Position| {
        let line = move || props.rows.with(|r| r.get(at.index()).cloned().unwrap_or_default());
        let note = move || props.details.with(|d| d.get(at.index()).cloned().unwrap_or_default());
        view()
            .accessible(true)
            .label(move || SharedString::from(format!("{} {}", line(), note())))
            .flex_row()
            .items_center()
            .h(touch_height(size::CONTROL_LARGE))
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .child(
                view()
                    .w(space::S12)
                    .h_full()
                    .items_center()
                    .justify_center()
                    .border_r(stroke::BORDER)
                    .border_color(color::border)
                    .style_when(move || !gutter(), |s| s.hidden())
                    .child(typeset(text(move || format!("{:05}", at.index() + 1)), text::CAPTION).text_color(color::muted_foreground)),
            )
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .px(space::S3)
                    .child(typeset(text(line), text::LABEL).number_of_lines(1).text_color(color::foreground))
                    .child(typeset(text(note), text::BODY).number_of_lines(1).text_color(color::muted_foreground)),
            )
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        on_key_with("end", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| rows.scroll_to_end(!reduce_motion()));
        on_key_with("home", KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| rows.scroll_to_offset(space::S0, !reduce_motion()));
    });
    let list = list(move || props.rows.with(Vec::len), row)
        .estimated_item_size(touch_height(size::CONTROL_LARGE))
        .footer(foot)
        .on_load_more(move || {
            if !props.loading.get_untracked() && !props.done.get_untracked() && props.error.with_untracked(|e| e.is_empty()) {
                cx.emit(InfiniteScrollEvent::More);
            }
        })
        .element_ref(&rows)
        .h(size::CONTROL * 10.0)
        .w_full();
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .focus_visible(|s| s.border_color(color::ring))
        .w_full()
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::background)
        .overflow_hidden()
        .child(list)
}
