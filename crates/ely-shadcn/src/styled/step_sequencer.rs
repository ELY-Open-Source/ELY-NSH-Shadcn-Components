//! 0331 StepSequencer: a 16-step grid of drum tracks over an accent row; the playhead steps on the render thread, lit steps flash as it crosses them, and a toggled step pops (reference image 3 key strips, image 2 LED rows).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`StepSequencer`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StepSequencerVariant {
    /// Ink steps on bone keys.
    #[default]
    Paper,
    /// Accent steps on ink keys.
    Ink,
}

/// The props of [`StepSequencer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepSequencerProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The track names, top to bottom.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// One 16-bit step mask per track, bit 0 the first step; the entry after the tracks is the accent row.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The spoken step with `{track}` and `{step}`, and the accent row's name.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Whether the playhead runs.
    #[prop(default)]
    pub playing: Prop<bool>,
    /// The tempo in beats per minute; a step is a sixteenth.
    #[prop(default = 120.0)]
    pub tempo: Prop<f32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StepSequencerVariant>,
    /// The step height: 24, 32 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`StepSequencer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepSequencerEvent {
    /// A step turned on or off; the accent row is the track after the last.
    #[args(track, step, on)]
    Toggle(u32, u32, bool),
}

/// Steps in a bar.
const STEPS: u32 = 16;

