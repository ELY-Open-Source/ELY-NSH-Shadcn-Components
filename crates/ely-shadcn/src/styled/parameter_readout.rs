//! 0330 ParameterReadout: one parameter of many by name and value, its saved value marked on the bar and a badge while the two differ.

use nsh_core::{TransformKind, element::linked_signal, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{animate, spring, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        look::{named, nearest, ringed, says, told},
        segment_display::{screen, tones},
        stat_card::spoken,
        text::{fill as filled_in, typeset},
    },
    tokens::{TypeStyle, color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`ParameterReadout`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ParameterReadoutVariant {
    /// A card.
    #[default]
    Default,
    /// A face in the primary color.
    Filled,
}

/// The props of [`ParameterReadout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ParameterReadoutProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The parameters' names, in order.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each parameter's value, 0 to 1; a missing one is 0.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Each parameter's saved value, 0 to 1; a missing one is 0.
    #[prop(default)]
    pub stored: Prop<Vec<f32>>,
    /// The index of the parameter shown; the display keeps what was pressed until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The reading: `{name}` is the parameter, `{value}` its value in percent. Then the word while it differs from the saved one, which is a mark alone in the small size.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ParameterReadoutVariant>,
    /// The width: 160, 240 or 320 pt, less where there is no room.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ParameterReadout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParameterReadoutEvent {
    /// A press or an arrow key went on to another parameter: its index.
    #[args(index)]
    Select(u32),
}

/// How far a new parameter slides in from the side it came from.
const SLIDE: f32 = space::S3.0;

/// The height of the bar, and of the mark of the saved value on it.
const BAR: Points = space::S1;
const SAVED: Points = space::S2_5;

/// The width at `size`.
fn width(size: Size) -> Points {
    match size {
        Size::Small => space::S16 * 2.5,
        Size::Default => space::S16 * 3.75,
        Size::Large => space::S16 * 5.0,
    }
}

/// `share` as the whole percent shown.
fn percent(share: f32) -> i32 {
    (share * 100.0).round() as i32
}

/// A press or Right shows the next parameter, Left the one before.
#[component]
pub fn ParameterReadout(props: ParameterReadoutProps, cx: Scope<ParameterReadoutEvent>) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let offered = told(props.names);
    let count = move || offered.with(Vec::len);
    let chosen = linked_signal(move || props.value.get());
    let place = move || offered.with(|o| nearest(o, chosen.get() as usize));
    let at = computed(move || offered.with(|o| o.get(place()).copied().unwrap_or_default()));
    let of = move |list: Prop<Vec<f32>>| list.with(|l| l.get(at.get()).copied().filter(|_| count() > 0).unwrap_or_default().max(0.0).min(1.0));
    let (amount, saved) = (move || of(props.values), move || of(props.stored));
    let edited = computed(move || percent(amount()) != percent(saved()));
    let reading = move || {
        if count() == 0 {
            return SharedString::default();
        }
        filled_in(&word(0), &[("name", &props.names.with(|n| n.get(at.get()).cloned().unwrap_or_default())), ("value", &percent(amount()).to_string())])
    };
    let slide = animated_value(0.0);
    let step = move |by: i64| {
        if count() < 2 {
            return;
        }
        let to = offered.with(|o| o[(place() as i64 + by).rem_euclid(o.len() as i64) as usize]) as u32;
        if !reduce_motion() {
            slide.set(by as f32);
            animate(&slide, 0.0, motion::BASE, motion::OUT);
        }
        chosen.set(to);
        cx.emit(ParameterReadoutEvent::Select(to));
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys, move |_| step(1));
        on_key_with("left", keys, move |_| step(-1));
    });
    let filled = move || props.variant.get() == ParameterReadoutVariant::Filled;
    let (level, mark) = (animated_value(untracked(amount)), animated_value(untracked(saved)));
    effect(move || spring(&level, amount(), motion::SNAP));
    effect(move || spring(&mark, saved(), motion::SNAP));
    let long = signal(0.0_f32);
    let bar = dynamic(move || {
        let long = long.get();
        let fill = view().size_full().rounded(radius::FULL).bg(move || tones(filled()).0).bind_transform(TransformKind::TranslateX, &level.interpolate(&[0.0, 1.0], &[-long, 0.0]));
        let ground = view().h(BAR).rounded(radius::FULL).overflow_hidden().bg(move || if filled() { color::primary_foreground().opacity(opacity::ERROR_RING) } else { color::muted() }).child(fill);
        let notch = view()
            .absolute()
            .top(space::S0)
            .left(space::S0)
            .w(stroke::LINE)
            .h(SAVED)
            .rounded(radius::FULL)
            .bg(move || if filled() { color::primary_foreground() } else { color::muted_foreground() })
            .bind_transform(TransformKind::TranslateX, &mark.interpolate(&[0.0, 1.0], &[0.0, (long - stroke::LINE.0).max(0.0)]));
        view().h(SAVED).justify_center().child(ground).child(notch)
    });
    let small = move || props.size.get() == Size::Small;
    let caption = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    let flag = dynamic(move || {
        edited.get().then(|| {
            let flag = view().flex_row().items_center().gap(space::S1).child(icon().glyph(IconGlyph::Edit).size(Size::Small));
            if small() || word(1).is_empty() { flag } else { flag.child(typeset(text(move || word(1)).number_of_lines(1), caption).flex_shrink(1.0)) }
        })
    });
    let quiet = move || if filled() { color::primary_foreground().opacity(opacity::HOVER) } else { color::muted_foreground() };
    let head = view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(space::S2)
        .min_h(text::TITLE.line_height)
        .child(named(reading, move || {
            typeset(text(reading).number_of_lines(1), text::LABEL)
                .tabular_nums()
                .flex_shrink(1.0)
                .bind_translate_x(&slide.mul(SLIDE))
                .bind_opacity(&slide.interpolate(&[-1.0, 0.0, 1.0], &[0.0, 1.0, 0.0]))
        }))
        .child(view().max_w(relative(0.5)).text_color(quiet).child(flag));
    let readout = state_transition(screen(filled))
        .role(AccessibilityRole::Button)
        .focusable(true)
        .label(move || SharedString::from(spoken([props.label.get(), reading(), if edited.get() { word(1) } else { SharedString::default() }])))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(move || step(1))
        .cursor(Cursor::Pointer)
        .w(move || width(props.size.get()))
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(touch_min())
        .gap(space::S1_5)
        .px(space::S4)
        .py(space::S3)
        .overflow_hidden()
        .hover(move |s| s.bg(move || if filled() { color::primary().opacity(opacity::HOVER) } else { color::accent() }))
        .focus_visible(ringed)
        .child(head)
        .child(view().on_layout(move |b: &Bounds<Points>| long.set(b.size.width.0)).child(bar));
    // Hugs the display in a column without leaving the middle of a row.
    view().items_start().flex_shrink(1.0).min_h(auto()).child(readout)
}
