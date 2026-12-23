//! 0342 SongArranger: song section blocks on track lanes under a bar ruler; a dragged block follows the finger natively and snaps to the bar, a selected block lifts its outline, and the playhead sweeps the song on the render thread (reference image 5 graticule, image 1 chart rails).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::text::{measure, typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`SongArranger`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SongArrangerVariant {
    /// Chart-colored blocks on bone lanes.
    #[default]
    Paper,
    /// Chart-colored blocks on ink lanes.
    Ink,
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
    /// The length readout with `{bars}` and the spoken block with `{section}`, `{track}` and `{bar}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether the playhead runs.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SongArrangerVariant>,
    /// The lane height: 32, 40 or 48 pt.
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

/// The playhead tempo; a bar is four beats.
const PLAY_BPM: f32 = 120.0;
/// Width of the track name column.
const NAMES: f32 = space::S9.0;

/// The chart color of section `i`.
fn tint(i: u32) -> AdaptiveColor {
    match i % 5 {
        0 => color::chart_1(),
        1 => color::chart_2(),
        2 => color::chart_3(),
        3 => color::chart_4(),
        _ => color::chart_5(),
    }
}

/// A song arranger: a press selects a block, a drag moves it; with a block focused, the arrow keys move it by a bar.
#[component]
pub fn SongArranger(props: SongArrangerProps, cx: Scope<SongArrangerEvent>) -> impl IntoElement {
    let lane = move || match props.size.get() {
        Size::Small => space::S7.0,
        Size::Default => space::S8.0,
        Size::Large => space::S8.0 + space::S4.0,
    };
    let ink = move || props.variant.get() == SongArrangerVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let blocks = signal(Vec::<(u32, u32, u32, u32)>::new());
    effect(move || blocks.set(props.values.with(|v| v.chunks_exact(4).map(|q| (q[0], q[1], q[2], q[3].max(1))).collect())));
    let bars = move || blocks.with(|b| b.iter().map(|&(_, _, s, l)| s + l).max().unwrap_or(0)).max(16).next_multiple_of(4);
    let rows = move || props.tracks.with(Vec::len) as u32;
    let (wide, chosen) = (signal(0.0f32), signal(None::<usize>));
    let unit = move || wide.get() / bars() as f32;
    let shift = move |i: usize, by: i32| {
        let total = bars() as i32;
        let (_, _, s, l) = blocks.with_untracked(|b| b[i]);
        let to = (s as i32 + by).clamp(0, (total - l as i32).max(0)) as u32;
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
        on_key_with("right", keys.clone(), move |_| shift(i, 1));
        on_key_with("left", keys.clone(), move |_| shift(i, -1));
    });
    let head = animated_value(0.0);
    effect(move || {
        let (w, n) = (wide.get(), bars());
        if props.playing.get() && !reduce_motion() {
            head.keyframes([Keyframe::new(0.0), Keyframe::new(w)], KeyframeTiming::new(n as f32 * 4.0 * 60000.0 / PLAY_BPM).easing(motion::LINEAR).infinite());
        } else {
            head.stop();
            animate(&head, 0.0, motion::SLOW, motion::OUT);
        }
    });
    let ruler = canvas(move || {
        let (w, n) = (wide.get(), bars());
        let line = if ink() { color::inverse_foreground() } else { color::foreground() };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(line)).line_width(stroke::HAIRLINE.0);
        for k in 0..=n {
            let x = (k as f32 * w / n as f32).min(w - stroke::HAIRLINE.0);
            let tick = if k % 4 == 0 { space::S3.0 } else { space::S1.0 };
            p = p.begin_path().move_to(x, space::S3.0 - tick).line_to(x, space::S3.0).stroke();
        }
        p
    })
    .h(space::S3)
    .flex_1()
    .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0));
    let lanes = move || canvas(move || {
        let (w, n, h, r) = (wide.get(), bars(), lane(), rows());
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(if ink() { color::inverse_line() } else { color::border() })).line_width(stroke::HAIRLINE.0);
        for k in (0..=n).step_by(4) {
            let x = (k as f32 * w / n as f32).min(w - stroke::HAIRLINE.0);
            p = p.begin_path().move_to(x, 0.0).line_to(x, r as f32 * h).stroke();
        }
        for t in 1..r {
            p = p.begin_path().move_to(0.0, t as f32 * h).line_to(w, t as f32 * h).stroke();
        }
        p
    })
    .absolute()
    .inset(space::S0);
    let block = move |i: usize, (section, track, start, len): (u32, u32, u32, u32)| {
        let (u, h) = (unit(), lane());
        let drag = animated_value(0.0);
        let name = move || props.sections.with(|s| s.get(section as usize).cloned().unwrap_or_default());
        let picked = move || chosen.get() == Some(i);
        state_transition(view())
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || {
                let lane_name = props.tracks.with(|t| t.get(track as usize).cloned().unwrap_or_default());
                SharedString::from(word(1).replace("{section}", &name()).replace("{track}", &lane_name).replace("{bar}", &(start + 1).to_string()))
            })
            .accessibility_state(move || AccessibilityState { selected: picked(), ..AccessibilityState::default() })
            .on_focus(move || focus.set(Some(i)))
            .on_blur(move || focus.set(None))
            .on_press(move || {
                chosen.set(Some(i));
                cx.emit(SongArrangerEvent::Select(i as u32));
            })
            .absolute()
            .left(px(start as f32 * u + stroke::HAIRLINE.0))
            .top(px(track as f32 * h + stroke::BORDER.0))
            .w(px(len as f32 * u - stroke::BORDER.0))
            .h(px(h - stroke::BORDER.0 * 2.0))
            .hit_slop(touch_slop(nsh_core::Size::new(px(len as f32 * u - stroke::BORDER.0), px(h - stroke::BORDER.0 * 2.0))))
            .px(space::S1)
            .justify_center()
            .overflow_hidden()
            .rounded(radius::KEY)
            .bg(move || tint(section))
            .border(move || if picked() { stroke::FOCUS } else { stroke::HAIRLINE })
            .border_color(move || if picked() { color::foreground() } else { color::background() })
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .bind_transform(TransformKind::TranslateX, &drag)
            .pan_values(Some(&drag), None)
            .on_pan_end(move |e: &PanEvent| {
                let by = (e.value_x.expect("a block's pan binds X") / u.max(1.0)).round() as i32;
                drag.set(0.0);
                shift(i, by);
            })
            .child(typeset(text(name), text::MICRO).whitespace_nowrap().text_color(color::background).style_when(move || measure(&name(), text::MICRO) > len as f32 * u - stroke::BORDER.0 - (space::S1.0 + stroke::FOCUS.0) * 2.0, |s| s.hidden()))
    };
    let field = move || {
        let r = rows();
        view()
            .relative()
            .flex_1()
            .h(px(r as f32 * lane()))
            .child(lanes())
            .children(blocks.get().into_iter().enumerate().map(move |(i, b)| block(i, b)))
            .child(view().absolute().top(space::S0).bottom(space::S0).left(space::S0).w(stroke::BORDER).bg(color::destructive).bind_transform(TransformKind::TranslateX, &head))
            .into_element()
    };
    let names = move || {
        view()
            .w(px(NAMES))
            .children((0..rows()).map(move |t| typeset(text(move || props.tracks.with(|n| n.get(t as usize).cloned().unwrap_or_default())), text::MICRO).h(px(lane())).number_of_lines(1).text_color(color::muted_foreground)))
            .into_element()
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S1)
        .p(space::S2)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if ink() { color::inverse() } else { color::foreground() })
        .bg(move || if ink() { color::inverse() } else { color::card() })
        .child(view().flex_row().items_center().gap(space::S1).child(typeset(text(move || word(0).replace("{bars}", &bars().to_string())), text::LABEL).w(px(NAMES)).text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() })).child(ruler))
        .child(view().flex_row().gap(space::S1).child(dynamic(names)).child(dynamic(field)))
}
