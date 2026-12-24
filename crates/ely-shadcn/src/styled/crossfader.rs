//! 0306 Crossfader: a blend of two decks, a cap between them that clicks into the middle and the level of each deck over it.

use nsh_core::{TransformKind, element::{LinkedSignal, linked_signal}, prelude::*};

use crate::{
    adaptive::{touch_height, touch_min},
    behavior::dial::Dial,
    motion::state_transition,
    styled::{
        look::{named, raised, ringed, says},
        text::{measure, typeset},
    },
    tokens::{color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`Crossfader`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CrossfaderVariant {
    /// A cap in the card color.
    #[default]
    Default,
    /// A cap in the primary color.
    Filled,
}

/// The props of [`Crossfader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CrossfaderProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The left deck's name, the right deck's, then what screen readers say in the middle.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The curves' names: smooth, then sharp; empty shows no choice.
    #[prop(default)]
    pub curves: Prop<Vec<SharedString>>,
    /// The blend, from -1 (left deck) to 1 (right deck); the crossfader keeps where it was moved until the app sets another.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The curve: 0 smooth, 1 sharp.
    #[prop(default)]
    pub curve: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CrossfaderVariant>,
}

/// What a [`Crossfader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CrossfaderEvent {
    /// A drag ended or a key moved the blend to this value.
    Change(f32),
    /// Another curve was chosen: its index.
    #[args(index)]
    Curve(u32),
}

/// The width of the cap.
const CAP: Points = space::S5;

/// The step of the blend, so that the middle is a detent.
const STEP: f32 = 0.05;

/// The share of the throw over which the sharp curve fades a deck.
const CUT: f32 = 0.1;

/// The curves there are.
const CURVES: usize = 2;

/// The height of a deck's level.
const LEVEL: Points = space::S1;

/// The type of a choice.
const CHOICE: crate::tokens::TypeStyle = text::LABEL;

/// Whether `names` make a choice: there are some, and each is a name.
pub(crate) fn choosable(names: &[SharedString]) -> bool {
    !names.is_empty() && names.iter().all(|n| says(n))
}

/// The mode in force of the first `most` of `names`: the one pressed until the app sets another or their number changes, held to those there are; any of `most` without a choice.
pub(crate) fn mode(given: Prop<u32>, names: impl Fn() -> Vec<SharedString> + 'static, most: usize) -> LinkedSignal<u32> {
    let offered = computed(move || Some(names()).filter(|n| choosable(n)).map(|n| n.len()));
    linked_signal(move || given.get().min(offered.get().unwrap_or(most) as u32 - 1))
}

/// Buttons on a muted track of which one is on, a raised thumb springing under it: the short choices beside a control; names that are not [`choosable`] show nothing.
pub(crate) fn choice(label: impl Fn() -> SharedString + 'static, names: impl Fn() -> Vec<SharedString> + 'static, at: impl Fn() -> usize + Copy + 'static, choose: impl Fn(usize) + Copy + 'static) -> impl IntoElement {
    let names = computed(names);
    let count = move || names.with(Vec::len);
    let label = computed(label);
    let widest = move || names.with(|n| n.iter().map(|name| measure(name, CHOICE)).fold(0.0, f32::max));
    let inner = touch_height(size::CONTROL_SMALL - space::S1 * 2.0);
    let button = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let on = move || at() == index.get();
        state_transition(
            nsh_base::radio()
                .checked(move || on())
                .accessibility_label(move || Some(name.get()))
                .on_change(move |_: &bool| choose(index.get_untracked()))
                .flex_1()
                .min_w(move || px((widest() + (space::S2_5 + stroke::BORDER).0 * 2.0).max(touch_min().0)))
                .h(inner)
                .items_center()
                .justify_center()
                .rounded(radius::MD)
                .border(stroke::BORDER)
                .border_color(AdaptiveColor::TRANSPARENT)
                .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
                .hover(|s| s.text_color(color::foreground))
                .focus_visible(ringed)
                .child(typeset(text(name).number_of_lines(1), CHOICE)),
        )
    };
    dynamic(move || {
        names.with(|n| choosable(n)).then(|| {
            let thumb = view()
                .absolute()
                .top(space::S0)
                .bottom(space::S0)
                .left(space::S0)
                .w(move || relative(1.0 / count().max(1) as f32))
                .rounded(radius::MD)
                .bg(raised)
                .shadow(shadow::SM)
                .translate_x(move || relative(at().min(count().saturating_sub(1)) as f32))
                .transition_transform()
                .ease_spring(motion::SNAP);
            let group = nsh_base::radio_group().accessibility_label(move || Some(label.get())).flex_row().min_w(relative(1.0)).child(thumb).child(each(names, SharedString::clone, button));
            view().flex_shrink(1.0).max_w(relative(1.0)).p(space::S1).rounded(radius::LG).bg(color::muted).child(scroll().horizontal().child(group))
        })
    })
}

