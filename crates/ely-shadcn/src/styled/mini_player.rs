//! 0233 MiniPlayer: what is playing while the user is elsewhere in the app, with play, close and the way back to the full player.

use nsh_core::{TransformKind, element::{StyleRefinement, linked_signal}, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        image::{ImageVariant, image},
        look::{either, named, ringed, says},
        notification::Arrival,
        scrubber::within,
        text::typeset,
        toolbar::apart,
    },
    tokens::{color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`MiniPlayer`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MiniPlayerVariant {
    /// A bar across the foot of the app.
    #[default]
    Default,
    /// A card that floats in a corner, the picture over the buttons.
    Card,
}

/// The props of [`MiniPlayer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MiniPlayerProps {
    /// The picture: a URL, a file path or an `asset:/` URI.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// How far it has played, 0 to 1.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// It plays; the player keeps what was pressed until the app sets another.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// What screen readers call each button: play, pause, the picture and title, close.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MiniPlayerVariant>,
}

/// What a [`MiniPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MiniPlayerEvent {
    /// The play button asked to play (true) or to pause.
    #[args(playing)]
    Play(bool),
    /// The picture or the title was pressed: open the full player.
    Expand,
    /// The close button was pressed and the player has left; the app takes it away.
    Close,
}

/// The width of the card.
const WIDTH: f32 = 3.5 * space::S16.0;

/// It rises in from below and leaves by there; the line over it runs with `progress`.
#[component]
pub fn MiniPlayer(props: MiniPlayerProps, cx: Scope<MiniPlayerEvent>) -> impl IntoElement {
    let card = move || props.variant.get() == MiniPlayerVariant::Card;
    let playing = linked_signal(move || props.playing.get());
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let share = move || within(props.progress.get(), 0.0, 1.0, 0.0) as f32;
    let arrival = Arrival::new(true);
    let played = animated_value(untracked(share));
    effect(move || animate(&played, share(), motion::TICK, motion::LINEAR));
    let toggle = move || either(name(usize::from(playing.get())), || name(usize::from(!playing.get())));
    let picture = move || view().flex_shrink_0().rounded(radius::MD).overflow_hidden().child(image().src(props.src).ratio(1.0).variant(ImageVariant::Bleed)).w(move || if card() { Length::from(relative(1.0)) } else { Length::from(size::CONTROL_LARGE) });
    let title = move || when(move || props.title.with(|t| says(t)), move || typeset(text(props.title).number_of_lines(1), text::LABEL).style_when(move || !card(), |s| s.flex_1()).style_when(card, |s| s.px(space::S1)));
    let shape = move |s: StyleRefinement| {
        let s = s.min_h(touch_height(size::CONTROL_LARGE)).gap(space::S3).rounded(radius::MD);
        if card() { s } else { s.flex_1().flex_row().items_center() }
    };
    let opens = computed(move || says(&name(2)));
    let sound = dynamic(move || {
        if !opens.get() {
            return view().style_with(shape).child(picture()).child(title()).into_element();
        }
        let expand = nsh_base::button()
            .accessibility_label(move || Some(name(2)))
            .on_press(move || cx.emit(MiniPlayerEvent::Expand))
            .style_with(shape)
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .child(picture())
            .child(title());
        state_transition(expand).into_element()
    });
    let play = move || icon_button()
        .glyph(move || if playing.get() { IconGlyph::Pause } else { IconGlyph::Play })
        .label(Prop::bind(toggle))
        .variant(IconButtonVariant::Primary)
        .on_press(move || {
            let next = !playing.get_untracked();
            playing.set(next);
            cx.emit(MiniPlayerEvent::Play(next));
        });
    let close = move || icon_button()
        .glyph(IconGlyph::Close)
        .label(Prop::bind(move || name(3)))
        .variant(IconButtonVariant::Ghost)
        .on_press(move || arrival.leave(move || cx.emit(MiniPlayerEvent::Close)));
    let line = view()
        .absolute()
        .top(space::S0)
        .left(space::S0)
        .right(space::S0)
        .h(stroke::LINE)
        .bg(color::muted)
        .child(view().size_full().origin_left().bg(color::primary).bind_transform(TransformKind::ScaleX, &played));
    let surface = view()
        .relative()
        .overflow_hidden()
        .gap(space::S2)
        .p(space::S2)
        .pt(space::S2 + stroke::LINE)
        .border_color(color::border)
        .bg(color::popover)
        .text_color(color::popover_foreground)
        .style_when(card, |s| s.w(px(WIDTH)).rounded(radius::XL).border(stroke::BORDER).shadow(shadow::LG))
        .style_when(move || !card(), |s| s.w_full().flex_row().items_center().border_t(stroke::BORDER))
        .child(line)
        .child(sound)
        .child(view().flex_row().gap(apart(size::CONTROL)).style_when(card, |s| s.justify_between()).child(named(toggle, play)).child(named(move || name(3), close)));
    arrival.bind(surface, space::S0, space::S8)
}
