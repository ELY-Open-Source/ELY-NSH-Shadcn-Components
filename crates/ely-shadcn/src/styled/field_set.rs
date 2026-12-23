//! 0123 FieldSet: related fields under a legend cut into the frame; locked, a hatch slides over them (reference image 3 form blocks, image 6 hatched fills).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    motion::animate,
    styled::{text::typeset, text_field::caption},
    tokens::{color, hatch, motion, radius, space, stroke, text},
};

/// The look of a [`FieldSet`]; `frame` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FieldSetVariant {
    /// A hairline frame with the legend cut into its top edge.
    #[default]
    Frame,
    /// A vermilion rail at the left, the legend over the fields.
    Rail,
}

/// The props of [`FieldSet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FieldSetProps {
    /// The legend, upper case; screen readers name the group by it.
    pub legend: Prop<SharedString>,
    /// A line under the fields; empty shows none.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// The fields take no input: hatched over and dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FieldSetVariant>,
    /// The fields.
    pub children: Prop<Children>,
}

/// A group of fields; locking it draws a hatch across them from the left over `BASE`.
#[component]
pub fn FieldSet(props: FieldSetProps) -> impl IntoElement {
    let (variant, disabled) = (props.variant, props.disabled);
    let frame = move || variant.get() == FieldSetVariant::Frame;
    let lock = animated_value(0.0);
    effect(move || animate(&lock, if disabled.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    let area = signal((0.0_f32, 0.0_f32));
    let paint = |c: AdaptiveColor| nsh_core::prelude::color(c);
    let legend_line = text::LABEL.line_height;
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.legend)
        .disabled(disabled)
        .w_full()
        .pt(move || if frame() { px(legend_line.0 / 2.0) } else { space::S0 })
        .child(
            view()
                .relative()
                .gap(space::S3)
                .pt(move || if frame() { space::S5 } else { space::S0 })
                .pb(move || if frame() { space::S4 } else { space::S0 })
                .px(space::S4)
                .rounded(radius::MICRO)
                .border(move || if frame() { stroke::HAIRLINE } else { space::S0 })
                .border_l(move || if frame() { stroke::HAIRLINE } else { stroke::BORDER })
                .border_color(move || if frame() { color::foreground() } else { color::accent() })
                .on_layout(move |b: &Bounds<Points>| area.set((b.size.width.0, b.size.height.0)))
                .child(dynamic(move || {
                    (!frame()).then(|| caption(text(props.legend).number_of_lines(1)))
                }))
                .child(view().gap(space::S3).opacity(move || if disabled.get() { 0.5_f32 } else { 1.0 }).child(props.children))
                .child(dynamic(move || (!props.note.with(|n| n.is_empty())).then(|| typeset(text(props.note), text::BODY).text_color(color::muted_foreground))))
                .child(
                    canvas(move || {
                        let (w, h) = area.get();
                        let mut p = Painter::new().line_width(hatch::STROKE.0).stroke_color(paint(color::hatch()));
                        let mut x = -h;
                        while x < w {
                            p = p.begin_path().move_to(x, h).line_to(x + h, 0.0).stroke();
                            x += hatch::PITCH.0;
                        }
                        p
                    })
                    .absolute()
                    .inset(space::S0)
                    .pointer_events(PointerEvents::None)
                    .origin_left()
                    .bind_transform(TransformKind::ScaleX, &lock),
                ),
        )
        .child(dynamic(move || {
            frame().then(|| {
                view()
                    .absolute()
                    .top(space::S0)
                    .left(space::S3)
                    .flex_row()
                    .items_center()
                    .gap(space::S1)
                    .px(space::S1)
                    .bg(color::background)
                    .child(view().size(space::S2).bg(move || if disabled.get() { color::disabled() } else { color::accent() }))
                    .child(caption(text(props.legend).number_of_lines(1)))
            })
        }))
}
