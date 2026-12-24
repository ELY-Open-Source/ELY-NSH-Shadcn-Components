//! 0342 SongArranger: the sections of a song as blocks on the lanes of its tracks; a dragged block snaps to the nearest bar.

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        chart_legend::series_color,
        form::frame,
        look::{either, named, ringed, says},
        text::{fill, measure, typeset},
    },
    tokens::{TypeStyle, color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`SongArranger`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SongArrangerVariant {
    /// In a card.
    #[default]
    Default,
    /// No card around it.
    Plain,
}

/// The props of [`SongArranger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SongArrangerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The section names; a block's color follows its section.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// The track names, top to bottom.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The blocks as flat quads: section, track, first bar from 0, length in bars.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The length readout with `{bars}`, and what screen readers say for a block, with `{section}`, `{track}` and `{bar}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether it plays.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SongArrangerVariant>,
    /// The height of a lane: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`SongArranger`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SongArrangerEvent {
    /// A block was selected.
    #[args(index)]
    Select(u32),
    /// A block moved to a new first bar.
    #[args(index, bar)]
    Move(u32, u32),
}

/// The tempo the song plays at; a bar is four beats.
const PLAY_BPM: f32 = 120.0;

/// The width of the track names.
const NAMES: Points = px(space::S16.0 + space::S2.0);

/// The room beside the lanes for the head of the line that plays.
const RIM: Points = space::S1;

/// The least bars from one number to the next, and the room a number takes.
const EVERY: u32 = 4;
const NUMBER: f32 = space::S8.0;

/// The most bars of a song; what starts later is left out.
const LONGEST: u32 = 1024;

/// The type of a block's name.
const NAME: TypeStyle = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };

/// The room beside a block's name: its bar and its padding.
const CHROME: f32 = stroke::RING.0 + space::S1_5.0 * 2.0;

