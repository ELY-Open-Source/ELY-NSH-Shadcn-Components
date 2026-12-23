//! 0234 Playlist: the queue under its count and total length; the current track is ruled vermilion with level bars that bounce while it plays (reference image 5 log rows, image 2 LED rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::state_transition,
    styled::{scrubber::clock, text::typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`Playlist`]; `ruled` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PlaylistVariant {
    /// Rows under hairlines.
    #[default]
    Ruled,
    /// Each track a bordered block.
    Blocks,
}

/// The props of [`Playlist`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PlaylistProps {
    /// What screen readers call the list.
    pub label: Prop<SharedString>,
    /// The tracks.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// Each track's length as minutes:seconds.
    #[prop(default)]
    pub durations: Prop<Vec<SharedString>>,
    /// The current track.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The current track plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The count over the list: `{n}` is the number of tracks.
    #[prop(default)]
    pub count: Prop<SharedString>,
    /// What screen readers add after the current track.
    #[prop(default)]
    pub current_label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PlaylistVariant>,
}

/// What a [`Playlist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaylistEvent {
    /// A track was chosen.
    #[args(index)]
    Select(u32),
}

/// Level bars beside the current track.
const BARS: usize = 3;

/// `m:ss` or `mm:ss` as seconds; anything else counts 0.
fn seconds(length: &str) -> f64 {
    let mut parts = length.split(':').rev();
    let s = parts.next().and_then(|p| p.trim().parse::<f64>().ok()).unwrap_or(0.0);
    let m = parts.next().and_then(|p| p.trim().parse::<f64>().ok()).unwrap_or(0.0);
    let h = parts.next().and_then(|p| p.trim().parse::<f64>().ok()).unwrap_or(0.0);
    h * 3600.0 + m * 60.0 + s
}

/// Rows a press or Enter chooses; the bars bounce only while the current track plays and motion is on.
#[component]
pub fn Playlist(props: PlaylistProps, cx: Scope<PlaylistEvent>) -> impl IntoElement {
    let chosen = signal(props.value.get_untracked());
    effect(move || chosen.set(props.value.get()));
    let blocks = move || props.variant.get() == PlaylistVariant::Blocks;
    let total = move || props.durations.with(|d| d.iter().map(|t| seconds(t)).sum::<f64>());
    let head = view()
        .flex_row()
        .justify_between()
        .items_end()
        .pb(space::S2)
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .child(typeset(text(move || SharedString::from(props.count.with(|c| c.replace("{n}", &props.tracks.with(Vec::len).to_string())))), text::LABEL).text_color(color::foreground))
        .child(typeset(text(move || SharedString::from(clock(total()))), text::LABEL).text_color(color::muted_foreground));
    let levels = move || {
        view().flex_row().items_end().gap(stroke::HAIRLINE).h(space::S3).children((0..BARS).map(|b| {
            let bounce = animated_value(0.5);
            effect(move || {
                if props.playing.get() && !reduce_motion() {
                    bounce.keyframes([Keyframe::new(0.3), Keyframe::new(1.0), Keyframe::new(0.5), Keyframe::new(0.3)], KeyframeTiming::new(motion::EMPHASIS + motion::FAST * b as f32).infinite());
                } else {
                    bounce.set(0.5);
                }
            });
            view().w(stroke::BORDER).h_full().bg(color::accent).origin_bottom().bind_transform(TransformKind::ScaleY, &bounce)
        }).collect::<Vec<_>>())
    };
    let rows = dynamic(move || {
        view().gap(move || if blocks() { space::S1 } else { space::S0 }).children((0..props.tracks.with(Vec::len)).map(move |i| {
            let here = move || chosen.get() as usize == i;
            let track = move || props.tracks.with(|t| t.get(i).cloned().unwrap_or_default());
            state_transition(nsh_base::button())
                .accessibility_label(move || Some(if here() { SharedString::from(format!("{}, {}", track(), props.current_label.get())) } else { track() }))
                .on_press(move || {
                    chosen.set(i as u32);
                    cx.emit(PlaylistEvent::Select(i as u32));
                })
                .min_h(touch_height(space::S7))
                .flex_row()
                .items_center()
                .gap(space::S3)
                .px(space::S2)
                .rounded(move || if blocks() { radius::MICRO } else { radius::NONE })
                .border(move || if blocks() { stroke::HAIRLINE } else { space::S0 })
                .border_b(stroke::HAIRLINE)
                .border_l(move || if here() { stroke::BORDER * 2.0 } else if blocks() { stroke::HAIRLINE } else { space::S0 })
                .border_color(move || if here() { color::accent() } else { color::border() })
                .bg(move || if here() { color::muted() } else { AdaptiveColor::TRANSPARENT })
                .hover(|s| s.bg(color::muted))
                .focus_visible(|s| s.border_color(color::ring))
                .child(view().w(space::S3).items_center().child(dynamic(move || if here() { levels().into_element() } else { view().size(space::S2).border(stroke::HAIRLINE).border_color(color::muted_foreground).into_element() })))
                .child(typeset(text(track()), text::LABEL).flex_1().number_of_lines(1).text_color(move || if here() { color::foreground() } else { color::card_foreground() }))
                .child(typeset(text(props.durations.with(|d| d.get(i).cloned().unwrap_or_default())), text::LABEL).text_color(color::muted_foreground))
        }).collect::<Vec<_>>())
    });
    view().accessible(true).role(AccessibilityRole::List).label(props.label).gap(space::S1).child(head).child(rows)
}
