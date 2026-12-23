//! 0122 FormField: a label, a required tick and a marker around any control, with the hint or the error under it (reference image 3 TEXTFIELD STATES).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text::typeset,
        text_field::caption,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`FormField`]; `stacked` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormFieldVariant {
    /// The label over the control.
    #[default]
    Stacked,
    /// The label in a column beside the control on wide screens, over it on narrow ones.
    Inline,
}

/// The props of [`FormField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormFieldProps {
    /// The label, upper case; screen readers name the group by it.
    pub label: Prop<SharedString>,
    /// Help under the control; hidden while there is an error.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The error under the control; empty shows none.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// The marker after the label (required or optional); empty shows none.
    #[prop(default)]
    pub marker: Prop<SharedString>,
    /// The value is required: a vermilion asterisk before the label.
    #[prop(default)]
    pub required: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormFieldVariant>,
    /// The control.
    pub children: Prop<Children>,
}

/// Below this width the inline label goes over the control.
const FOLD: f32 = space::S9.0 * 6.0;

/// A labeled field; an error drops in under a vermilion rail that draws down beside it.
#[component]
pub fn FormField(props: FormFieldProps) -> impl IntoElement {
    let error = move || !props.error.with(|e| e.is_empty());
    let wide = signal(0.0_f32);
    let beside = move || props.variant.get() == FormFieldVariant::Inline && wide.get() >= FOLD;
    let rail = animated_value(0.0);
    effect(move || animate(&rail, if error() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(move || if error() { format!("{}, {}", props.label.get(), props.error.get()) } else { props.label.get().to_string() })
        .w_full()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .style_when(beside, |s| s.flex_row())
        .gap(move || if beside() { space::S4 } else { space::S1 })
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .w(move || if beside() { Length::from(space::S9 * 2.0) } else { Length::Auto })
                .min_h(move || if beside() { space::S6 } else { space::S0 })
                .child(
                    canvas(move || {
                        let (c, r) = (space::S1.0, space::S1.0);
                        let mut p = Painter::new().line_width(stroke::BORDER.0).stroke_color(nsh_core::prelude::color(if props.required.get() { color::accent() } else { AdaptiveColor::TRANSPARENT })).begin_path();
                        for (dx, dy) in [(0.0, r), (r * 0.87, r * 0.5), (r * 0.87, -r * 0.5)] {
                            p = p.move_to(c - dx, c - dy).line_to(c + dx, c + dy);
                        }
                        p.stroke()
                    })
                    .size(space::S2),
                )
                .child(caption(text(props.label).number_of_lines(1)).flex_shrink(1.0))
                .child(dynamic(move || (!props.marker.with(|m| m.is_empty())).then(|| typeset(text(props.marker), text::MICRO).uppercase().text_color(color::muted_foreground)))),
        )
        .child(
            view()
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .min_w(space::S0)
                .flex_row()
                .gap(space::S2)
                .child(view().w(stroke::BORDER).bg(color::destructive).origin_top().bind_transform(TransformKind::ScaleY, &rail))
                .child(
                    view()
                        .flex_grow(1.0)
                        .flex_shrink(1.0)
                        .min_w(space::S0)
                        .gap(space::S1)
                        .child(props.children)
                        .child(dynamic(move || {
                            if error() {
                                let drop = animated_value(0.0);
                                animate(&drop, 1.0, motion::BASE, motion::OUT);
                                Some(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap(space::S1)
                                        .text_color(color::destructive)
                                        .bind_opacity(&drop)
                                        .bind_transform(TransformKind::TranslateY, &drop.interpolate(&[0.0, 1.0], &[-space::S1.0, 0.0]))
                                        .child(icon().glyph(IconGlyph::Alert).variant(IconVariant::Current).size(Size::Small))
                                        .child(typeset(text(props.error), text::BODY).flex_shrink(1.0))
                                        .into_element(),
                                )
                            } else {
                                (!props.hint.with(|h| h.is_empty())).then(|| typeset(text(props.hint), text::BODY).text_color(color::muted_foreground).into_element())
                            }
                        })),
                ),
        )
}
