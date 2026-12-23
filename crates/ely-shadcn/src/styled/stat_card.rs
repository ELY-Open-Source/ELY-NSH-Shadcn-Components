//! 0156 StatCard: one reading with its change and a trace of its recent values (reference image 4 readouts, image 8 oscilloscope trace).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{icon::{IconGlyph, icon}, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`StatCard`]; `plate` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StatCardVariant {
    /// Ink on a framed card plate.
    #[default]
    Plate,
    /// Bone on an ink plate.
    Ink,
}

/// The props of [`StatCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatCardProps {
    /// What the reading is, upper case.
    pub label: Prop<SharedString>,
    /// The reading with its unit.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The change, signed (`+4.2%`, `-0.8 PS`); empty shows none.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// What screen readers hear for a rise; `{delta}` is the change.
    #[prop(default)]
    pub up: Prop<SharedString>,
    /// What screen readers hear for a fall; `{delta}` is the change.
    #[prop(default)]
    pub down: Prop<SharedString>,
    /// What the change is measured against.
    #[prop(default)]
    pub period: Prop<SharedString>,
    /// Recent values, oldest first, drawn as a trace; fewer than two draw none.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StatCardVariant>,
}

/// A reading plate: a new value sweeps a vermilion rule under it, the trace ends on a vermilion dot.
#[component]
pub fn StatCard(props: StatCardProps) -> impl IntoElement {
    let ink = move || props.variant.get() == StatCardVariant::Ink;
    let face = move || if ink() { color::background() } else { color::foreground() };
    let quiet = move || if ink() { color::background() } else { color::muted_foreground() };
    let falling = move || props.delta.with(|d| d.trim_start().starts_with('-'));
    let sweep = animated_value(1.0);
    effect(move || {
        props.value.with(|_| ());
        if !reduce_motion() {
            sweep.set(0.0);
            animate(&sweep, 1.0, motion::SLOW, motion::OUT);
        }
    });
    let wide = signal(0.0_f32);
    let said = move || {
        let change = props.delta.get();
        let moved = if change.is_empty() { String::new() } else { (if falling() { props.down.get() } else { props.up.get() }).replace("{delta}", &change) };
        format!("{} {} {} {}", props.label.get(), props.value.get(), moved, props.period.get()).trim_end().to_string()
    };
    let trace = canvas(move || {
        let (w, h) = (wide.get(), size::CONTROL.0);
        let points = props.trend.get();
        let mut p = Painter::new().line_width(stroke::ICON.0).stroke_color(nsh_core::prelude::color(face())).begin_path();
        if points.len() < 2 || w <= 0.0 {
            return p;
        }
        let (lo, hi) = points.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
        let span = (hi - lo).max(f32::EPSILON);
        let at = |i: usize, v: f32| (w * i as f32 / (points.len() - 1) as f32, h - (v - lo) / span * (h - stroke::BORDER.0) - stroke::HAIRLINE.0);
        for (i, v) in points.iter().enumerate() {
            let (x, y) = at(i, *v);
            p = if i == 0 { p.move_to(x, y) } else { p.line_to(x, y) };
        }
        let (x, y) = at(points.len() - 1, points[points.len() - 1]);
        p.stroke().fill_color(nsh_core::prelude::color(color::accent())).begin_path().rect(bounds(point(px(x) - stroke::BORDER, px(y) - stroke::BORDER), nsh_core::prelude::size(stroke::BORDER * 2.0, stroke::BORDER * 2.0))).fill()
    })
    .w_full()
    .h(size::CONTROL)
    .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
    .style_when(move || props.trend.with(|t| t.len() < 2), |s| s.hidden());
    view()
        .accessible(true)
        .label(said)
        .w_full()
        .gap(space::S2)
        .p(space::S4)
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(move || if ink() { color::foreground() } else { color::card() })
        .child(typeset(text(props.label), text::LABEL).uppercase().number_of_lines(1).text_color(quiet))
        .child(
            view()
                .self_start()
                .child(typeset(text(props.value), text::READOUT).text_color(face))
                .child(view().h(stroke::BORDER).bg(color::accent).origin_left().bind_transform(TransformKind::ScaleX, &sweep)),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .style_when(move || props.delta.with(|d| d.is_empty()), |s| s.hidden())
                .child(view().rotate(move || Radians(if falling() { std::f32::consts::FRAC_PI_2 } else { -std::f32::consts::FRAC_PI_2 })).text_color(color::accent).child(icon().glyph(IconGlyph::Play).size(Size::Small)))
                .child(typeset(text(props.delta), text::LABEL).text_color(face))
                .child(typeset(text(props.period), text::MICRO).uppercase().text_color(quiet)),
        )
        .child(trace)
}
