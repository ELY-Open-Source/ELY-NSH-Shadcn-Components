//! 0322 LedBar: a row of discrete LEDs that light in signal, accent and vermilion zones; the level glides and each LED fades on as it is crossed (reference image 2 status lamps, image 1 zone colors).

use nsh_core::prelude::*;

use crate::{
    Size,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`LedBar`]; `block` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum LedBarVariant {
    /// Square LEDs edge to edge.
    #[default]
    Block,
    /// Round LEDs with gaps.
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
    /// The readout with `{value}` as a percent.
    #[prop(default)]
    pub readout: Prop<SharedString>,
    /// How many LEDs, 4 to 32.
    #[prop(default = 12)]
    pub segments: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LedBarVariant>,
    /// The LED size: 8, 12 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// An LED bar, its LEDs shrinking to the width given; screen readers hear the label and the readout.
#[component]
pub fn LedBar(props: LedBarProps) -> impl IntoElement {
    let full = move || match props.size.get() {
        Size::Small => space::S2,
        Size::Default => space::S3,
        Size::Large => space::S4,
    };
    let fit = signal(None::<f32>);
    let led = move || fit.get().map_or(full().0, |w| w.min(full().0));
    let dot = move || props.variant.get() == LedBarVariant::Dot;
    let level = animated_value(props.value.get_untracked().clamp(0.0, 1.0));
    effect(move || animate(&level, props.value.get().clamp(0.0, 1.0), motion::SLOW, motion::OUT));
    let readout = move || props.readout.get().replace("{value}", &format!("{:.0}", props.value.get().clamp(0.0, 1.0) * 100.0));
    let row = move || {
        let n = props.segments.get().clamp(4, 32) as usize;
        view()
            .flex_row()
            .gap(move || if dot() { space::S1 } else { stroke::HAIRLINE })
            .children((0..n).map(move |i| {
                let at = (i + 1) as f32 / n as f32;
                let ink = move || if at > 0.9 { color::destructive() } else if at > 0.7 { color::accent() } else { color::signal() };
                let glow = level.interpolate(&[at - 1.0 / n as f32, at], &[0.0, 1.0]);
                view()
                    .relative()
                    .w(full())
                    .h(move || px(led()))
                    .flex_shrink(1.0)
                    .min_w(space::S0)
                    .on_layout(move |b: &Bounds<Points>| if i == 0 { fit.set(Some(b.size.width.0)) })
                    .rounded(move || if dot() { radius::PILL } else { radius::NONE })
                    .bg(color::led_off)
                    .child(view().absolute().inset(space::S0).rounded(move || if dot() { radius::PILL } else { radius::NONE }).bg(ink).bind_opacity(&glow))
            }))
            .into_element()
    };
    let bezel = canvas(move || {
        let n = props.segments.get().clamp(4, 32);
        let step = led() + if dot() { space::S1.0 } else { stroke::HAIRLINE.0 };
        let mut p = Painter::new().stroke_color(nsh_core::prelude::color(color::muted_foreground())).line_width(stroke::HAIRLINE.0);
        for i in (0..=n).step_by(4) {
            let x = i as f32 * step - stroke::HAIRLINE.0;
            p = p.begin_path().move_to(x.max(0.0), 0.0).line_to(x.max(0.0), space::S1.0).stroke();
        }
        p
    })
    .h(space::S1)
    .w_full();
    view()
        .accessible(true)
        .role(AccessibilityRole::Image)
        .label(move || SharedString::from(format!("{} {}", props.label.get(), readout())))
        .self_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .gap(space::S1)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S3)
                .child(view().flex_shrink(1.0).min_w(space::S0).p(space::S1).border(stroke::BORDER).border_color(color::foreground).rounded(radius::KEY).child(dynamic(row)).child(bezel))
                .child(typeset(text(readout), text::LABEL).text_color(color::foreground)),
        )
}
