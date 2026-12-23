//! 0357 GridLabelStrip: the names of eight channels a bank, each with its color, in two rows of four where they do not fit one.

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        button::{ButtonVariant, colors},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{named, ringed},
        text::{fill, measure, typeset},
    },
    tokens::{color, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`GridLabelStrip`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum GridLabelStripVariant {
    /// Names with a border.
    #[default]
    Outline,
    /// Names with a quiet fill.
    Secondary,
}

/// The props of [`GridLabelStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GridLabelStripProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The channel names, eight per bank.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The chosen channel, counted across banks.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The bank with `{n}`, and the names of the previous and next bank buttons.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<GridLabelStripVariant>,
    /// The cell height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`GridLabelStrip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GridLabelStripEvent {
    /// A channel was chosen, counted across banks.
    #[args(channel)]
    Select(u32),
    /// Another bank was shown.
    #[args(bank)]
    Bank(u32),
}

/// Cells per bank.
const CELLS: usize = 8;

/// The room between cells, and at the ends of one.
const GAP: Points = space::S2;
const PAD: Points = space::S2;

/// The chart color of channel `i`.
fn tint(i: usize) -> AdaptiveColor {
    match i % 5 {
        0 => color::chart_1(),
        1 => color::chart_2(),
        2 => color::chart_3(),
        3 => color::chart_4(),
        _ => color::chart_5(),
    }
}

/// Tap a cell to choose it; the bank buttons, or with a cell focused the up and down arrows, change bank and the names follow in turn.
#[component]
pub fn GridLabelStrip(props: GridLabelStripProps, cx: Scope<GridLabelStripEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S8,
        Size::Default => space::S10,
        Size::Large => space::S12,
    };
    let need = computed(move || props.names.with(|v| v.iter().map(|n| measure(n, text::LABEL)).fold(0.0, f32::max)) + (PAD * 2.0 + space::S2 + space::S1_5 + stroke::BORDER * 2.0 + GAP).0);
    let wide = signal(f32::INFINITY);
    let across = computed(move || if wide.get() + GAP.0 >= need.get() * CELLS as f32 { CELLS } else { CELLS / 2 });
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let banks = move || props.names.with(Vec::len).div_ceil(CELLS).max(1);
    let (bank, chosen) = (signal(0usize), signal(0usize));
    effect(move || {
        let v = props.value.get() as usize;
        chosen.set(v);
        bank.set((v / CELLS).min(banks() - 1));
    });
    let flips: [AnimatedValue; CELLS] = std::array::from_fn(|_| animated_value(0.0));
    let turn = move |by: i32| {
        let to = (bank.get_untracked() as i32 + by).clamp(0, banks() as i32 - 1) as usize;
        if to == bank.get_untracked() {
            return;
        }
        bank.set(to);
        cx.emit(GridLabelStripEvent::Bank(to as u32));
        if reduce_motion() {
            return;
        }
        for (k, f) in flips.iter().enumerate() {
            f.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).delay(k as f32 * motion::FAST / CELLS as f32).easing(motion::OUT));
        }
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("down", keys.clone(), move |_| turn(1));
        on_key_with("up", keys.clone(), move |_| turn(-1));
    });
    let quiet = move || props.variant.get() == GridLabelStripVariant::Secondary;
    let look = move || colors(if quiet() { ButtonVariant::Secondary } else { ButtonVariant::Outline });
    let cell = move |k: usize| {
        let at = move || bank.get() * CELLS + k;
        let name = move || props.names.with(|n| n.get(at()).cloned().unwrap_or_default());
        let on = move || chosen.get() == at();
        let lift = flips[k];
        let button = view()
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(name)
            .accessibility_state(move || AccessibilityState { selected: on(), ..AccessibilityState::default() })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_press(move || {
                chosen.set(at());
                cx.emit(GridLabelStripEvent::Select(at() as u32));
            })
            .flex_1()
            .h(move || touch_height(tall()))
            .px(PAD)
            .overflow_hidden()
            .justify_center()
            .items_center();
        let words = view()
            .flex_row()
            .items_center()
            .gap(space::S1_5)
            .bind_opacity(&lift.interpolate(&[0.0, 1.0], &[1.0, 0.0]))
            .bind_transform(TransformKind::TranslateY, &lift.mul(space::S2.0))
            .child(view().size(space::S2).flex_shrink_0().rounded(radius::FULL).bg(move || tint(at())))
            .child(typeset(text(name).number_of_lines(1), text::LABEL).flex_shrink(1.0));
        state_transition(button)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .bg(move || if on() { color::accent() } else { look().0 })
            .border_color(move || if on() { color::primary() } else { look().1 })
            .text_color(move || look().2)
            .style_when(move || !quiet(), |s| s.shadow(shadow::XS))
            .hover(|s| s.bg(color::accent))
            .focus_visible(ringed)
            .child(words)
    };
    let key = move |glyph: IconGlyph, name: usize, by: i32| {
        let last = move || if by < 0 { bank.get() == 0 } else { bank.get() + 1 == banks() };
        named(move || word(name), move || icon_button().glyph(glyph).label(Prop::bind(move || word(name))).variant(IconButtonVariant::Ghost).size(Size::Small).disabled(last).on_press(move || turn(by)))
    };
    let head = view()
        .flex_row()
        .items_center()
        .justify_between()
        .child(typeset(text(move || fill(&word(0), &[("n", &(bank.get() + 1).to_string())])), text::LABEL).tabular_nums().text_color(color::foreground))
        .child(view().flex_row().gap(space::S3).child(key(IconGlyph::ChevronLeft, 1, -1)).child(key(IconGlyph::ChevronRight, 2, 1)));
    // The last bank keeps the places of the channels it lacks.
    let place = move |k: usize| when(move || bank.get() * CELLS + k < props.names.with(Vec::len), move || cell(k)).otherwise(|| view().flex_1());
    let rows = move || {
        let n = across.get();
        view().gap(GAP).children((0..CELLS / n).map(move |r| view().flex_row().gap(GAP).children((r * n..(r + 1) * n).map(place)))).into_element()
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S2)
        .on_layout(move |frame: &Bounds<Points>| wide.set(frame.size.width.0))
        .child(head)
        .child(dynamic(rows))
}
