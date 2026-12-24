//! 0296 InfiniteScroll: a list that asks for more rows as its end comes near, and says when they load, fail or run out.

use nsh_core::{LiveRegion, keymap::When, prelude::*};

use crate::{
    ButtonVariant, Size, button,
    adaptive::touch_height,
    styled::{
        icon::{IconGlyph, icon},
        pull_to_refresh::{focus_frame, spinner},
        look::{named, says},
        text::typeset,
    },
    tokens::{color, size, space, stroke, text},
};

/// The look of an [`InfiniteScroll`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InfiniteScrollVariant {
    /// The rows alone.
    #[default]
    Default,
    /// Each row's number before it.
    Numbered,
}

/// The props of [`InfiniteScroll`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InfiniteScrollProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// The rows loaded so far; only those near the screen are made.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The line under each row, in the same order; rows without one stand alone.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The words: loading, nothing more, and the button that tries again, which is left out without one.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// More rows are loading.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// There are no more rows.
    #[prop(default)]
    pub done: Prop<bool>,
    /// Why the last load failed; empty means it did not.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<InfiniteScrollVariant>,
}

/// What an [`InfiniteScroll`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InfiniteScrollEvent {
    /// The end came near: load more. Not sent while loading, after a failure or once `done`.
    More,
    /// The button that tries again was pressed.
    Retry,
}

const LOADING: usize = 0;
const END: usize = 1;
const RETRY: usize = 2;

/// The height of a row.
const ROW: Points = space::S16;

/// Fills its frame and scrolls in it; Home and End go to its ends.
#[component]
pub fn InfiniteScroll(props: InfiniteScrollProps, cx: Scope<InfiniteScrollEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned()).unwrap_or_default();
    let failed = move || props.error.with(|e| says(e));
    let quiet = move |i: usize| named(move || word(i), move || typeset(text(move || word(i)), text::BODY).flex_shrink(1.0).text_center().text_color(color::muted_foreground));
    let written = computed(move || props.rows.with(|r| (0..r.len()).filter(|i| says(&r[*i])).collect::<Vec<_>>()));
    let foot = view()
        .min_h(touch_height(size::HEADER))
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap(space::S2)
        .px(space::S4)
        .py(space::S2)
        .accessibility_live_region(|| LiveRegion::Polite)
        .child(dynamic(move || {
            if failed() {
                vec![
                    view()
                        .max_w(relative(1.0))
                        .flex_row()
                        .gap(space::S2)
                        .text_color(color::destructive)
                        .child(view().h(text::BODY.line_height).justify_center().child(icon().glyph(IconGlyph::Alert).size(Size::Small)))
                        .child(typeset(text(props.error), text::BODY).flex_shrink(1.0))
                        .into_element(),
                    when(move || says(&word(RETRY)), move || {
                        button().label(Prop::bind(move || word(RETRY))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(InfiniteScrollEvent::Retry))
                    })
                    .into_element(),
                ]
            } else if props.loading.get() {
                vec![view().text_color(color::muted_foreground).child(spinner(|| true)).into_element(), quiet(LOADING).into_element()]
            } else if props.done.get() {
                vec![quiet(END).into_element()]
            } else {
                Vec::new()
            }
        }));
    let row = move |at: Position| {
        let of = move |list: Prop<Vec<SharedString>>| written.with(|w| w.get(at.index()).copied()).and_then(|i| list.with(|l| l.get(i).cloned())).unwrap_or_default();
        let (line, note) = (move || of(props.rows), move || of(props.details));
        view()
            .accessible(true)
            .label(move || SharedString::from(format!("{} {}", line(), note()).trim_end().to_string()))
            .flex_row()
            .items_center()
            .gap(space::S4)
            .h(ROW)
            .px(space::S4)
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .child(when(move || props.variant.get() == InfiniteScrollVariant::Numbered, move || {
                typeset(text(move || (at.index() + 1).to_string()), text::BODY).min_w(space::S6).text_right().tabular_nums().text_color(color::muted_foreground)
            }))
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .gap(space::S0_5)
                    .child(typeset(text(line).number_of_lines(1), text::LABEL).text_color(color::foreground))
                    .child(when(move || says(&note()), move || typeset(text(note).number_of_lines(1), text::BODY).text_color(color::muted_foreground))),
            )
    };
    let (rows, focused) = (element_ref(), signal(false));
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("end", keys.clone(), move |_| rows.scroll_to_end(!reduce_motion()));
        on_key_with("home", keys, move |_| rows.scroll_to_offset(space::S0, !reduce_motion()));
    });
    let list = list(move || written.with(Vec::len), row)
        .estimated_item_size(ROW)
        .footer(foot)
        .on_load_more(move || {
            if untracked(|| !props.loading.get() && !props.done.get() && !failed()) {
                cx.emit(InfiniteScrollEvent::More);
            }
        })
        .element_ref(&rows)
        .flex_1();
    view()
        .role(AccessibilityRole::List)
        .label(props.label)
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .group()
        .size_full()
        .min_h(size::CONTROL * 10.0)
        .overflow_hidden()
        .child(list)
        .child(focus_frame())
}
