//! 0273 TypingIndicator: who is writing right now, with three dots that rise in turn.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        avatar::avatar,
        look::says,
        text::{fill, resized},
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of a [`TypingIndicator`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TypingIndicatorVariant {
    /// The writers' avatars, a bubble with the dots, and the sentence.
    #[default]
    Default,
    /// The dots and the sentence alone, for a line under a field.
    Inline,
}

/// The props of [`TypingIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TypingIndicatorProps {
    /// Who is writing; empty hides the indicator.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The sentences: for one (`{name}`), for two (`{a}`, `{b}`), for more (`{n}`).
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TypingIndicatorVariant>,
    /// The size of the dots, 6, 4 or 8 pt, and of the sentence, 14, 12 or 16 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The dots.
const DOTS: usize = 3;
/// How many writers' avatars show.
const FACES: usize = 3;

/// The sentence for `names` out of `labels`.
fn sentence(names: &[SharedString], labels: &[SharedString]) -> SharedString {
    let word = |at: usize| labels.get(at).cloned().unwrap_or_default();
    match names {
        [] => SharedString::default(),
        [one] => fill(&word(0), &[("name", one)]),
        [a, b] => fill(&word(1), &[("a", a), ("b", b)]),
        _ => fill(&word(2), &[("n", &names.len().to_string())]),
    }
}

/// Fades in when someone starts and is gone when all stop; the dots stand still while motion is reduced.
#[component]
pub fn TypingIndicator(props: TypingIndicatorProps) -> impl IntoElement {
    let names = computed(move || props.names.with(|n| n.iter().filter(|name| says(name)).cloned().collect::<Vec<_>>()));
    let said = move || names.with(|n| props.labels.with(|l| sentence(n, l)));
    let dot = move || match props.size.get() {
        Size::Small => space::S1,
        Size::Default => space::S1_5,
        Size::Large => space::S2,
    };
    let style = move || match props.size.get() {
        Size::Small => text::CAPTION,
        Size::Default => text::BODY,
        Size::Large => crate::tokens::TypeStyle { weight: text::BODY.weight, ..text::TITLE },
    };
    let shown = animated_value(0.0);
    effect(move || animate(&shown, if names.with(Vec::is_empty) { 0.0 } else { 1.0 }, motion::BASE, motion::OUT));
    let dots = move || {
        view().flex_row().items_center().gap(space::S1).children(
            (0..DOTS)
                .map(|d| {
                    let lift = animated_value(0.0);
                    if !reduce_motion() {
                        lift.keyframes([Keyframe::new(0.0), Keyframe::new(1.0), Keyframe::new(0.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::TICK).delay(motion::FAST * d as f32).infinite());
                    }
                    view()
                        .size(dot)
                        .rounded(radius::FULL)
                        .bg(color::muted_foreground)
                        .bind_opacity(&lift.interpolate(&[0.0, 1.0], &[opacity::DISABLED, 1.0]))
                        .bind_transform(TransformKind::TranslateY, &lift.interpolate(&[0.0, 1.0], &[0.0, -space::S0_5.0]))
                })
                .collect::<Vec<_>>(),
        )
    };
    let faces = move || {
        let faces = names.with(|n| n.iter().take(FACES).cloned().collect::<Vec<_>>());
        view().flex_row().accessibility_elements_hidden(true).children(
            faces
                .into_iter()
                .enumerate()
                .map(|(i, name)| view().ml(if i == 0 { space::S0 } else { -space::S1_5 }).rounded(radius::FULL).ring(stroke::LINE).ring_color(color::background).child(avatar().name(name).size(Size::Small)))
                .collect::<Vec<_>>(),
        )
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Text)
        .label(move || if says(&said()) { said() } else { names.with(|n| n.join(", ").into()) })
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .bind_opacity(&shown)
        .style_when(move || names.with(Vec::is_empty), |s| s.hidden())
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(dynamic(move || {
            if props.variant.get() == TypingIndicatorVariant::Inline {
                dots().into_element()
            } else {
                view().flex_row().items_center().gap(space::S2).child(faces()).child(view().px(space::S3).py(space::S2_5).rounded(radius::XL).bg(color::secondary).child(dots())).into_element()
            }
        }))
        .child(when(move || says(&said()), move || resized(text(said), style).flex_shrink(1.0).text_color(color::muted_foreground)))
}