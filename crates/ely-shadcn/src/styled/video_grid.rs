//! 0281 VideoGrid: the people in a call as tiles, the one who speaks marked, one of them pinned large on request.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, IconGlyph, Size, icon,
    motion::animate,
    styled::{
        avatar::avatar,
        icon_button::icon_button,
        look::{named, says},
        message_bubble::joined,
        text::{fill, typeset},
    },
    tokens::{TypeStyle, color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`VideoGrid`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum VideoGridVariant {
    /// Tiles of one size, two in a row on phones and three on desktops, a pinned one first.
    #[default]
    Default,
    /// The pinned one, or who speaks, large, with the others in a row under it that scrolls where it is short of room.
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
    /// Each person's video, a stream or a file; empty shows their avatar.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// The indexes of those who are muted.
    #[prop(default)]
    pub muted: Prop<Vec<u32>>,
    /// The index of who speaks now.
    #[prop(default)]
    pub speaker: Prop<u32>,
    /// The words: muted (`{name}`), speaking (`{name}`), pin and unpin, which come before a name and leave out the button when empty, and how many more there are (`{n}`).
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// How many tiles show before the number of the others.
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

/// The width of a tile over its height.
const RATIO: f32 = 16.0 / 9.0;

/// The least width of a tile under the large one: a name, a face and a button side by side.
const SMALL: Points = Points(space::S16.0 * 2.5);

/// How small a tile is as it comes in.
const AWAY: f32 = 0.96;

/// The words on a tile, on a veil that keeps them clear of the video.
fn tag(words: impl Fn() -> SharedString + Copy + 'static) -> View {
    view()
        .flex_row()
        .items_center()
        .gap(space::S1)
        .max_w(relative(1.0))
        .px(space::S2)
        .py(space::S0_5)
        .rounded(radius::SM)
        .bg(|| color::background().opacity(opacity::QUIET))
        .text_color(color::foreground)
        .child(named(words, move || typeset(text(words).number_of_lines(1), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }).flex_shrink(1.0)))
}

/// Who speaks has a ring around their tile and a sign beside their name.
#[component]
pub fn VideoGrid(props: VideoGridProps, cx: Scope<VideoGridEvent>) -> impl IntoElement {
    let spotlight = move || props.variant.get() == VideoGridVariant::Spotlight;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let pinned = signal(None::<usize>);
    let name = move |i: usize| props.names.with(|n| n.get(i).cloned().unwrap_or_default());
    let source = move |i: usize| props.sources.with(|s| s.get(i).cloned().unwrap_or_default());
    let muted = move |i: usize| props.muted.with(|m| m.contains(&(i as u32)));
    let order = move || {
        // Someone with a video but no name is still in the call.
        let mut all = (0..props.names.with(Vec::len).max(props.sources.with(Vec::len))).filter(|i| says(&name(*i)) || says(&source(*i))).collect::<Vec<_>>();
        if let Some(p) = pinned.get().filter(|p| all.contains(p)) {
            all.retain(|&i| i != p);
            all.insert(0, p);
        }
        all
    };
    let tile = move |i: usize, large: bool| {
        let speaks = move || props.speaker.get() as usize == i;
        let held = move || pinned.get() == Some(i);
        let enter = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        animate(&enter, 1.0, motion::BASE, motion::OUT);
        let said = move || {
            let of = |at: usize| fill(&word(at), &[("name", &name(i))]);
            let mut parts = vec![name(i)];
            parts.extend(speaks().then(|| of(1)));
            parts.extend(muted(i).then(|| of(0)));
            joined(&parts, ", ")
        };
        // Without the word for letting go it keeps the one for pinning: what was pinned can be let go again.
        let act = move || word(if held() && says(&word(3)) { 3 } else { 2 });
        let pin = move || {
            let label = move || joined(&[act(), name(i)], " ");
            view().absolute().top(space::S2).right(space::S2).rounded(radius::MD).bg(|| color::background().opacity(opacity::QUIET)).child(
                icon_button()
                    .glyph(move || if held() { IconGlyph::Close } else { IconGlyph::Pin })
                    .label(label)
                    .variant(IconButtonVariant::Ghost)
                    .size(Size::Small)
                    .on_press(move || {
                        let on = pinned.get_untracked() != Some(i);
                        pinned.set(on.then_some(i));
                        cx.emit(VideoGridEvent::Pin(i as u32, on));
                    }),
            )
        };
        let sign = move |glyph: IconGlyph| icon().glyph(glyph).size(Size::Small);
        view()
            .accessible(true)
            .label(said)
            .relative()
            .w_full()
            .aspect_ratio(RATIO)
            .rounded(radius::XL)
            .bg(color::muted)
            .overflow_hidden()
            .items_center()
            .justify_center()
            .bind_opacity(&enter)
            .bind_transform(TransformKind::Scale, &enter.interpolate(&[0.0, 1.0], &[AWAY, 1.0]))
            .child(dynamic(move || {
                if !says(&source(i)) {
                    view().rounded(radius::FULL).ring(stroke::RING).ring_color(color::background).child(avatar().name(move || name(i)).size(if large { Size::Large } else { Size::Default })).into_element()
                } else {
                    video(move || source(i).to_string()).absolute().inset(space::S0).muted(true).repeat(true).into_element()
                }
            }))
            .child(when(speaks, || view().absolute().inset(space::S0).rounded(radius::XL).border(stroke::LINE).border_color(color::primary)))
            .child(
                view().absolute().left(space::S2).right(space::S2).bottom(space::S2).flex_row().style_when(move || !says(&name(i)) && !speaks() && !muted(i), |s| s.hidden()).child(
                    tag(move || name(i)).child(when(move || muted(i), move || sign(IconGlyph::MicOff))).child(when(move || speaks() && !muted(i), move || sign(IconGlyph::Activity))),
                ),
            )
            .child(named(act, pin))
    };
    let others = move |hidden: usize| {
        view()
            .w_full()
            .aspect_ratio(RATIO)
            .items_center()
            .justify_center()
            .rounded(radius::XL)
            .bg(color::muted)
            .child(typeset(text(move || if says(&word(4)) { fill(&word(4), &[("n", &hidden.to_string())]) } else { hidden.to_string().into() }).number_of_lines(1), text::TITLE).text_color(color::muted_foreground))
    };
    view().accessible(true).role(AccessibilityRole::Group).label(props.label).w_full().child(dynamic(move || {
        let all = order();
        let max = (props.max.get() as usize).max(1);
        if all.is_empty() {
            return view().into_element();
        }
        if spotlight() {
            let lead = pinned.get().into_iter().chain([props.speaker.get() as usize]).find(|i| all.contains(i)).unwrap_or(all[0]);
            let rest = all.into_iter().filter(|&i| i != lead).collect::<Vec<_>>();
            let hidden = rest.len().saturating_sub(max - 1);
            let row = view()
                .flex_row()
                .min_w(relative(1.0))
                .gap(space::S2)
                .children(rest.into_iter().take(max - 1).map(|i| view().flex_1().min_w(SMALL).child(tile(i, false))).collect::<Vec<_>>())
                .child((hidden > 0).then(|| view().flex_1().min_w(SMALL).child(others(hidden))));
            view().gap(space::S2).child(tile(lead, true)).child(scroll().horizontal().child(row)).into_element()
        } else {
            let hidden = all.len().saturating_sub(max);
            let share = relative(1.0 / if is_desktop() { 3.0 } else { 2.0 });
            view()
                .flex_row()
                .flex_wrap()
                .m(-space::S1)
                .children(all.into_iter().take(max).map(|i| view().basis(share).p(space::S1).child(tile(i, false))).collect::<Vec<_>>())
                .child((hidden > 0).then(|| view().basis(share).p(space::S1).child(others(hidden))))
                .into_element()
        }
    }))
}