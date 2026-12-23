//! 0293 PullToRefresh: a feed that syncs when pulled past its mark; the pull fills a row of cells or a rule, the call flips at the mark, the cells step while it syncs and the sync time lights after (reference image 2 LED rows, image 4 LCD readouts).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    adaptive::touch_height,
    styled::text::typeset,
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`PullToRefresh`]; `cells` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PullToRefreshVariant {
    /// Eight cells light one by one as the pull nears the mark.
    #[default]
    Cells,
    /// One accent rule grows from the middle as the pull nears the mark.
    Rule,
}

/// The props of [`PullToRefresh`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PullToRefreshProps {
    /// What screen readers call the feed.
    pub label: Prop<SharedString>,
    /// The feed rows.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The calls: pull, release past the mark, syncing, then synced with `{time}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether a sync runs; the app clears it when the sync ends.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// When the last sync ended, filled into the synced call.
    #[prop(default)]
    pub updated: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PullToRefreshVariant>,
}

/// What a [`PullToRefresh`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PullToRefreshEvent {
    /// Pulled past the mark, or Mod+R or F5 pressed while focused.
    Refresh,
}

/// The cells across the indicator.
const CELLS: usize = 8;

/// A pull refreshes once it passes `space::S16`; the native scroll view keeps that room while it syncs.
#[component]
pub fn PullToRefresh(props: PullToRefreshProps, cx: Scope<PullToRefreshEvent>) -> impl IntoElement {
    let mark = space::S16.0;
    let (pull, run, lit) = (animated_value(0.0), animated_value(0.0), animated_value(0.0));
    let call = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let was = signal(false);
    effect(move || {
        let now = props.loading.get();
        if now && !reduce_motion() {
            run.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::TICK).easing(motion::LINEAR).infinite());
        } else {
            run.set(0.0);
        }
        if was.get_untracked() && !now && !reduce_motion() {
            lit.keyframes([Keyframe::new(1.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::HOLD).easing(motion::LINEAR));
        }
        was.set(now);
    });
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        for key in ["mod+r", "f5"] {
            on_key_with(key, KeyOptions { when: When::NotEditing, ..KeyOptions::default() }, move |_| {
                if !props.loading.get_untracked() {
                    cx.emit(PullToRefreshEvent::Refresh);
                }
            });
        }
    });
    let cell = move |i: usize| {
        let step = mark / CELLS as f32;
        let filled = pull.interpolate(&[step * i as f32, step * (i + 1) as f32], &[0.15, 1.0]);
        let part = 1.0 / CELLS as f32;
        let dip = run.interpolate(&[part * i as f32, part * (i as f32 + 0.5), part * (i + 1) as f32], &[1.0, 0.2, 1.0]);
        view().flex_1().h(space::S2).bg(color::primary).bind_opacity(&filled.mul(&dip))
    };
    let meter = move || match props.variant.get() {
        PullToRefreshVariant::Cells => view().flex_row().w_full().gap(stroke::BORDER).children((0..CELLS).map(cell)).into_element(),
        PullToRefreshVariant::Rule => view()
            .w_full()
            .h(stroke::BORDER)
            .bg(color::primary)
            .bind_transform(TransformKind::ScaleX, &pull.interpolate(&[0.0, mark], &[0.0, 1.0]))
            .bind_opacity(&run.interpolate(&[0.0, 0.5, 1.0], &[1.0, 0.3, 1.0]))
            .into_element(),
    };
    let turn = mark * 0.85;
    let calls = view()
        .relative()
        .w_full()
        .h(text::LABEL.line_height)
        .style_when(props.loading, |s| s.hidden())
        .child(typeset(text(move || call(0)), text::LABEL).absolute().text_color(color::muted_foreground).bind_opacity(&pull.interpolate(&[turn, mark], &[1.0, 0.0])))
        .child(typeset(text(move || call(1)), text::LABEL).absolute().text_color(color::foreground).bind_opacity(&pull.interpolate(&[turn, mark], &[0.0, 1.0])));
    let indicator = view()
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .right(space::S0)
        .h(space::S16)
        .justify_center()
        .gap(space::S2)
        .px(space::S4)
        .bind_transform(TransformKind::TranslateY, &pull.interpolate(&[0.0, mark], &[-mark, 0.0]))
        .child(calls)
        .child(when(props.loading, move || typeset(text(move || call(2)), text::LABEL).text_color(color::foreground)))
        .child(dynamic(meter));
    let row = move |i: usize| {
        let item = move || props.items.with(|v| v.get(i).cloned().unwrap_or_default());
        view()
            .accessible(true)
            .label(item)
            .flex_row()
            .items_center()
            .gap(space::S3)
            .h(touch_height(size::CONTROL_LARGE))
            .px(space::S4)
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .bg(color::card)
            .child(typeset(text(format!("{:02}", i + 1)), text::CAPTION).text_color(color::muted_foreground))
            .child(typeset(text(item), text::BODY).flex_1().number_of_lines(1).text_color(color::card_foreground))
    };
    let synced = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .h(touch_height(size::CONTROL_SMALL))
        .px(space::S4)
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .accessible(true)
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .style_when(move || props.updated.with(|t| t.is_empty()), |s| s.hidden())
        .child(view().size(space::S2).bg(color::success).bind_opacity(&lit.interpolate(&[0.0, 1.0], &[0.25, 1.0])))
        .child(typeset(text(move || call(3).replace("{time}", &props.updated.get())), text::LABEL).text_color(color::foreground));
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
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
        .child(synced)
        .child(
            view().relative().h(size::CONTROL * 8.0).overflow_hidden().child(indicator).child(
                scroll()
                    .size_full()
                    .pull_value(&pull)
                    .refresh_indicator(Some(space::S16))
                    .refreshing(props.loading)
                    .on_refresh(move || cx.emit(PullToRefreshEvent::Refresh))
                    .child(dynamic(move || view().children((0..props.items.with(Vec::len)).map(row)).into_element())),
            ),
        )
}
