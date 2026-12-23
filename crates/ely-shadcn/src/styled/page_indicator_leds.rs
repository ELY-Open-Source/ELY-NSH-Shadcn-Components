//! 0359 PageIndicatorLeds: a row of round panel LEDs between page keys; a page change runs a chase through the LEDs between the old and the new page on the render thread, and when there are more pages than LEDs the edge LED blinks toward the hidden ones (reference image 2 status lamps, image 4 transport keys).

use nsh_core::{keymap::When, prelude::*};

use crate::{
    Size,
    motion::{animate, state_transition},
    styled::{
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
    },
    tokens::{color, motion, radius, space, stroke},
};

/// The lamp color of a [`PageIndicatorLeds`]; `signal` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PageIndicatorLedsVariant {
    /// Signal-green lamps.
    #[default]
    Signal,
    /// Vermilion lamps.
    Accent,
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
    /// The LED name with `{n}` and `{total}`, and the previous and next key names.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The lamp color.
    #[prop(default)]
    pub variant: Prop<PageIndicatorLedsVariant>,
    /// The LED diameter: 8, 12 or 16 pt.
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

/// LEDs on the row.
const LEDS: usize = 8;

/// Page LEDs: the keys step pages; with a key focused the arrows step too.
#[component]
pub fn PageIndicatorLeds(props: PageIndicatorLedsProps, cx: Scope<PageIndicatorLedsEvent>) -> impl IntoElement {
    let side = move || match props.size.get() {
        Size::Small => space::S2,
        Size::Default => space::S3,
        Size::Large => space::S4,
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
    let edges = (animated_value(0.0), animated_value(0.0));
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
        let (left, right) = edges;
        for (edge, more) in [(left, base > 0), (right, base + shown() < total())] {
            if more && !reduce_motion() {
                edge.keyframes([Keyframe::at(0.0, 0.0), Keyframe::at(0.5, 0.6), Keyframe::at(1.0, 0.0)], KeyframeTiming::new(motion::PULSE).easing(motion::LINEAR).infinite());
            } else {
                edge.stop();
                edge.set(0.0);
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
        PageIndicatorLedsVariant::Signal => color::signal(),
        PageIndicatorLedsVariant::Accent => color::accent(),
    };
    let led = move |k: usize| {
        let (left, right) = edges;
        let rim = if k == 0 { Some(left) } else if k == LEDS - 1 { Some(right) } else { None };
        view()
            .accessible(true)
            .label(move || SharedString::from(word(0).replace("{n}", &(first() + k + 1).to_string()).replace("{total}", &total().to_string())))
            .accessibility_state(move || AccessibilityState { selected: page.get() == first() + k, ..AccessibilityState::default() })
            .relative()
            .size(side)
            .rounded(radius::PILL)
            .border(stroke::HAIRLINE)
            .border_color(color::foreground)
            .bg(color::led_off)
            .child(view().absolute().inset(space::S0).rounded(radius::PILL).bg(tone).bind_opacity(&lamps[k]))
            .children(rim.map(|r| view().absolute().inset(px(-stroke::BORDER.0)).rounded(radius::PILL).border(stroke::HAIRLINE).border_color(tone).bind_opacity(&r)))
    };
    let key = move |glyph: IconGlyph, name: usize, by: i32| icon_button().glyph(glyph).label(Prop::bind(move || word(name))).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || go(by));
    let now = move || SharedString::from(word(0).replace("{n}", &(page.get() + 1).to_string()).replace("{total}", &total().to_string()));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .flex_row()
        .self_start()
        .items_center()
        .gap(space::S2)
        .child(key(IconGlyph::Previous, 1, -1))
        .child(
            state_transition(view())
                .role(AccessibilityRole::Adjustable)
                .focusable(true)
                .label(props.label)
                .accessibility_value(move || Some(nsh_core::AccessibilityValue { min: Some(1.0), max: Some(total() as f32), now: Some((page.get() + 1) as f32), text: Some(now().to_string().into()), ..Default::default() }))
                .on_focus(move || focused.set(true))
                .on_blur(move || focused.set(false))
                .p(space::S1)
                .rounded(radius::KEY)
                .border(stroke::FOCUS)
                .border_color(AdaptiveColor::TRANSPARENT)
                .focus_visible(|s| s.border_color(color::ring))
                .child(dynamic(move || view().flex_row().items_center().gap(space::S2).children((0..shown()).map(led)).into_element())),
        )
        .child(key(IconGlyph::Next, 2, 1))
}
