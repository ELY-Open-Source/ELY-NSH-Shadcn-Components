//! 0357 GridLabelStrip: a scribble strip of eight channel cells, each with a tint bar, in two rows of four where a name would not fit eight across; a bank change flips the names in a left-to-right cascade on the render thread, and the chosen cell inverts (reference image 3 key strips, image 9 chart tints).

use nsh_core::{TransformKind, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        text::{measure, typeset},
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`GridLabelStrip`]; `ink` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum GridLabelStripVariant {
    /// Ink cells with bone names, like a backlit strip.
    #[default]
    Ink,
    /// Bone cells with ink names.
    Bone,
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
    /// The bank legend with `{n}`, and the previous and next bank key names.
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

/// The chart tint of channel `i`.
fn tint(i: usize) -> AdaptiveColor {
    match i % 5 {
        0 => color::chart_1(),
        1 => color::chart_2(),
        2 => color::chart_3(),
        3 => color::chart_4(),
        _ => color::chart_5(),
    }
}

/// A scribble strip: tap a cell to choose it; the bank keys, or with a cell focused the up and down arrows, change bank.
#[component]
pub fn GridLabelStrip(props: GridLabelStripProps, cx: Scope<GridLabelStripEvent>) -> impl IntoElement {
    let tall = move || match props.size.get() {
        Size::Small => space::S6.0,
        Size::Default => space::S7.0,
        Size::Large => space::S8.0,
    };
    let ink = move || props.variant.get() == GridLabelStripVariant::Ink;
    let need = computed(move || props.names.with(|v| v.iter().map(|n| measure(n, text::LABEL)).fold(0.0, f32::max)) + space::S2.0 * 2.0);
    let wide = signal(f32::INFINITY);
    let across = move || if wide.get() >= need.get() * CELLS as f32 { CELLS } else { CELLS / 2 };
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
            f.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).delay(k as f32 * motion::FAST / 2.0).easing(motion::OUT));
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
    let cell = move |k: usize| {
        let at = move || bank.get() * CELLS + k;
        let name = move || props.names.with(|n| n.get(at()).cloned().unwrap_or_default());
        let on = move || chosen.get() == at();
        let lift = flips[k];
        state_transition(view())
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
            .w(move || relative(1.0 / across() as f32))
            .h(move || touch_height(px(tall())))
            .overflow_hidden()
            .justify_center()
            .items_center()
            .border_r(stroke::HAIRLINE)
            .border_b(move || if across() < CELLS && k < CELLS / 2 { stroke::HAIRLINE } else { space::S0 })
            .border_color(move || if ink() { color::inverse_line() } else { color::border() })
            .bg(move || match (on(), ink()) {
                (true, true) => color::inverse_foreground(),
                (true, false) => color::foreground(),
                (false, true) => color::inverse(),
                (false, false) => color::card(),
            })
            .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
            .child(
                typeset(text(name), text::LABEL)
                    .number_of_lines(2)
                    .text_center()
                    .text_color(move || match (on(), ink()) {
                        (true, true) => color::inverse(),
                        (true, false) | (false, true) => color::background(),
                        (false, false) => color::foreground(),
                    })
                    .bind_opacity(&lift.interpolate(&[0.0, 1.0], &[1.0, 0.0]))
                    .bind_transform(TransformKind::TranslateY, &lift.mul(tall() * 0.6)),
            )
            .child(view().absolute().left(space::S1).right(space::S1).bottom(space::S1).h(stroke::BORDER).bg(move || tint(at())))
    };
    let key = move |glyph: IconGlyph, name: usize, by: i32| icon_button().glyph(glyph).label(Prop::bind(move || word(name))).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || turn(by));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(key(IconGlyph::Previous, 1, -1))
                .child(typeset(text(move || word(0).replace("{n}", &(bank.get() + 1).to_string())), text::LABEL).text_color(color::foreground))
                .child(key(IconGlyph::Next, 2, 1)),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .w_full()
                .overflow_hidden()
                .on_layout(move |frame: &Bounds<Points>| wide.set(frame.size.width.0))
                .rounded(radius::KEY)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .children((0..CELLS).map(cell)),
        )
}
