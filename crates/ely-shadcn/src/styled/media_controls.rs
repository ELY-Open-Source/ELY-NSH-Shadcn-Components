//! 0243 MediaControls: the transport strip; skip back, a play key whose glyph pops as it flips, skip ahead, the scrubber and settings, in one row on desktop and two rows on phones (reference image 4 transport keys, image 2 key rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    styled::{
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        scrubber::scrubber,
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`MediaControls`]; `bar` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MediaControlsVariant {
    /// Flat, under a hairline.
    #[default]
    Bar,
    /// A bordered plate that floats over a picture.
    Float,
}

/// The props of [`MediaControls`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MediaControlsProps {
    /// What screen readers call the toolbar.
    pub label: Prop<SharedString>,
    /// It plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The length, in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// How far it has loaded, in seconds.
    #[prop(default)]
    pub buffered: Prop<f64>,
    /// What screen readers call the keys: play, pause, skip back, skip ahead, settings, the rail.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MediaControlsVariant>,
}

/// What a [`MediaControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaControlsEvent {
    /// The play key: play (true) or pause.
    #[args(playing)]
    Play(bool),
    /// The rail or a skip key: the seconds asked for.
    #[args(value)]
    Seek(f64),
    /// The settings key.
    Settings,
}

/// Seconds a skip key moves.
const SKIP: f64 = 10.0;

/// Keys and the rail; the play key keeps its own state until `playing` changes.
#[component]
pub fn MediaControls(props: MediaControlsProps, cx: Scope<MediaControlsEvent>) -> impl IntoElement {
    let playing = signal(props.playing.get_untracked());
    effect(move || playing.set(props.playing.get()));
    let at = signal(props.at.get_untracked());
    effect(move || at.set(props.at.get()));
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let seek = move |to: f64| {
        let to = to.clamp(0.0, props.duration.get_untracked().max(0.0));
        at.set(to);
        cx.emit(MediaControlsEvent::Seek(to));
    };
    let pop = animated_value(1.0);
    let play = nsh_base::button()
        .accessibility_label(move || Some(name(if playing.get() { 1 } else { 0 })))
        .on_press(move || {
            let next = !playing.get_untracked();
            playing.set(next);
            if !reduce_motion() {
                pop.keyframes([Keyframe::new(0.6), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
            cx.emit(MediaControlsEvent::Play(next));
        })
        .size(space::S8)
        .items_center()
        .justify_center()
        .rounded(radius::PILL)
        .bg(color::foreground)
        .text_color(color::background)
        .hover(|s| s.bg(color::accent).text_color(color::accent_foreground))
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(move || if playing.get() { IconGlyph::Pause } else { IconGlyph::Play }).size(Size::Large)));
    let skip = move |back: bool| {
        view()
            .relative()
            .items_center()
            .justify_center()
            .child(
                icon_button()
                    .glyph(if back { IconGlyph::TurnBack } else { IconGlyph::Turn })
                    .label(Prop::bind(move || name(if back { 2 } else { 3 })))
                    .variant(IconButtonVariant::Quiet)
                    .size(Size::Large)
                    .on_press(move || seek(at.get_untracked() + if back { -SKIP } else { SKIP })),
            )
            .child(typeset(text(format!("{SKIP:.0}")), text::MICRO).absolute().pointer_events(nsh_core::PointerEvents::None).text_color(color::muted_foreground))
    };
    let settings = icon_button().glyph(IconGlyph::Settings).label(Prop::bind(move || name(4))).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(MediaControlsEvent::Settings));
    let rail = scrubber()
        .label(Prop::bind(move || name(5)))
        .value(at)
        .duration(props.duration)
        .buffered(props.buffered)
        .on_seek(move |to: &f64| seek(*to));
    let keys = view().flex_row().items_center().gap(space::S2).child(skip(true)).child(play).child(skip(false));
    let float = move || props.variant.get() == MediaControlsVariant::Float;
    let strip = if is_desktop() {
        view().flex_row().items_center().gap(space::S4).child(keys).child(view().flex_1().child(rail)).child(settings)
    } else {
        view().gap(space::S2).child(rail).child(view().flex_row().items_center().justify_center().relative().child(keys).child(view().absolute().right(space::S0).child(settings)))
    };
    strip
        .accessible(true)
        .role(AccessibilityRole::Toolbar)
        .label(props.label)
        .w_full()
        .p(move || if float() { space::S3 } else { space::S2 })
        .rounded(move || if float() { radius::STANDARD } else { radius::NONE })
        .bg(move || if float() { color::card() } else { AdaptiveColor::TRANSPARENT })
        .border(move || if float() { stroke::BORDER } else { space::S0 })
        .border_t(move || if float() { stroke::BORDER } else { stroke::HAIRLINE })
        .border_color(move || if float() { color::foreground() } else { color::border() })
}
