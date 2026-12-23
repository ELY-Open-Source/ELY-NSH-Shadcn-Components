//! 0158 Comparison: products side by side on feature rows, one marked recommended, one picked (reference image 1 spec plate, image 7 ORDERBOOKLADDER).

use nsh_core::{AccessibilityState, KeyEvent, TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`Comparison`]; `table` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ComparisonVariant {
    /// One framed table, the recommended column ruled in vermilion.
    #[default]
    Table,
    /// Each product a framed column with its own feature labels.
    Columns,
}

/// The props of [`Comparison`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComparisonProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The product names.
    #[prop(default)]
    pub products: Prop<Vec<SharedString>>,
    /// The feature names, one row each.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// The cells: one row per feature, one text per product.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// The tag over the recommended product.
    #[prop(default)]
    pub recommended: Prop<SharedString>,
    /// The recommended product's index.
    #[prop(default)]
    pub pick: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ComparisonVariant>,
}

/// What a [`Comparison`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComparisonEvent {
    /// A product was chosen: its index.
    Select(u32),
}

/// A comparison: the chosen product's column fills muted from the top down.
#[component]
pub fn Comparison(props: ComparisonProps, cx: Scope<ComparisonEvent>) -> impl IntoElement {
    let chosen = signal(None::<usize>);
    let columns = move || props.variant.get() == ComparisonVariant::Columns;
    let cell = move |f: usize, p: usize| props.values.with(|v| v.get(f).and_then(|row| row.get(p)).cloned().unwrap_or_default());
    let feature = move |f: usize| props.features.with(|t| t.get(f).cloned().unwrap_or_default());
    let product = move |p: usize| {
        let on = move || chosen.get() == Some(p);
        let best = move || props.pick.get() as usize == p;
        let fill = animated_value(0.0);
        effect(move || animate(&fill, if on() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        let name = move || props.products.with(|t| t.get(p).cloned().unwrap_or_default());
        let rows = props.features.with(Vec::len);
        view()
            .relative()
            .flex_1()
            .basis(space::S0)
            .min_w(size::CONTROL * 3.0)
            .border_l(stroke::HAIRLINE)
            .border(move || if best() { stroke::BORDER } else { space::S0 })
            .border_color(move || if best() { color::accent() } else { color::border() })
            .child(view().absolute().inset(space::S0).bg(color::muted).origin_top().bind_transform(TransformKind::ScaleY, &fill))
            .child(
                state_transition(view())
                    .accessible(true)
                    .role(AccessibilityRole::Radio)
                    .label(move || if best() { format!("{} {}", name(), props.recommended.get()) } else { name().to_string() })
                    .accessibility_state(move || AccessibilityState { checked: Some(if on() { nsh_core::Checked::True } else { nsh_core::Checked::False }), ..AccessibilityState::default() })
                    .on_press(move || {
                        chosen.set(Some(p));
                        cx.emit(ComparisonEvent::Select(p as u32));
                    })
                    .min_h(touch_height(size::CONTROL_LARGE))
                    .justify_center()
                    .items_center()
                    .gap(space::S1)
                    .p(space::S2)
                    .border_b(stroke::BORDER)
                    .border_color(color::foreground)
                    .hover(|s| s.bg(color::muted))
                    .focus_visible(|s| s.bg(color::muted))
                    .child(typeset(text(props.recommended), text::MICRO).uppercase().px(space::S1).bg(color::accent).text_color(color::accent_foreground).style_when(move || !best(), |s| s.hidden()))
                    .child(typeset(text(name), text::LABEL).uppercase().number_of_lines(1).text_color(color::foreground)),
            )
            .children((0..rows).map(move |f| {
                view()
                    .min_h(size::CONTROL)
                    .justify_center()
                    .items_center()
                    .px(space::S2)
                    .py(space::S1)
                    .border_b(stroke::HAIRLINE)
                    .border_color(color::border)
                    .child(typeset(text(move || feature(f)), text::MICRO).uppercase().text_color(color::muted_foreground).style_when(move || !columns(), |s| s.hidden()))
                    .child(typeset(text(move || cell(f, p)), text::BODY).text_center().text_color(color::foreground))
            }))
    };
    let names = view()
        .flex_1()
        .basis(space::S0)
        .min_w(size::CONTROL * 3.0)
        .style_when(columns, |s| s.hidden())
        .child(view().min_h(touch_height(size::CONTROL_LARGE)).border_b(stroke::BORDER).border_color(color::foreground))
        .children((0..props.features.with(Vec::len)).map(move |f| typeset(text(move || feature(f)), text::LABEL).uppercase().min_h(size::CONTROL).px(space::S2).py(space::S2).border_b(stroke::HAIRLINE).border_color(color::border).text_color(color::foreground)));
    let on_key = move |e: &KeyEvent| {
        let count = props.products.with(Vec::len);
        let next = match (e.key.as_ref(), chosen.get_untracked()) {
            ("ArrowRight", Some(p)) if p + 1 < count => p + 1,
            ("ArrowLeft", Some(p)) if p > 0 => p - 1,
            ("ArrowRight" | "ArrowLeft", None) if count > 0 => 0,
            _ => return,
        };
        chosen.set(Some(next));
        cx.emit(ComparisonEvent::Select(next as u32));
    };
    scroll().horizontal().w_full().child(
        view()
            .accessible(true)
            .role(AccessibilityRole::Radiogroup)
            .label(props.label)
            .on_key_down(on_key)
            .flex_row()
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(color::card)
            .overflow_hidden()
            .child(names)
            .child(dynamic(move || view().flex_row().flex_grow(move || props.products.with(Vec::len) as f32).basis(space::S0).children((0..props.products.with(Vec::len)).map(product)))),
    )
}
