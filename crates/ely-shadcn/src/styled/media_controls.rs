//! 0243 MediaControls: play, skips, a timeline and settings, in one row where there is room and in two where there is not.

use nsh_core::{TransformKind, element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::{touch_min, touch_slop},
    motion::spring,
    styled::{
        button::{ButtonVariant, face, height},
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        scrubber::{placed, scrubber},
        look::{either, named},
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`MediaControls`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum MediaControlsVariant {
    /// On the surface they stand on.
    #[default]
    Default,
    /// On a surface of their own that floats over a picture.
    Float,
}

/// The props of [`MediaControls`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MediaControlsProps {
    /// What screen readers call the controls as a group.
    pub label: Prop<SharedString>,
    /// It plays; the controls keep what was pressed until the app sets another.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The position, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// The length, in seconds.
    #[prop(default)]
    pub duration: Prop<f64>,
    /// How far it has loaded, in seconds.
    #[prop(default)]
    pub buffered: Prop<f64>,
    /// What screen readers call each part: play, pause, skip back, skip ahead, settings, the timeline.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<MediaControlsVariant>,
}

/// What a [`MediaControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaControlsEvent {
    /// The play button asked to play (true) or to pause.
    #[args(playing)]
    Play(bool),
    /// The timeline or a skip button asked for another position, in seconds.
    #[args(value)]
    Seek(f64),
    /// The settings button was pressed.
    Settings,
}

/// The seconds a skip button moves.
const SKIP: f64 = 10.0;

/// Under this width the timeline stands over the buttons.
pub(crate) const NARROW: f32 = space::S16.0 * 7.0;

/// How small the play glyph is as it changes.
const AWAY: f32 = 0.6;

/// A round button in the primary color that plays and pauses, named `name`; its glyph springs as it changes.
pub(crate) fn play_button(playing: impl Fn() -> bool + Copy + 'static, name: impl Fn() -> SharedString + 'static, press: impl Fn() + 'static) -> nsh_base::ButtonElement {
    let pop = animated_value(1.0);
    let side = size::CONTROL_LARGE;
    let button = nsh_base::button()
        .accessibility_label(move || Some(name()))
        .hit_slop(touch_slop(nsh_core::Size::new(side, side)))
        .on_press(move || {
            pop.set(AWAY);
            spring(&pop, 1.0, motion::SNAP);
            press();
        })
        .items_center()
        .justify_center()
        .size(side);
    face(button, || ButtonVariant::Default)
        .rounded(|| radius::FULL)
        .child(view().bind_transform(TransformKind::Scale, &pop).child(icon().glyph(move || if playing() { IconGlyph::Pause } else { IconGlyph::Play }).size(Size::Small)))
}

/// The arrow keys on the timeline step a second, the skip buttons ten.
#[component]
pub fn MediaControls(props: MediaControlsProps, cx: Scope<MediaControlsEvent>) -> impl IntoElement {
    let playing = linked_signal(move || props.playing.get());
    let at = linked_signal(move || props.at.get());
    let narrow = signal(!is_desktop());
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    // Without the word for one state it keeps the one for the other: what plays can be paused.
    let toggle = move || either(name(usize::from(playing.get())), || name(usize::from(!playing.get())));
    let seek = move |to: f64| {
        let to = placed(to, props.duration.get_untracked());
        at.set(to);
        cx.emit(MediaControlsEvent::Seek(to));
    };
    let play = move || {
        play_button(move || playing.get(), toggle, move || {
            let next = !playing.get_untracked();
            playing.set(next);
            cx.emit(MediaControlsEvent::Play(next));
        })
    };
    let skip = move |back: bool| {
        let figure = typeset(text(format!("{SKIP:.0}")), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }).tabular_nums();
        let glyph = icon().glyph(if back { IconGlyph::TurnBack } else { IconGlyph::Turn }).size(Size::Small);
        let side = height(Size::Default);
        let button = nsh_base::button()
            .accessibility_label(move || Some(name(if back { 2 } else { 3 })))
            .hit_slop(touch_slop(nsh_core::Size::new(size::TOUCH_MIN, side)))
            .min_w(touch_min())
            .on_press(move || seek(placed(at.get_untracked(), props.duration.get_untracked()) + if back { -SKIP } else { SKIP }))
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S1)
            .h(side)
            .px(space::S2);
        let button = face(button, || ButtonVariant::Ghost);
        if back { button.child(glyph).child(figure) } else { button.child(figure).child(glyph) }
    };
    let settings = move || icon_button().glyph(IconGlyph::Settings).label(Prop::bind(move || name(4))).variant(IconButtonVariant::Ghost).on_press(move || cx.emit(MediaControlsEvent::Settings));
    let timeline = move || scrubber().label(Prop::bind(move || either(name(5), || props.label.get()))).value(Prop::bind(move || at.get())).duration(props.duration).buffered(props.buffered).on_seek(move |to: &f64| seek(*to));
    let buttons = move || view().flex_row().items_center().gap(space::S2).child(named(move || name(2), move || skip(true))).child(named(toggle, play)).child(named(move || name(3), move || skip(false)));
    let float = move || props.variant.get() == MediaControlsVariant::Float;
    view()
        .role(AccessibilityRole::Toolbar)
        .label(props.label)
        .w_full()
        .on_layout(move |frame: &Bounds<Points>| narrow.set(frame.size.width.0 < NARROW))
        .text_color(color::foreground)
        .style_when(float, |s| s.px(space::S3).py(space::S2).rounded(radius::LG).border(stroke::BORDER).border_color(color::border).bg(color::popover).shadow(shadow::LG))
        .child(dynamic(move || {
            if narrow.get() {
                // The buttons stay in the middle whatever the settings take.
                let foot = view().flex_row().items_center().child(view().flex_1()).child(buttons()).child(view().flex_1().min_w((touch_min() + height(Size::Default)) / 2.0).items_end().child(named(move || name(4), settings)));
                view().gap(space::S1).child(timeline()).child(foot)
            } else {
                view().flex_row().items_center().gap(space::S3).child(buttons()).child(view().flex_1().child(timeline())).child(named(move || name(4), settings))
            }
        }))
}
