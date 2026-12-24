//! 0322 LedBar: a level in a row of lights that fade on as it passes them, its louder zones marked under the row.

use nsh_core::prelude::*;

use crate::{
    Size,
    motion::animate,
    styled::{look::says, text::typeset},
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`LedBar`]; `block` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LedBarVariant {
    /// Square lights close together.
    #[default]
    Block,
    /// Round lights apart.
    Dot,
}

/// The props of [`LedBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LedBarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The level, 0 to 1.
    #[prop(default)]
    pub value: Prop<f32>,
    /// The words after the lights: `{value}` is the level in percent; empty shows none.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// How many lights it has, 4 to 32.
    #[prop(default = 12)]
    pub segments: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LedBarVariant>,
    /// The lights' side where there is room: 8, 12 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The shares of the row above which a light is in the high and in the top zone.
const ZONES: [f32; 2] = [0.7, 0.9];

/// The widest the words after the lights get.
const READOUT: Points = Points(space::S16.0 * 2.0);

/// The side of a light at `size`.
fn side(size: Size) -> Points {
    match size {
        Size::Small => space::S2,
        Size::Default => space::S3,
        Size::Large => space::S4,
    }
}

/// The lights shrink to the width given; screen readers hear the label and the level.
#[component]
pub fn LedBar(props: LedBarProps) -> impl IntoElement {
    let count = move || props.segments.get().clamp(4, 32) as usize;
    let held = move || props.value.get().max(0.0).min(1.0);
    let dot = move || props.variant.get() == LedBarVariant::Dot;
    let level = animated_value(untracked(held));
    effect(move || animate(&level, held(), motion::BASE, motion::OUT));
    let percent = move || SharedString::from(props.readout.with(|r| r.replace("{value}", &format!("{:.0}", held() * 100.0))));
    let row = dynamic(move || {
        let count = count();
        let light = move |i: usize| {
            let (from, to) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
            let zone = |at: f32| ZONES.iter().filter(|&&z| at > z).count();
            let tone = [color::primary, color::warning, color::destructive][zone(to)];
            let corner = move || if dot() { radius::FULL } else { space::S0_5 };
            // The first light of a louder zone carries its mark.
            let mark = (i > 0 && zone(to) > zone(from)).then(|| view().absolute().bottom(-space::S2).left(space::S0).right(space::S0).h(stroke::LINE).rounded(radius::FULL).bg(tone));
            // The gap belongs to the light before it, so that both shrink together.
            let gap = move || if i + 1 == count { space::S0 } else if dot() { space::S1_5 } else { space::S0_5 };
            let lamp = view()
                .w(move || relative(side(props.size.get()).0 / (side(props.size.get()) + gap()).0))
                .aspect_square()
                .child(view().absolute().inset(space::S0).rounded(corner).bg(color::input))
                .child(view().absolute().inset(space::S0).rounded(corner).bg(tone).bind_opacity(&level.interpolate(&[from, to], &[0.0, 1.0])))
                .child(mark);
            view().w(move || side(props.size.get()) + gap()).flex_shrink(1.0).min_w(space::S0).child(lamp)
        };
        view().flex_row().flex_shrink(1.0).min_w(space::S0).children((0..count).map(light))
    });
    let readout = dynamic(move || {
        let style = text::LABEL;
        props.readout.with(|r| says(r)).then(|| typeset(text(percent).number_of_lines(1), style).max_w(READOUT).tabular_nums().text_color(color::foreground))
    });
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), percent()).trim().to_string()))
        .flex_row()
        .items_center()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .gap(space::S3)
        .child(row)
        .child(readout)
}
