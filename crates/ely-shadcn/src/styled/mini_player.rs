//! 0233 MiniPlayer: a docked player that rises in from below; the art and title expand it, a vermilion hairline runs with the playhead, the close key drops it out (reference image 4 transport keys, image 7 chart panel tags).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        image::{ImageVariant, image},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`MiniPlayer`]; `bar` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MiniPlayerVariant {
    /// A full-width bar along the bottom.
    #[default]
    Bar,
    /// A floating card, the art over the keys.
    Card,
}

/// The props of [`MiniPlayer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MiniPlayerProps {
    /// The art: a URL, a file path or an `asset:/` URI.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The track's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// How far it has played, 0 to 1.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// It plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// What screen readers say: play, pause, expand, close.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MiniPlayerVariant>,
}

/// What a [`MiniPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MiniPlayerEvent {
    /// The play key: play (true) or pause.
    #[args(playing)]
    Play(bool),
    /// The art or the title: open the full player.
    Expand,
    /// The close key, once it has dropped out.
    Close,
}

/// Rises in over `BASE`; the close key drops it out over `FAST` before it reports.
#[component]
pub fn MiniPlayer(props: MiniPlayerProps, cx: Scope<MiniPlayerEvent>) -> impl IntoElement {
    let playing = signal(props.playing.get_untracked());
    effect(move || playing.set(props.playing.get()));
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let card = move || props.variant.get() == MiniPlayerVariant::Card;
    let shown = animated_value(0.0);
    animate(&shown, 1.0, motion::BASE, motion::OUT);
    let played = animated_value(0.0);
    effect(move || animate(&played, props.progress.get().clamp(0.0, 1.0) as f32, motion::TICK, motion::LINEAR));
    let expand = state_transition(nsh_base::button())
        .accessibility_label(move || Some(name(2)))
        .on_press(move || cx.emit(MiniPlayerEvent::Expand))
        .flex_1()
        .min_h(touch_height(space::S7))
        .gap(space::S2)
        .items_center()
        .style_when(move || !card(), |s| s.flex_row())
        .hover(|s| s.text_color(color::accent))
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(
            view()
                .w(move || if card() { space::S9 * 3.0 } else { space::S7 })
                .rounded(radius::KEY)
                .overflow_hidden()
                .child(image().src(props.src).ratio(1.0).variant(ImageVariant::Bleed)),
        )
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(view().size(space::S1).rounded(radius::PILL).bg(move || if playing.get() { color::accent() } else { color::led_off() }))
                .child(typeset(text(props.title), text::LABEL).number_of_lines(1).flex_1()),
        );
    let play = icon_button()
        .glyph(move || if playing.get() { IconGlyph::Pause } else { IconGlyph::Play })
        .label(Prop::bind(move || name(if playing.get() { 1 } else { 0 })))
        .variant(IconButtonVariant::Primary)
        .on_press(move || {
            let next = !playing.get_untracked();
            playing.set(next);
            cx.emit(MiniPlayerEvent::Play(next));
        });
    let close = icon_button().glyph(IconGlyph::Close).label(Prop::bind(move || name(3))).variant(IconButtonVariant::Quiet).on_press(move || {
        animate(&shown, 0.0, motion::FAST, motion::IN);
        set_timeout(std::time::Duration::from_millis(if reduce_motion() { 0 } else { motion::FAST as u64 }), move || cx.emit(MiniPlayerEvent::Close));
    });
    view()
        .relative()
        .style_when(card, |s| s.w(space::S9 * 3.0 + space::S4))
        .style_when(move || !card(), |s| s.w_full())
        .p(space::S2)
        .gap(space::S2)
        .rounded(move || if card() { radius::STANDARD } else { radius::NONE })
        .border(move || if card() { stroke::BORDER } else { space::S0 })
        .border_t(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .bind_opacity(&shown)
        .bind_transform(TransformKind::TranslateY, &shown.interpolate(&[0.0, 1.0], &[space::S6.0, 0.0]))
        .child(view().absolute().left(space::S0).right(space::S0).top(space::S0).h(stroke::BORDER).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &played))
        .child(view().style_when(move || !card(), |s| s.flex_row()).items_center().gap(space::S2).child(expand).child(view().flex_row().gap(space::S1).child(play).child(close)))
}
