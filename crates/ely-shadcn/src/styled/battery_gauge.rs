//! 0327 BatteryGauge: a battery with its charge in five cells or one bar, the charge in words and whether it charges or runs low.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        icon::{IconGlyph, icon},
        look::says,
        stat_card::spoken,
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`BatteryGauge`]; `cells` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BatteryGaugeVariant {
    /// Five cells.
    #[default]
    Cells,
    /// One bar.
    Bar,
}

/// The props of [`BatteryGauge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BatteryGaugeProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The charge, 0 to 1; under 0.2 it is low unless it charges.
    #[prop(default)]
    pub value: Prop<f32>,
    /// It is charging.
    #[prop(default)]
    pub charging: Prop<bool>,
    /// The word while it charges, the word while it is low, then the charge: `{value}` is in percent.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<BatteryGaugeVariant>,
    /// The battery's width: 48, 64 or 96 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The cells of a battery.
const CELLS: usize = 5;

/// The charge under which it is low.
const LOW: f32 = 0.2;

/// The height of a battery to its width.
const SHAPE: f32 = 0.45;

/// The room between the case and what is in it.
const INSET: Points = space::S0_5;

/// How strongly the part that charges next shines at its brightest.
const NEXT: f32 = 0.5;

/// The width of the battery at `size`.
fn width(size: Size) -> f32 {
    match size {
        Size::Small => space::S12.0,
        Size::Default => space::S16.0,
        Size::Large => space::S16.0 + space::S8.0,
    }
}

/// A charge glides to its new level, and the cell that fills next breathes while it charges; screen readers hear the label, the charge and the word.
#[component]
pub fn BatteryGauge(props: BatteryGaugeProps) -> impl IntoElement {
    let word = move |i: usize| props.labels.with(|l| l.get(i).filter(|w| says(w)).cloned().unwrap_or_default());
    let charge = move || props.value.get().max(0.0).min(1.0);
    let charging = move || props.charging.get();
    let low = move || charge() < LOW && !charging();
    let level = animated_value(untracked(charge));
    effect(move || animate(&level, charge(), motion::EMPHASIS, motion::OUT));
    let breath = animated_value(0.0);
    effect(move || {
        if charging() && !reduce_motion() {
            breath.keyframes([Keyframe::new(0.0), Keyframe::new(NEXT), Keyframe::new(0.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            breath.set(if charging() { NEXT } else { 0.0 });
        }
    });
    let tone = move || match (low(), charging()) {
        (true, _) => color::destructive(),
        (_, true) => color::success(),
        _ => color::primary(),
    };
    let next = computed(move || ((charge() * CELLS as f32).floor() as usize).min(CELLS - 1));
    let inside = dynamic(move || {
        let inner = width(props.size.get()) - (INSET + stroke::BORDER).0 * 2.0;
        let ground = view().size_full().flex_row().gap(stroke::BORDER).overflow_hidden().rounded(space::S0_5);
        if props.variant.get() == BatteryGaugeVariant::Bar {
            let fill = view().absolute().inset(space::S0).bg(tone).bind_transform(TransformKind::TranslateX, &level.interpolate(&[0.0, 1.0], &[-inner, 0.0]));
            let glow = view().absolute().inset(space::S0).bg(tone).bind_opacity(&breath.mul(NEXT));
            return ground.child(view().flex_1().bg(color::muted)).child(glow).child(fill);
        }
        let cell = move |i: usize| {
            let (from, to) = (i as f32 / CELLS as f32, (i + 1) as f32 / CELLS as f32);
            view()
                .flex_1()
                .overflow_hidden()
                .bg(color::muted)
                .child(dynamic(move || (charging() && next.get() == i).then(|| view().absolute().inset(space::S0).bg(tone).bind_opacity(&breath))))
                .child(view().absolute().inset(space::S0).bg(tone).bind_transform(TransformKind::TranslateX, &level.interpolate(&[from, to], &[-inner / CELLS as f32, 0.0])))
        };
        ground.children((0..CELLS).map(cell))
    });
    let case = view()
        .w(move || px(width(props.size.get())))
        .h(move || px(width(props.size.get()) * SHAPE))
        .p(INSET)
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(color::muted_foreground)
        .child(inside);
    let knob = view().w(space::S0_5).h(move || px(width(props.size.get()) * SHAPE / 3.0)).rounded_r(radius::SM).bg(color::muted_foreground);
    let battery = view().flex_row().flex_shrink_0().items_center().gap(stroke::BORDER).child(case).child(knob);
    let readout = move || SharedString::from(word(2).replace("{value}", &format!("{:.0}", charge() * 100.0)));
    let state = move || match (charging(), low()) {
        (true, _) => word(0),
        (_, true) => word(1),
        _ => SharedString::default(),
    };
    let mark = dynamic(move || {
        let glyph = match (charging(), low()) {
            (true, _) => Some(IconGlyph::Flash),
            (_, true) => Some(IconGlyph::Warning),
            _ => None,
        };
        glyph.map(|glyph| view().text_color(tone).child(icon().glyph(glyph).size(Size::Small)))
    });
    let line = dynamic(move || (!state().is_empty()).then(|| typeset(text(state).number_of_lines(1), text::CAPTION).text_color(move || if low() { color::destructive() } else { color::muted_foreground() })));
    let reading = view().flex_row().items_center().gap(space::S1).child(typeset(text(readout).number_of_lines(1), text::LABEL).flex_shrink(1.0).tabular_nums().text_color(color::foreground).style_when(move || word(2).is_empty(), |s| s.hidden())).child(mark);
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(spoken([props.label.get(), readout(), state()])))
        .flex_row()
        .items_center()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .gap(space::S3)
        .child(battery)
        .child(view().flex_shrink(1.0).min_w(space::S0).style_when(move || word(2).is_empty() && !charging() && !low(), |s| s.hidden()).child(reading).child(line))
}
