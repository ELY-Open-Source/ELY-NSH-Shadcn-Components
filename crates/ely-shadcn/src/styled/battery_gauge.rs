//! 0327 BatteryGauge: a five-cell battery outline; cells light with the charge, a chase sweeps the dark cells while charging, and the last cell blinks vermilion when low (reference image 2 status lamps, image 1 rails).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`BatteryGauge`]; `cells` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BatteryGaugeVariant {
    /// Five separate cells.
    #[default]
    Cells,
    /// One continuous bar.
    Bar,
}

/// The props of [`BatteryGauge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BatteryGaugeProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The charge, 0 to 1.
    #[prop(default)]
    pub value: Prop<f32>,
    /// Whether the battery is charging.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// The charging caption, the low caption and the readout with `{value}` as a percent.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BatteryGaugeVariant>,
    /// The body width: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Cells in the body.
const CELLS: usize = 5;
/// The charge under which the gauge warns.
const LOW: f32 = 0.2;

/// A battery gauge; screen readers hear the label, the readout and the state caption.
#[component]
pub fn BatteryGauge(props: BatteryGaugeProps) -> impl IntoElement {
    let wide = move || match props.size.get() {
        Size::Small => space::S12.0 + space::S4.0,
        Size::Default => space::S16.0,
        Size::Large => space::S16.0 * 1.5,
    };
    let bar = move || props.variant.get() == BatteryGaugeVariant::Bar;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let charge = move || props.value.get().clamp(0.0, 1.0);
    let low = move || charge() < LOW && !props.charging.get();
    let level = animated_value(untracked(charge));
    effect(move || animate(&level, charge(), motion::SLOW, motion::OUT));
    let (chase, blink) = (animated_value(0.0), animated_value(1.0));
    effect(move || {
        if props.charging.get() && !reduce_motion() {
            chase.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::HOLD).easing(motion::LINEAR).infinite());
        } else {
            chase.stop();
            chase.set(0.0);
        }
    });
    effect(move || {
        if low() && !reduce_motion() {
            blink.keyframes([Keyframe::new(1.0), Keyframe::at(0.5, 0.2), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::steps(2)).infinite());
        } else {
            blink.stop();
            blink.set(1.0);
        }
    });
    let readout = move || word(2).replace("{value}", &format!("{:.0}", charge() * 100.0));
    let state = move || if props.charging.get() { word(0) } else if low() { word(1) } else { SharedString::default() };
    let cells = move || {
        let n = if bar() { 1 } else { CELLS };
        let inner = wide() - stroke::BORDER.0 * 4.0;
        view()
            .flex_row()
            .flex_1()
            .gap(stroke::BORDER)
            .children((0..n).map(move |i| {
                let (from, to) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                let ink = move || if low() { color::destructive() } else { color::success() };
                let sweep = chase.interpolate(&[from, (from + to) / 2.0, to], &[0.0, 0.6, 0.0]);
                view()
                    .relative()
                    .flex_1()
                    .bg(color::muted)
                    .overflow_hidden()
                    .child(view().absolute().inset(space::S0).bg(ink).bind_opacity(&level.interpolate(&[from, to], &[if bar() { 1.0 } else { 0.0 }, 1.0])).bind_transform(TransformKind::TranslateX, &level.interpolate(&[0.0, 1.0], &[if bar() { -inner } else { 0.0 }, 0.0])))
                    .child(view().absolute().inset(space::S0).bg(color::success).bind_opacity(&sweep))
                    .child(view().absolute().inset(space::S0).bg(color::card).bind_opacity(&blink.interpolate(&[0.2, 1.0], &[if i == 0 { 0.7 } else { 0.0 }, 0.0])))
            }))
            .into_element()
    };
    let bolt = canvas(move || {
        let h = wide() * 0.4;
        let w = h * 0.5;
        Painter::new()
            .fill_color(nsh_core::prelude::color(if props.charging.get() { color::primary() } else { color::muted() }))
            .begin_path()
            .move_to(w * 0.6, 0.0)
            .line_to(0.0, h * 0.56)
            .line_to(w * 0.45, h * 0.56)
            .line_to(w * 0.35, h)
            .line_to(w, h * 0.42)
            .line_to(w * 0.55, h * 0.42)
            .close_path()
            .fill()
    })
    .w(move || px(wide() * 0.2))
    .h(move || px(wide() * 0.4));
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(format!("{} {} {}", props.label.get(), readout(), state()).trim().to_string()))
        .flex_row()
        .items_center()
        .self_start()
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .items_center()
                .child(view().flex_row().w(move || px(wide())).h(move || px(wide() * 0.48)).p(stroke::BORDER).gap(stroke::BORDER).rounded(radius::SM).border(stroke::BORDER).border_color(color::foreground).child(dynamic(cells)))
                .child(view().w(space::S1).h(move || px(wide() * 0.2)).bg(color::foreground).rounded(radius::SM)),
        )
        .child(bolt)
        .child(
            view()
                .gap(space::S0)
                .child(typeset(text(readout), text::LABEL).text_color(color::foreground))
                .child(typeset(text(state), text::CAPTION).text_color(move || if low() { color::destructive() } else { color::muted_foreground() })),
        )
}
