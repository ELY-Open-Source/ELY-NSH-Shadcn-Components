//! 0359 PageIndicatorLeds: a dot for each page between two buttons that step; the light runs along the dots to the new page.

use nsh_core::{keymap::When, prelude::*};

use crate::{
    Size,
    motion::{animate, control_transition, state_transition},
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{named, ringed},
        text::fill_or,
    },
    tokens::{color, motion, radius, space},
};

/// The color of the lit dot of a [`PageIndicatorLeds`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PageIndicatorLedsVariant {
    /// The primary color.
    #[default]
    Default,
    /// Green, for a device that is ready.
    Success,
}

/// The props of [`PageIndicatorLeds`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PageIndicatorLedsProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// How many pages there are.
    #[prop(default = 4)]
    pub total: Prop<u32>,
    /// The current page, from 0.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A dot's name with `{n}` and `{total}`, and the names of the previous and next buttons.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The color of the lit dot.
    #[prop(default)]
    pub variant: Prop<PageIndicatorLedsVariant>,
    /// The side of a dot: 6, 8 or 12 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PageIndicatorLeds`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PageIndicatorLedsEvent {
    /// Another page was chosen.
    #[args(page)]
    Change(u32),
}

/// The most dots in the row.
const LEDS: usize = 8;

/// The size of the last dot of a row while more pages follow it.
const FAR: f32 = 0.5;

/// The buttons step pages, and so do the arrows with the dots focused; a smaller dot at an end stands for the pages past it.
#[component]
pub fn PageIndicatorLeds(props: PageIndicatorLedsProps, cx: Scope<PageIndicatorLedsEvent>) -> impl IntoElement {
    let side = move || match props.size.get() {
        Size::Small => space::S1_5,
        Size::Default => space::S2,
        Size::Large => space::S3,
    };
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let total = move || props.total.get().max(1) as usize;
    let page = signal(0usize);
    effect(move || page.set((props.value.get() as usize).min(total() - 1)));
    let first = move || {
        let (p, n) = (page.get(), total());
        if n <= LEDS { 0 } else { p.saturating_sub(LEDS / 2).min(n - LEDS) }
    };
    let shown = move || total().min(LEDS);
    let lamps: [AnimatedValue; LEDS] = std::array::from_fn(|_| animated_value(0.0));
    let last = signal(None::<usize>);
    effect(move || {
        let (p, base) = (page.get(), first());
        let slot = p - base;
        let was = last.get_untracked().map(|w: usize| w.saturating_sub(base).min(shown() - 1));
        last.set(Some(p));
        for (k, lamp) in lamps.iter().enumerate().take(shown()) {
            let on = if k == slot { 1.0 } else { 0.0 };
            let between = was.is_some_and(|w| (k > w.min(slot) && k < w.max(slot)) || k == w && k != slot);
            if between && !reduce_motion() {
                let order = was.map_or(0, |w| k.abs_diff(w)) as f32;
                lamp.keyframes([Keyframe::at(0.0, 0.0), Keyframe::at(0.3, 1.0), Keyframe::at(1.0, 0.0)], KeyframeTiming::new(motion::SLOW).delay(order * motion::FAST / 2.0).easing(motion::LINEAR));
            } else if k == slot && was.is_some_and(|w| w != slot) && !reduce_motion() {
                let order = was.map_or(0, |w| k.abs_diff(w)) as f32;
                lamp.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::FAST).delay(order * motion::FAST / 2.0).easing(motion::OUT));
            } else {
                animate(lamp, on, motion::FAST, motion::OUT);
            }
        }
    });
    let go = move |by: i32| {
        let to = (page.get_untracked() as i32 + by).clamp(0, total() as i32 - 1) as usize;
        if to != page.get_untracked() {
            page.set(to);
            cx.emit(PageIndicatorLedsEvent::Change(to as u32));
        }
    };
    let focused = signal(false);
    effect(move || {
        if !focused.get() {
            return;
        }
        let keys = KeyOptions { when: When::NotEditing, ..KeyOptions::default() };
        on_key_with("right", keys.clone(), move |_| go(1));
        on_key_with("left", keys.clone(), move |_| go(-1));
    });
    let tone = move || match props.variant.get() {
        PageIndicatorLedsVariant::Default => color::primary(),
        PageIndicatorLedsVariant::Success => color::success(),
    };
    let place = move |p: usize| fill_or((p + 1).to_string().into(), &word(0), &[("n", &(p + 1).to_string()), ("total", &total().to_string())]);
    let led = move |k: usize| {
        let more = move || (k == 0 && first() > 0) || (k == LEDS - 1 && first() + LEDS < total());
        control_transition(view())
            .accessible(true)
            .label(move || place(first() + k))
            .accessibility_state(move || AccessibilityState { selected: page.get() == first() + k, ..AccessibilityState::default() })
            .relative()
            .size(side)
            .rounded(radius::FULL)
            .bg(color::input)
            .scale(move || if more() { FAR } else { 1.0 })
            .child(view().absolute().inset(space::S0).rounded(radius::FULL).bg(tone).bind_opacity(&lamps[k]))
    };
    let key = move |glyph: IconGlyph, name: usize, by: i32| {
        let end = move || if by < 0 { page.get() == 0 } else { page.get() + 1 == total() };
        named(move || word(name), move || icon_button().glyph(glyph).label(Prop::bind(move || word(name))).variant(IconButtonVariant::Ghost).size(Size::Small).disabled(end).on_press(move || go(by)))
    };
    let dots = state_transition(view())
        .role(AccessibilityRole::Adjustable)
        .focusable(true)
        .label(props.label)
        .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(1.0), max: Some(total() as f32), now: Some((page.get() + 1) as f32), text: Some(place(page.get()).to_string().into()), ..Default::default() }))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .p(space::S2)
        .rounded(radius::FULL)
        .focus_visible(ringed)
        .child(dynamic(move || view().flex_row().items_center().gap(space::S2).children((0..shown()).map(led)).into_element()));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .flex_row()
        .self_start()
        .items_center()
        .gap(space::S1)
        .child(key(IconGlyph::ChevronLeft, 1, -1))
        .child(dots)
        .child(key(IconGlyph::ChevronRight, 2, 1))
}
