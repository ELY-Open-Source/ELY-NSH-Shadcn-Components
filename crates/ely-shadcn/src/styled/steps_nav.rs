//! 0172 StepsNav: the steps of a task with what each is for; a finished one leads back to it.

use nsh_core::{AccessibilityCurrent, AccessibilityState, ScrollbarSetting, TransformKind, element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::{animate, spring, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        look::{ringed, says, told},
        text::{measure, typeset},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`StepsNav`]; `column` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StepsNavVariant {
    /// The steps down a column, each with its description.
    #[default]
    Column,
    /// The steps in a row, the description of the current one below.
    Row,
}

/// The props of [`StepsNav`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepsNavProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the steps.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// What each step is for; missing lines show nothing.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// The index of the current step; the ones before it are finished. An index past the last finishes all.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers say for a step: `{n}`, `{total}` and `{step}`; empty says its name.
    #[prop(default)]
    pub step: Prop<SharedString>,
    /// What screen readers say for a finished step, `{step}` what `step` says for it.
    #[prop(default)]
    pub done: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StepsNavVariant>,
}

/// What a [`StepsNav`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepsNavEvent {
    /// The user went back to a finished step: its index.
    #[args(index)]
    Change(u32),
}

/// The side of a step's ring.
const RING: Points = space::S6;

/// The room between a ring and the line to the next one.
const GAP: Points = space::S1;

/// Rings joined by a line that fills as steps are finished; only finished steps take presses.
#[component]
pub fn StepsNav(props: StepsNavProps, cx: Scope<StepsNavEvent>) -> impl IntoElement {
    let row = move || props.variant.get() == StepsNavVariant::Row;
    let current = linked_signal(move || props.current.get() as usize);
    let steps = told(props.steps);
    let total = move || steps.with(Vec::len);
    // Where step `i` stands among those with a name, from 1.
    let place = move |i: usize| steps.with(|s| s.partition_point(|x| *x < i)) + 1;
    let name = move |i: usize| props.steps.with(|t| t.get(i).cloned().unwrap_or_default());
    let about = move |i: usize| props.descriptions.with(|t| t.get(i).cloned().unwrap_or_default());
    let said = move |i: usize| {
        let line = props.step.with(|s| if !says(s) { name(i).to_string() } else { s.replace("{n}", &place(i).to_string()).replace("{total}", &total().to_string()).replace("{step}", &name(i)) });
        SharedString::from(if i < current.get() && props.done.with(|d| says(d)) { props.done.with(|d| d.replace("{step}", &line)) } else { line })
    };
    let level = |on: bool| if on { 1.0 } else { 0.0 };
    // The least width of a step in a row: its longest name on one line.
    let column = computed(move || props.steps.with(|t| t.iter().filter(|s| says(s)).map(|s| measure(s, text::LABEL)).fold(touch_min().0, f32::max)).ceil() + space::S4.0);
    let step = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        let (done, here) = (move || i < current.get(), move || i == current.get());
        let last = move || place(i) == total();
        let (check, filled) = (animated_value(level(untracked(done))), animated_value(level(untracked(done))));
        effect(move || spring(&check, level(done()), motion::SNAP));
        effect(move || animate(&filled, level(done()), motion::SLOW, motion::OUT));
        let ring = move || {
            state_transition(view())
                .size(RING)
                .flex_shrink(0.0)
                .items_center()
                .justify_center()
                .rounded(radius::FULL)
                .border(stroke::BORDER)
                .border_color(move || if done() || here() { color::primary() } else { color::input() })
                .bg(move || if done() { color::primary() } else { AdaptiveColor::TRANSPARENT })
                .group_focus_visible(ringed)
                .child(
                    typeset(text(move || SharedString::from(place(i).to_string())), text::CAPTION)
                        .tabular_nums()
                        .opacity(move || if done() { 0.0_f32 } else { 1.0 })
                        .style_when(here, |s| s.font_weight(FontWeight(text::LABEL.weight)))
                        .text_color(move || if here() { color::foreground() } else { color::muted_foreground() }),
                )
                .child(view().absolute().text_color(color::primary_foreground).bind_transform(TransformKind::Scale, &check).child(icon().glyph(IconGlyph::Check).size(Size::Small)))
        };
        let line = move || {
            let fill = view().size_full().rounded(radius::FULL).bg(color::primary).origin_top_left();
            let track = view().flex_1().rounded(radius::FULL).bg(color::border);
            if row() {
                track.h(stroke::LINE).child(fill.bind_transform(TransformKind::ScaleX, &filled))
            } else {
                track.w(stroke::LINE).min_h(space::S4).child(fill.bind_transform(TransformKind::ScaleY, &filled))
            }
        };
        let title = move || {
            typeset(text(move || name(i)).number_of_lines(1), text::BODY)
                .underline()
                .underline_offset(space::S1)
                .text_decoration_color(AdaptiveColor::TRANSPARENT)
                .style_when(here, |s| s.font_weight(FontWeight(text::LABEL.weight)))
                .text_color(move || if done() || here() { color::foreground() } else { color::muted_foreground() })
                .group_hover(move |s| s.text_decoration_color(move || if done() { color::foreground() } else { AdaptiveColor::TRANSPARENT }))
        };
        let content = dynamic(move || {
            if row() {
                view().gap(space::S2).child(view().flex_row().items_center().gap(GAP).pr(GAP).child(ring()).child((!last()).then(line))).child(title())
            } else {
                let words = view().flex_1().pt((RING - text::BODY.line_height) / 2.0).pb(if last() { space::S0 } else { space::S5 }).child(title()).child(dynamic(move || {
                    says(&about(i)).then(|| typeset(text(move || about(i)), text::BODY).text_color(color::muted_foreground))
                }));
                view().flex_row().gap(space::S3).child(view().items_center().gap(GAP).pb(GAP).child(ring()).child((!last()).then(line))).child(words)
            }
        });
        nsh_base::button()
            .disabled(move || !done())
            .accessibility_label(move || Some(said(i)))
            .accessibility_state(move || AccessibilityState { current: here().then_some(AccessibilityCurrent::Step), ..AccessibilityState::default() })
            .on_press(move || {
                current.set(i);
                cx.emit(StepsNavEvent::Change(i as u32));
            })
            .group()
            .min_h(touch_height(RING))
            .style_when(row, move |s| s.flex_1().basis(space::S0).min_w(move || px(column.get())))
            .child(content)
    };
    let note = move || {
        dynamic(move || {
            let at = current.get();
            (row() && says(&name(at)) && says(&about(at))).then(|| typeset(text(move || about(at)), text::BODY).text_color(color::muted_foreground))
        })
    };
    let all = move || each(move || steps.get(), |i: &usize| *i, step);
    view()
        .role(AccessibilityRole::List)
        .label(props.label)
        .w_full()
        .gap(space::S4)
        .child(dynamic(move || {
            if row() {
                scroll().horizontal().scrollbar(ScrollbarSetting::Hidden).child(view().flex_row().min_w(relative(1.0)).child(all())).into_element()
            } else {
                view().child(all()).into_element()
            }
        }))
        .child(note())
}