/// A sideways drag moves the cap in steps of 0.05, so that it clicks into the middle; arrows, Page Up / Down, Home and End step it.
#[component]
pub fn Crossfader(props: CrossfaderProps, cx: Scope<CrossfaderEvent>) -> impl IntoElement {
    let wide = signal(0.0_f32);
    let span = move || (wide.get() - CAP.0).max(0.0);
    let dial = Dial::new(props.value, Prop::from(-1.0), Prop::from(1.0), Prop::from(STEP), Prop::bind(span), false);
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let names = move || props.curves.with(|c| c.iter().take(CURVES).cloned().collect::<Vec<_>>());
    let offered = computed(move || choosable(&names()));
    let curve = mode(props.curve, names, CURVES);
    let filled = move || props.variant.get() == CrossfaderVariant::Filled;
    let deck = move |left: bool| {
        let level = dynamic(move || {
            let (s, edge) = (span().max(1.0), if curve.get() == 1 { CUT } else { 1.0 });
            let level = if left { dial.travel.interpolate(&[s * (1.0 - edge), s], &[1.0, 0.0]) } else { dial.travel.interpolate(&[0.0, s * edge], &[0.0, 1.0]) };
            let bar = view().size_full().rounded(radius::FULL).bg(color::primary);
            (if left { bar.origin_left() } else { bar.origin_right() }).bind_transform(TransformKind::ScaleX, &level)
        });
        let title = move || word(if left { 0 } else { 1 });
        let name = move || {
            let name = typeset(text(title).number_of_lines(1), text::LABEL).text_color(color::foreground);
            if left { name.text_left() } else { name.text_right() }
        };
        view().flex_1().min_w(space::S0).justify_end().gap(space::S2).child(named(title, name)).child(view().h(LEVEL).rounded(radius::FULL).overflow_hidden().bg(color::muted).child(level))
    };
    let mark = move |share: f32, long: bool| {
        let tall = if long { space::S6 } else { space::S3 };
        view().absolute().left(relative(share)).w(space::S0).h_full().items_center().justify_center().child(view().w(stroke::BORDER).h(tall).bg(if long { color::muted_foreground } else { color::input }))
    };
    let marks = view().absolute().top(space::S0).bottom(space::S0).left(CAP / 2.0).right(CAP / 2.0).children([(0.0, false), (0.25, false), (0.5, true), (0.75, false), (1.0, false)].map(|(share, long)| mark(share, long)));
    let slot = view().absolute().left(CAP / 2.0).right(CAP / 2.0).h(space::S1_5).rounded(radius::FULL).bg(color::muted);
    let cap = move || {
        state_transition(view())
            .absolute()
            .left(space::S0)
            .w(CAP)
            .h(size::CONTROL_SMALL)
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(move || if filled() { color::primary() } else { color::input() })
            .bg(move || if filled() { color::primary() } else { color::card() })
            .shadow(shadow::SM)
            .group_hover(|s| s.shadow(shadow::MD))
            .group_focus_visible(ringed)
            .bind_transform(TransformKind::TranslateX, &dial.travel.interpolate(&[0.0, span().max(1.0)], &[0.0, span()]))
            .child(view().w(stroke::LINE).h(space::S3).rounded(radius::FULL).bg(move || if filled() { color::primary_foreground() } else { color::primary() }))
    };
    let rail = view()
        .group()
        .h(touch_height(size::CONTROL_LARGE))
        .justify_center()
        .cursor(Cursor::EwResize)
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(marks)
        .child(slot)
        .child(dynamic(cap));
    let spoken = move |v: f32| if v.abs() < STEP / 2.0 { Some(word(2).to_string()).filter(|w| !w.is_empty()).unwrap_or_else(|| "0.00".to_string()) } else { format!("{v:+.2}") };
    let rail = dial.control(rail, props.label, Prop::from(false), spoken, move |v| cx.emit(CrossfaderEvent::Change(v)));
    let pick = move |i: usize| {
        curve.set(i as u32);
        cx.emit(CrossfaderEvent::Curve(i as u32));
    };
    let curves = choice(move || props.label.get(), names, move || curve.get() as usize, pick);
    view().w_full().gap(space::S3).child(view().flex_row().gap(space::S6).child(deck(true)).child(deck(false))).child(rail).child(view().items_center().style_when(move || !offered.get(), |s| s.hidden()).child(curves))
}
