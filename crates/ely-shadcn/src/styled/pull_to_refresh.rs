//! 0293 PullToRefresh: a feed that loads again when it is pulled down past a mark.

use nsh_core::{AccessibilityState, LiveRegion, TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    styled::{
        icon::{IconGlyph, icon},
        look::says,
        text::typeset,
    },
    tokens::{color, size, space, stroke, text},
};

/// The look of a [`PullToRefresh`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PullToRefreshVariant {
    /// A spinner over words that say what letting go does.
    #[default]
    Default,
    /// The spinner alone.
    Spinner,
}

/// The props of [`PullToRefresh`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PullToRefreshProps {
    /// What screen readers call the feed.
    pub label: Prop<SharedString>,
    /// The rows.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The words: pull on, let go, refreshing, and when it was last refreshed with `{time}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// It is refreshing: the spinner turns over the rows until the app sets it back.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// When it was last refreshed, for `{time}`; empty shows no such line. Screen readers hear it change.
    #[prop(default)]
    pub updated: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PullToRefreshVariant>,
}

/// What a [`PullToRefresh`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PullToRefreshEvent {
    /// It was pulled past the mark, or Mod+R or F5 was pressed on it.
    Refresh,
}

const PULL: usize = 0;
const RELEASE: usize = 1;
const LOADING: usize = 2;
const UPDATED: usize = 3;

/// How far a pull must go, and the room kept over the rows while it refreshes.
const MARK: Points = space::S16;

/// The part of the way to the mark after which the words change.
const NEAR: f32 = 0.85;

/// How far the arc turns on its way to the mark, in degrees.
const TURN: f32 = 270.0;

/// The focus ring of a scroller that fills its frame, over its rows; the scroller is a `group`.
pub(crate) fn focus_frame() -> View {
    view().absolute().inset(space::S0).pointer_events(PointerEvents::None).group_focus_visible(|s| s.border(stroke::LINE).border_color(color::ring))
}

/// The arc of work under way, turning while `on` unless motion is reduced.
pub(crate) fn spinner(on: impl Fn() -> bool + 'static) -> View {
    view().style_when(move || on() && !reduce_motion(), |s| s.animate_spin()).child(icon().glyph(IconGlyph::Loader).size(Size::Small))
}

/// Fills its frame and scrolls in it; the rows uncover the spinner, which winds up with the pull and turns while the feed refreshes.
#[component]
pub fn PullToRefresh(props: PullToRefreshProps, cx: Scope<PullToRefreshEvent>) -> impl IntoElement {
    let loading = props.loading;
    let pull = animated_value(0.0);
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned()).unwrap_or_default();
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for key in ["mod+r", "f5"] {
            on_key_with(key, KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| {
                if !loading.get_untracked() {
                    cx.emit(PullToRefreshEvent::Refresh);
                }
            });
        }
    });
    let mark = MARK.0;
    let call = move |i: usize| typeset(text(move || word(i)), text::CAPTION).absolute().left(space::S0).right(space::S0).text_center().style_when(move || !says(&word(i)), |s| s.hidden());
    let near = [mark * NEAR, mark];
    let calls = when(move || props.variant.get() == PullToRefreshVariant::Default, move || {
        view()
            .w_full()
            .h(text::CAPTION.line_height)
            .child(when(loading, move || call(LOADING)).otherwise(move || {
                [call(PULL).bind_opacity(&pull.interpolate(&near, &[1.0, 0.0])), call(RELEASE).bind_opacity(&pull.interpolate(&near, &[0.0, 1.0]))]
            }))
    });
    let indicator = view()
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .right(space::S0)
        .h(MARK)
        .items_center()
        .justify_center()
        .gap(space::S1_5)
        .text_color(color::muted_foreground)
        // The rows cover it until it is pulled out: screen readers hear only that it refreshes.
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(move || !loading.get())
        .accessibility_live_region(|| LiveRegion::Polite)
        .bind_opacity(&pull.interpolate(&[0.0, mark / 2.0], &[0.0, 1.0]))
        .bind_transform(TransformKind::TranslateY, &pull.interpolate(&[mark, mark * 3.0], &[0.0, mark]))
        .child(view().bind_transform(TransformKind::Rotate, &pull.interpolate(&[0.0, mark], &[0.0, TURN])).child(spinner(move || loading.get())))
        .child(calls);
    let when_updated = move || if props.updated.with(|t| says(t)) { word(UPDATED).replace("{time}", &props.updated.get()) } else { String::new() };
    let updated = when(move || says(&when_updated()), move || {
        typeset(text(when_updated), text::CAPTION)
            .py(space::S2)
            .text_center()
            .tabular_nums()
            .text_color(color::muted_foreground)
            .accessibility_live_region(|| LiveRegion::Polite)
    });
    let row = |words: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        view()
            .min_h(touch_height(size::CONTROL_LARGE))
            .justify_center()
            .px(space::S4)
            .py(space::S2)
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .child(typeset(text(words), text::BODY).text_color(color::foreground))
    };
    let rows = scroll()
        .size_full()
        .pull_value(&pull)
        .refresh_indicator(Some(MARK))
        .refreshing(loading)
        .on_refresh(move || cx.emit(PullToRefreshEvent::Refresh))
        .child(view().bg(color::background).child(updated).child(each(move || props.items.with(|i| i.iter().filter(|i| says(i)).cloned().collect::<Vec<_>>()), SharedString::clone, row)));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .accessibility_state(move || AccessibilityState { busy: loading.get(), ..AccessibilityState::default() })
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .group()
        .size_full()
        .min_h(size::CONTROL * 8.0)
        .overflow_hidden()
        .child(indicator)
        .child(rows)
        .child(focus_frame())
}