/// A step sequencer: a tap toggles a step; with focus, the arrow keys move the cursor and Enter or Space toggles it.
#[component]
pub fn StepSequencer(props: StepSequencerProps, cx: Scope<StepSequencerEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S5.0 + space::S1.0,
        Size::Default => space::S7.0,
        Size::Large => space::S8.0 + space::S2.0,
    };
    let ink = move || props.variant.get() == StepSequencerVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let rows = move || props.tracks.with(Vec::len) as u32 + 1;
    let name = move |r: u32| if r + 1 == rows() { word(1) } else { props.tracks.with(|t| t.get(r as usize).cloned().unwrap_or_default()) };
    let masks = signal(props.values.get_untracked());
    effect(move || masks.set(props.values.get()));
    let on = move |r: u32, s: u32| masks.with(|m| m.get(r as usize).is_some_and(|bits| bits & (1 << s) != 0));
    let toggle = move |r: u32, s: u32| {
        let lit = !untracked(move || on(r, s));
        masks.update(|m| {
            m.resize(m.len().max(r as usize + 1), 0);
            m[r as usize] ^= 1 << s;
        });
        cx.emit(StepSequencerEvent::Toggle(r, s, lit));
    };
    let head = animated_value(-1.0);
    effect(move || {
        let step_ms = 15000.0 / props.tempo.get().clamp(20.0, 300.0);
        if props.playing.get() {
            head.keyframes([Keyframe::new(0.0), Keyframe::new(STEPS as f32)], KeyframeTiming::new(step_ms * STEPS as f32).easing(motion::steps(STEPS)).infinite());
        } else {
            head.stop();
            head.set(-1.0);
        }
    });
    let (cursor, focused) = (signal((0u32, 0u32)), signal(false));
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        let go = move |dr: i32, ds: i32| {
            let (r, s) = cursor.get_untracked();
            cursor.set(((r as i32 + dr).rem_euclid(rows() as i32) as u32, (s as i32 + ds).rem_euclid(STEPS as i32) as u32));
        };
        on_key_with("right", keys.clone(), move |_| go(0, 1));
        on_key_with("left", keys.clone(), move |_| go(0, -1));
        on_key_with("down", keys.clone(), move |_| go(1, 0));
        on_key_with("up", keys.clone(), move |_| go(-1, 0));
    });
    let lit = move |accent: bool| if accent { color::destructive() } else if ink() { color::inverse_accent() } else { color::foreground() };
    let cell = move |r: u32, s: u32| {
        let accent = r + 1 == rows();
        let fill = animated_value(if untracked(move || on(r, s)) { 1.0 } else { 0.0 });
        let pop = animated_value(0.0);
        let (last, first) = (signal(untracked(move || on(r, s))), signal(true));
        effect(move || {
            let now = on(r, s);
            let was = last.get_untracked();
            last.set(now);
            if first.get_untracked() {
                first.set(false);
                return;
            }
            if now == was {
                return;
            }
            animate(&fill, if now { 1.0 } else { 0.0 }, motion::BASE, motion::OUT);
            if now && !reduce_motion() {
                pop.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
            }
        });
        let at = s as f32;
        let pass = head.interpolate(&[at - 0.01, at, at + 0.99, at + 1.0], &[0.0, 1.0, 1.0, 0.0]);
        let here = move || focused.get() && cursor.get() == (r, s);
        view()
            .role(AccessibilityRole::Button)
            .accessible(true)
            .label(move || SharedString::from(word(0).replace("{track}", &name(r)).replace("{step}", &(s + 1).to_string())))
            .accessibility_state(move || AccessibilityState { selected: on(r, s), ..AccessibilityState::default() })
            .on_press(move || toggle(r, s))
            .relative()
            .flex_1()
            .h(move || px(if accent { tall() / 2.0 } else { tall() }))
            .rounded(radius::KEY)
            .border(move || if here() { stroke::FOCUS } else { stroke::HAIRLINE })
            .border_color(move || if here() { color::ring() } else if s % 4 == 0 { color::foreground() } else { color::muted_foreground() })
            .bg(move || if ink() { color::inverse() } else { color::card() })
            .child(view().absolute().inset(space::S0).bg(color::hatch).bind_opacity(&pass.interpolate(&[0.0, 1.0], &[0.0, 0.5])))
            .child(view().absolute().inset(stroke::BORDER).rounded(radius::KEY).bg(move || lit(accent)).bind_opacity(&fill).child(view().absolute().inset(space::S0).bg(color::signal).bind_opacity(&pass)))
            .child(view().absolute().inset(space::S0).rounded(radius::KEY).border(stroke::BORDER).border_color(move || lit(accent)).bind_opacity(&pop).bind_transform(TransformKind::Scale, &pop.interpolate(&[0.0, 1.0], &[1.35, 1.0])))
    };
    let ruler = move || {
        view()
            .flex_row()
            .flex_1()
            .gap(space::S1)
            .children((0..STEPS).map(move |s| {
                canvas(move || {
                    let tick = if s % 4 == 0 { space::S2.0 } else { space::S1.0 };
                    Painter::new().fill_color(nsh_core::prelude::color(if ink() { color::inverse_line() } else { color::muted_foreground() })).fill_rect(0.0, space::S2.0 - tick, stroke::HAIRLINE.0, tick)
                })
                .flex_1()
                .h(space::S2)
            }))
            .into_element()
    };
    let grid = move || {
        view()
            .gap(space::S1)
            .children((0..rows()).map(move |r| {
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S1)
                    .child(typeset(text(move || name(r)), text::MICRO).w(space::S9).number_of_lines(1).text_color(move || if r + 1 == rows() { color::destructive() } else { color::muted_foreground() }))
                    .child(view().flex_row().flex_1().gap(space::S1).children((0..STEPS).map(move |s| cell(r, s))))
            }))
            .into_element()
    };
    state_transition(view())
        .role(AccessibilityRole::Group)
        .focusable(true)
        .label(props.label)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move |e: &PressEvent| {
            if e.clicks == 0 {
                let (r, s) = cursor.get_untracked();
                toggle(r, s);
            }
        })
        .w_full()
        .min_h(touch_height(px(0.0)))
        .p(space::S2)
        .gap(space::S2)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if ink() { color::inverse() } else { color::foreground() })
        .bg(move || if ink() { color::inverse() } else { color::background() })
        .focus_visible(|s| s.border_color(color::ring))
        .child(view().flex_row().gap(space::S1).child(view().w(space::S9)).child(dynamic(ruler)))
        .child(dynamic(grid))
}