/// A press selects a block and a drag moves it; where fingers need more room than there is the lanes scroll, and a block is pulled up to drag it. With the focus on one, Left and Right move it by a bar.
#[component]
pub fn SongArranger(props: SongArrangerProps, cx: Scope<SongArrangerEvent>) -> impl IntoElement {
    let lane = move || {
        touch_height(match props.size.get() {
            Size::Small => space::S8,
            Size::Default => space::S10,
            Size::Large => space::S12,
        })
        .0
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let track_name = move |t: u32| props.tracks.with(|n| n.get(t as usize).filter(|w| says(w)).cloned().unwrap_or_default());
    let blocks = signal(Vec::<(u32, u32, u32, u32)>::new());
    effect(move || blocks.set(props.values.with(|v| v.chunks_exact(4).map(|q| (q[0], q[1], q[2], q[3].min(LONGEST.saturating_sub(q[2])).max(1))).collect())));
    let rows = move || props.tracks.with(Vec::len) as u32;
    let bars = move || blocks.with(|b| b.iter().filter(|q| q.1 < rows() && q.2 < LONGEST).map(|&(_, _, s, l)| s + l).max().unwrap_or(0)).max(16).next_multiple_of(EVERY);
    let shown = move |b: &(u32, u32, u32, u32)| b.1 < rows() && b.2 < LONGEST;
    let (seen, chosen) = (signal(0.0f32), signal(None::<usize>));
    // On a touch screen the shortest block is as wide as a finger, and what outruns the lanes scrolls.
    let unit = computed(move || {
        let shortest = blocks.with(|all| all.iter().filter(|b| shown(b)).map(|b| b.3).min().unwrap_or(bars()));
        let least = if is_desktop() { 0.0 } else { (size::TOUCH_MIN + stroke::LINE).0 / shortest as f32 };
        (seen.get() / bars() as f32).max(least)
    });
    let unit = move || unit.get();
    let wide = move || unit() * bars() as f32;
    let scrolls = computed(move || !is_desktop() && seen.get() > 0.0 && wide() > seen.get().ceil());
    // Twice as many bars apart until the numbers have room.
    let every = move || std::iter::successors(Some(EVERY), |e| Some(e * 2)).find(|&e| e as f32 * unit() >= NUMBER || e >= bars()).expect("the steps grow past any song");
    let shift = move |i: usize, by: i32| {
        let total = bars() as i32;
        // The focus outlives a block whose track is gone.
        let Some((_, _, s, l)) = blocks.with_untracked(|b| b.get(i).copied()).filter(|b| untracked(|| shown(b))) else {
            return;
        };
        let to = (s as i32).saturating_add(by).clamp(0, total - l as i32) as u32;
        if to == s {
            return;
        }
        blocks.update(|b| b[i].2 = to);
        cx.emit(SongArrangerEvent::Move(i as u32, to));
    };
    let focus = signal(None::<usize>);
    effect(move || {
        let Some(i) = focus.get() else {
            return;
        };
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys, move |_| shift(i, 1));
        on_key_with("left", keys, move |_| shift(i, -1));
    });
    let head = animated_value(0.0);
    effect(move || {
        let (w, n) = (wide(), bars());
        if props.playing.get() && !reduce_motion() {
            head.keyframes([Keyframe::new(0.0), Keyframe::new(w)], KeyframeTiming::new(n as f32 * 4.0 * 60000.0 / PLAY_BPM).easing(motion::LINEAR).infinite());
        } else {
            head.stop();
            animate(&head, 0.0, motion::SLOW, motion::OUT);
        }
    });
    let number = move |bar: u32| typeset(text((bar + 1).to_string()), text::CAPTION).w(px(every().min(bars() - bar) as f32 * unit())).tabular_nums().text_color(color::muted_foreground);
    let ruler = dynamic(move || view().flex_row().children((0..bars()).step_by(every() as usize).map(number)));
    // Views, as a canvas has no room for the longest song.
    let lines = dynamic(move || {
        let (n, h, u) = (bars(), lane(), unit());
        let line = || view().absolute().bg(color::border);
        view()
            .absolute()
            .inset(space::S0)
            .pointer_events(PointerEvents::None)
            .children((every()..n).step_by(every() as usize).map(move |k| line().top(space::S0).bottom(space::S0).left(px(k as f32 * u)).w(stroke::BORDER)))
            .children((1..rows()).map(move |t| line().left(space::S0).right(space::S0).top(px(t as f32 * h)).h(stroke::BORDER)))
            .into_element()
    });
    let block = move |i: usize, (section, track, start, len): (u32, u32, u32, u32)| {
        let (u, h) = (unit(), lane());
        let drag = animated_value(0.0);
        let tint = move || series_color(section as usize);
        let name = move || props.sections.with(|s| s.get(section as usize).filter(|w| says(w)).cloned().unwrap_or_default());
        let picked = move || chosen.get() == Some(i);
        let long = px((len as f32 * u - stroke::LINE.0).max(stroke::LINE.0));
        let fits = move || !name().is_empty() && measure(&name(), NAME) <= long.0 - CHROME;
        let words = typeset(text(name).whitespace_nowrap(), NAME).text_color(color::foreground).style_when(move || !fits(), |s| s.hidden());
        let fill_of = state_transition(view()).flex_1().justify_center().px(space::S1_5).bg(move || tint().opacity(if picked() { opacity::LOW } else { opacity::ERROR_RING })).child(words);
        state_transition(view())
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || either(fill(&word(1), &[("section", &name()), ("track", &track_name(track)), ("bar", &(start + 1).to_string())]), || either(name(), || either(track_name(track), || props.label.get()))))
            .accessibility_state(move || AccessibilityState { selected: picked(), ..AccessibilityState::default() })
            .on_focus(move || focus.set(Some(i)))
            .on_blur(move || focus.set(None))
            .on_press(move || {
                chosen.set(Some(i));
                cx.emit(SongArrangerEvent::Select(i as u32));
            })
            .absolute()
            .left(px(start as f32 * u) + stroke::BORDER)
            .top(px(track as f32 * h))
            .w(long)
            .h(px(h))
            .py(space::S0_5)
            .hit_slop(touch_slop(nsh_core::Size::new(long, px(h))))
            .group()
            .cursor(Cursor::Grab)
            .bind_transform(TransformKind::TranslateX, &drag)
            .pan_activation(if scrolls.get() { PanActivation::vertical(space::S2, space::S2) } else { PanActivation::default() })
            .pan_values(Some(&drag), None)
            .on_pan_end(move |e: &PanEvent| {
                let by = (e.value_x.expect("a block's pan binds X") / u).round() as i32;
                drag.set(0.0);
                shift(i, by);
            })
            .child(
                state_transition(view())
                    .flex_1()
                    .flex_row()
                    .overflow_hidden()
                    .rounded(radius::SM)
                    .bg(color::card)
                    .group_focus_visible(ringed)
                    .style_when(picked, move |s| s.inset_ring(stroke::BORDER).inset_ring_color(tint))
                    .child(view().w(stroke::RING).bg(tint))
                    .child(fill_of),
            )
    };
    let playhead = view()
        .absolute()
        .top(space::S0)
        .bottom(space::S0)
        .left(space::S0)
        .w(stroke::LINE)
        .pointer_events(PointerEvents::None)
        .bg(color::primary)
        .bind_transform(TransformKind::TranslateX, &head)
        .child(view().absolute().top(-space::S1).left((stroke::LINE - space::S2) / 2.0).size(space::S2).rounded(radius::FULL).bg(color::primary));
    let lanes = view()
        .relative()
        .w(move || px(wide()))
        .h(move || px(rows() as f32 * lane()))
        .child(lines)
        .child(dynamic(move || view().absolute().inset(space::S0).children(blocks.get().into_iter().enumerate().filter(|(_, b)| shown(b)).map(move |(i, b)| block(i, b))).into_element()))
        .child(playhead);
    let title = move |t: u32| view().h(move || px(lane())).justify_center().child(named(move || track_name(t), move || typeset(text(move || track_name(t)).number_of_lines(1), text::BODY).text_color(color::foreground)));
    let names = dynamic(move || view().border_y(stroke::BORDER).border_color(color::border).children((0..rows()).map(title)).into_element());
    let long = move || fill(&word(0), &[("bars", &bars().to_string())]);
    let length = view().h(text::CAPTION.line_height).child(named(long, move || typeset(text(long).number_of_lines(1), text::CAPTION).tabular_nums().text_color(color::muted_foreground)));
    frame(view(), move || props.variant.get() == SongArrangerVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(
            view()
                .flex_row()
                .child(view().w(NAMES).gap(space::S2).child(length).child(names))
                .child(
                    view().flex_1().on_layout(move |b: &Bounds<Points>| seen.set((b.size.width - RIM * 2.0).0)).child(
                        scroll().horizontal().scrollbar(false).child(view().px(RIM).gap(space::S2).child(ruler).child(view().border_y(stroke::BORDER).border_color(color::border).child(lanes))),
                    ),
                ),
        )
}
