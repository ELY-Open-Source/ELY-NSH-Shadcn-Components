//! 0148 DescriptionList: terms and their details on leader rules, set in one after another (reference image 1 spec plate, image 7 ORDERBOOKLADDER).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    styled::text::typeset,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`DescriptionList`]; `rows` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DescriptionListVariant {
    /// The term left, its detail right, joined by a hairline.
    #[default]
    Rows,
    /// The term in micro type over its detail, in cells two across when wide.
    Cells,
}

/// The props of [`DescriptionList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionListProps {
    /// The heading, upper case; empty shows none.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The terms.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// The details, one per term.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DescriptionListVariant>,
}

/// The width at which cells go two across.
const FOLD: f32 = space::S9.0 * 6.0;

/// A spec plate of term and detail pairs; each pair slides in after the one above it.
#[component]
pub fn DescriptionList(props: DescriptionListProps) -> impl IntoElement {
    let cells = move || props.variant.get() == DescriptionListVariant::Cells;
    let wide = signal(0.0_f32);
    let pair = move |term: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let detail = move || props.details.with(|d| d.get(index.get()).cloned().unwrap_or_default());
        let shown = animated_value(0.0);
        if reduce_motion() {
            shown.set(1.0);
        } else {
            shown.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST * index.get_untracked() as f32).easing(motion::OUT));
        }
        view()
            .accessible(true)
            .label(move || format!("{} {}", term.get(), detail()))
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(space::S2)
            .py(space::S2)
            .px(move || if cells() { space::S3 } else { space::S0 })
            .w(move || Length::from(relative(if cells() && wide.get() >= FOLD { 0.5 } else { 1.0 })))
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .style_when(cells, |s| s.flex_col().items_start())
            .bind_opacity(&shown)
            .bind_transform(TransformKind::TranslateY, &shown.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0]))
            .child(typeset(text(term), text::LABEL).uppercase().flex_shrink(1.0).max_w(relative(1.0)).text_color(color::muted_foreground).style_when(cells, |s| s.text_size(text::MICRO.size)))
            .child(view().flex_1().min_w(space::S2).h(stroke::HAIRLINE).bg(color::border).style_when(cells, |s| s.hidden()))
            .child(typeset(text(detail), text::INPUT).text_right().flex_shrink(1.0).min_w(auto()).max_w(relative(1.0)).text_color(color::foreground))
    };
    view()
        .w_full()
        .gap(space::S2)
        .child(dynamic(move || (!props.title.with(|t| t.is_empty())).then(|| typeset(text(props.title), text::TITLE).uppercase().text_color(color::foreground))))
        .child(
            view()
                .accessible(true)
                .role(AccessibilityRole::List)
                .label(props.title)
                .flex_row()
                .flex_wrap()
                .border_t(stroke::BORDER)
                .border_color(color::foreground)
                .rounded(radius::NONE)
                .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
                .child(each(props.terms, SharedString::clone, pair)),
        )
}
