//! 0281 VideoGrid: the people in a call as tiles, the speaker framed in vermilion, one tile pinned large on request (reference image 5 monitor wall, image 6 operator tags).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, IconGlyph, Size, icon,
    motion::animate,
    styled::{
        avatar::{AvatarVariant, avatar},
        icon_button::icon_button,
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`VideoGrid`]; `grid` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VideoGridVariant {
    /// Equal tiles, two a row on phones and three on desktops; a pinned tile goes first.
    #[default]
    Grid,
    /// The pinned tile, or the speaker, large, the rest in a strip under it.
    Spotlight,
}

/// The props of [`VideoGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct VideoGridProps {
    /// What screen readers call the grid.
    pub label: Prop<SharedString>,
    /// The people's names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each person's video stream or file; empty shows their avatar.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The indexes of the muted people.
    #[prop(default)]
    pub muted: Prop<Vec<u32>>,
    /// The index of the person speaking now.
    #[prop(default)]
    pub speaker: Prop<u32>,
    /// The words: muted (`{name}`), speaking (`{name}`), pin and unpin (before the name), the count tile (`{n}`).
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// How many tiles show before the count tile.
    #[prop(default = 6)]
    pub max: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<VideoGridVariant>,
}

/// What a [`VideoGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VideoGridEvent {
    /// A tile was pinned (`true`) or let go (`false`): its index in `names`.
    #[args(index, on)]
    Pin(u32, bool),
}

/// Tile width over height.
const RATIO: f32 = 16.0 / 9.0;

/// A video grid: the speaker's frame breathes vermilion while they talk, a pinned tile carries a vermilion pin tab, and the count tile stacks the rest behind its number.
#[component]
pub fn VideoGrid(props: VideoGridProps, cx: Scope<VideoGridEvent>) -> impl IntoElement {
    let spotlight = move || props.variant.get() == VideoGridVariant::Spotlight;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let pinned = signal(None::<usize>);
    let name = move |i: usize| props.names.with(|n| n.get(i).cloned().unwrap_or_default());
    let source = move |i: usize| props.sources.with(|s| s.get(i).cloned().unwrap_or_default());
    let muted = move |i: usize| props.muted.with(|m| m.contains(&(i as u32)));
    let breath = animated_value(1.0);
    if !reduce_motion() {
        breath.keyframes([Keyframe::new(1.0), Keyframe::new(0.4), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
    }
    let order = move || {
        let mut all = (0..props.names.with(Vec::len)).collect::<Vec<_>>();
        if let Some(p) = pinned.get() {
            all.retain(|&i| i != p);
            all.insert(0, p);
        }
        all
    };
    let tile = move |i: usize, large: bool| {
        let talking = move || props.speaker.get() as usize == i;
        let enter = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        animate(&enter, 1.0, motion::BASE, motion::OUT);
        let said = move || {
            let mut parts = vec![name(i).to_string()];
            if talking() {
                parts.push(word(1).replace("{name}", &name(i)));
            }
            if muted(i) {
                parts.push(word(0).replace("{name}", &name(i)));
            }
            parts.join(", ")
        };
        view()
            .accessible(true)
            .label(said)
            .relative()
            .w_full()
            .aspect_ratio(RATIO)
            .rounded(radius::MICRO)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .bg(color::inverse)
            .overflow_hidden()
            .items_center()
            .justify_center()
            .bind_opacity(&enter)
            .bind_transform(TransformKind::Scale, &enter.interpolate(&[0.0, 1.0], &[0.96, 1.0]))
            .child(dynamic(move || {
                if source(i).is_empty() {
                    avatar().name(move || name(i)).variant(AvatarVariant::Ink).size(if large { Size::Large } else { Size::Default }).into_element()
                } else {
                    video(move || source(i).to_string()).absolute().inset(space::S0).muted(true).repeat(true).into_element()
                }
            }))
            .child(when(talking, move || view().absolute().inset(space::S0).border(stroke::BORDER * 2.0).border_color(color::accent).rounded(radius::MICRO).bind_opacity(&breath)))
            .child(
                view()
                    .absolute()
                    .left(space::S2)
                    .bottom(space::S2)
                    .flex_row()
                    .items_center()
                    .gap(space::S1)
                    .px(space::S1)
                    .bg(color::inverse)
                    .text_color(color::inverse_foreground)
                    .child(when(move || muted(i), || icon().glyph(IconGlyph::MicOff).size(Size::Small)))
                    .child(typeset(text(move || name(i)), text::MICRO).uppercase().number_of_lines(1).text_color(color::inverse_foreground)),
            )
            .child(when(move || pinned.get() == Some(i), move || view().absolute().top(space::S0).left(space::S2).w(space::S2).h(space::S4).bg(color::accent)))
            .child(
                view().absolute().top(space::S2).right(space::S2).rounded(radius::KEY).bg(color::inverse).text_color(color::inverse_foreground).child(
                    icon_button()
                        .glyph(IconGlyph::Pin)
                        .label(Prop::bind(move || SharedString::from(format!("{} {}", if pinned.get() == Some(i) { word(3) } else { word(2) }, name(i)))))
                        .variant(IconButtonVariant::Quiet)
                        .size(Size::Small)
                        .on_press(move || {
                            let on = pinned.get_untracked() != Some(i);
                            pinned.set(on.then_some(i));
                            cx.emit(VideoGridEvent::Pin(i as u32, on));
                        }),
                ),
            )
    };
    let rest = move |hidden: usize| {
        view()
            .relative()
            .w_full()
            .aspect_ratio(RATIO)
            .items_center()
            .justify_center()
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(color::muted)
            .child(view().absolute().inset(space::S0).m(space::S1).border(stroke::HAIRLINE).border_color(color::border).rounded(radius::MICRO))
            .child(typeset(text(SharedString::from(word(4).replace("{n}", &hidden.to_string()))), text::TITLE).text_color(color::foreground))
    };
    view().accessible(true).role(AccessibilityRole::Group).label(props.label).w_full().child(dynamic(move || {
        let all = order();
        let max = (props.max.get() as usize).max(1);
        if spotlight() {
            let lead = pinned.get().unwrap_or(props.speaker.get() as usize).min(all.len().saturating_sub(1));
            let others = all.into_iter().filter(|&i| i != lead).collect::<Vec<_>>();
            let hidden = others.len().saturating_sub(max - 1);
            view()
                .gap(space::S2)
                .child(tile(lead, true))
                .child(
                    view()
                        .flex_row()
                        .gap(space::S2)
                        .children(others.into_iter().take(max - 1).map(|i| view().flex_1().child(tile(i, false))).collect::<Vec<_>>())
                        .child(when(move || hidden > 0, move || view().flex_1().child(rest(hidden)))),
                )
                .into_element()
        } else {
            let hidden = all.len().saturating_sub(max);
            let share = relative(1.0 / if is_desktop() { 3.0 } else { 2.0 });
            view()
                .flex_row()
                .flex_wrap()
                .m(-space::S1)
                .children(all.into_iter().take(max).map(|i| view().basis(share).p(space::S1).child(tile(i, false))).collect::<Vec<_>>())
                .child(when(move || hidden > 0, move || view().basis(share).p(space::S1).child(rest(hidden))))
                .into_element()
        }
    }))
}
