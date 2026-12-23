//! 0058 ScrubbableNumber: a large number changed by dragging it sideways, a ruler sliding along under it.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_slop,
    behavior::dial::Dial,
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        look::{dimmed, raised, ringed},
        number_field::NumberRange,
        text::typeset,
        text_field::{caption, hint_line},
    },
    tokens::{color, radius, shadow, size, space, stroke, text},
};

/// The props of [`ScrubbableNumber`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrubbableNumberProps {
    /// The label above the box; screen readers name the control by it.
    pub label: Prop<SharedString>,
    /// A line under the box; empty shows nothing.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The number; the control keeps where it was dragged until the app sets another.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The bounds and step.
    #[prop(default)]
    pub range: Prop<NumberRange>,
    /// The readout: `{value}` is the number.
    #[prop(default)]
    pub format: Prop<SharedString>,
    /// The size of the number: 18, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No dragging or stepping.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ScrubbableNumber`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrubbableNumberEvent {
    /// A drag ended, a key or a button stepped it: the number.
    Change(f64),
}

/// The gaps between the ruler's ticks, every fourth tick a long one.
const TICKS: usize = 32;

/// The drag length of the whole range, the length of the ruler, in points.
const SPAN: f32 = space::S2.0 * TICKS as f32;

/// Reads where `travel` is into `live` on every frame while `dragging`.
fn follow(travel: AnimatedValue, dragging: Signal<bool>, live: Signal<Option<f32>>) {
    request_animation_frame(move |_| {
        spawn(async move {
            let at = travel.value().await;
            if dragging.get_untracked() {
                live.set(Some(at));
                follow(travel, dragging, live);
            }
        });
    });
}

/// A drag anywhere on the box scrubs the number, the ruler and the readout following; Left / Right, Page Up / Down, Home and End step it.
#[component]
pub fn ScrubbableNumber(props: ScrubbableNumberProps, cx: Scope<ScrubbableNumberEvent>) -> impl IntoElement {
    let disabled = props.disabled;
    let number = signal(props.value.get_untracked());
    effect(move || number.set(props.value.get()));
    let bound = move |pick: fn(&NumberRange) -> f64| Prop::from(computed(move || props.range.with(pick) as f32));
    let held = move |v: f64| {
        props.range.with(|r| {
            let snapped = if r.step > 0.0 { r.min + ((v - r.min) / r.step).round() * r.step } else { v };
            snapped.clamp(r.min, r.max)
        })
    };
    // The dial gets the number already snapped, so that it, the readout and the buttons agree.
    let dial = Dial::new(Prop::from(computed(move || held(number.get()) as f32)), bound(|r| r.min), bound(|r| r.max), bound(|r| r.step), SPAN, false);
    let (dragging, live) = (signal(false), signal(None::<f32>));
    let now = move || match live.get() {
        Some(at) => held(props.range.with(|r| r.min + (at / SPAN) as f64 * (r.max - r.min))),
        None => held(number.get()),
    };
    let take = move |v: f64| {
        dragging.set(false);
        live.set(None);
        number.set(held(v));
        cx.emit(ScrubbableNumberEvent::Change(held(v)));
    };
    let step = move |up: bool| {
        let button = view()
            .accessibility_elements_hidden(true)
            .focusable(false)
            .disabled(disabled)
            .on_press(move || take(held(number.get_untracked()) + props.range.with(|r| if up { r.step } else { -r.step })))
            .hit_slop(touch_slop(nsh_core::Size::new(size::CONTROL_SMALL, size::CONTROL_SMALL)))
            .size(size::CONTROL_SMALL)
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .text_color(color::muted_foreground)
            .hover(|s| s.bg(color::accent).text_color(color::accent_foreground))
            .child(icon().glyph(if up { IconGlyph::Plus } else { IconGlyph::Minus }).size(Size::Small));
        state_transition(button)
    };
    let ticks = (0..=TICKS).map(|i| {
        let long = i % 4 == 0;
        view().w(stroke::BORDER).h(if long { space::S2 } else { space::S1 }).bg(if long { color::muted_foreground } else { color::input })
    });
    let ruler = view()
        .w_full()
        .h(space::S3)
        .overflow_hidden()
        .mask_linear(deg(90.0), || {
            let (clear, full) = (nsh_core::prelude::color(AdaptiveColor::TRANSPARENT), nsh_core::prelude::color(color::foreground()));
            [clear, full, full, clear].map(ColorStop::from).to_vec()
        })
        .child(
            view()
                .absolute()
                .left(relative(0.5))
                .bottom(space::S0)
                .w(px(SPAN))
                .flex_row()
                .justify_between()
                .items_end()
                .bind_translate_x(&dial.travel.interpolate(&[0.0, SPAN], &[0.0, -SPAN]))
                .children(ticks.collect::<Vec<_>>()),
        )
        .child(view().absolute().left(relative(0.5)).top(space::S0).bottom(space::S0).w(stroke::LINE).rounded(radius::FULL).translate_x(relative(-0.5)).bg(color::primary));
    let readout = dynamic(move || {
        let face = match props.size.get() {
            Size::Small => text::H3,
            Size::Default => text::STAT,
            Size::Large => text::STAT_LARGE,
        };
        typeset(text(move || SharedString::from(props.format.with(|f| f.replace("{value}", &props.range.with(|r| r.show(now())))))).number_of_lines(1), face).tabular_nums().text_color(color::foreground)
    });
    let scrub = view()
        .w_full()
        .max_w(px(SPAN) + size::CONTROL * 2.0)
        .flex_row()
        .items_center()
        .p(space::S2)
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(color::input)
        .bg(raised)
        .shadow(shadow::XS)
        .cursor(Cursor::EwResize)
        .on_pan_start(move |_: &PanEvent| {
            dragging.set(true);
            follow(dial.travel, dragging, live);
        })
        .focus_visible(ringed)
        .disabled_style(dimmed)
        .child(step(false))
        .child(view().flex_1().items_center().gap(space::S1).child(readout).child(ruler))
        .child(step(true));
    view()
        .gap(space::S2)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(state_transition(dial.control(scrub, props.label, disabled, move |_| props.range.with(|r| r.show(held(number.get()))), move |v| take(v as f64))))
        .child(dynamic(move || (!props.hint.with(|h| h.is_empty())).then(|| hint_line(text(props.hint), Prop::from(false)))))
}
