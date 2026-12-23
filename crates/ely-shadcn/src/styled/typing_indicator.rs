//! 0273 TypingIndicator: who is writing right now, three square dots that step in turn (reference image 9 console cursor, image 7 level steps).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconGlyph, Size, icon,
    motion::animate,
    styled::{
        avatar::{AvatarVariant, avatar},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`TypingIndicator`]; `dots` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TypingIndicatorVariant {
    /// The writers' avatars, a framed tab of three dots and the sentence.
    #[default]
    Dots,
    /// A pen glyph and the sentence over a hairline whose vermilion segment sweeps along.
    Bar,
}

/// The props of [`TypingIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TypingIndicatorProps {
    /// Who is writing; empty hides the indicator.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The sentences: one (`{name}`), two (`{a}`, `{b}`), more (`{n}`).
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TypingIndicatorVariant>,
    /// The dot and type size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Dots in the tab.
const DOTS: usize = 3;
/// Writers' avatars shown before the dots.
const FACES: usize = 3;

/// The sentence for `names` out of `labels`.
fn sentence(names: &[SharedString], labels: &[SharedString]) -> String {
    let word = |at: usize| labels.get(at).map(|l| l.to_string()).unwrap_or_default();
    match names {
        [] => String::new(),
        [one] => word(0).replace("{name}", one),
        [a, b] => word(1).replace("{a}", a).replace("{b}", b),
        _ => word(2).replace("{n}", &names.len().to_string()),
    }
}

/// A typing indicator: the dots lift one after another in a loop, or a vermilion segment runs the rule; it fades in when someone starts and out when all stop.
#[component]
pub fn TypingIndicator(props: TypingIndicatorProps) -> impl IntoElement {
    let said = move || SharedString::from(props.names.with(|n| props.labels.with(|l| sentence(n, l))));
    let dot = move || match props.size.get() {
        Size::Small => space::S1,
        Size::Default => space::S2 - stroke::BORDER,
        Size::Large => space::S2,
    };
    let style = move || if props.size.get() == Size::Large { text::LABEL } else { text::MICRO };
    let shown = animated_value(0.0);
    effect(move || {
        let on = props.names.with(|n| !n.is_empty());
        animate(&shown, if on { 1.0 } else { 0.0 }, motion::BASE, motion::OUT);
    });
    let dots = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .px(space::S2)
            .py(space::S2)
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(color::card)
            .children((0..DOTS).map(|d| {
                let lift = animated_value(0.0);
                if !reduce_motion() {
                    lift.keyframes([Keyframe::new(0.0), Keyframe::new(1.0), Keyframe::new(0.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS).delay(motion::FAST * d as f32).infinite());
                }
                view()
                    .size(dot)
                    .bg(color::foreground)
                    .bind_opacity(&lift.interpolate(&[0.0, 1.0], &[0.35, 1.0]))
                    .bind_transform(TransformKind::TranslateY, &lift.interpolate(&[0.0, 1.0], &[0.0, -space::S1.0]))
            }).collect::<Vec<_>>())
    };
    let bar = move || {
        let run = animated_value(0.0);
        if !reduce_motion() {
            run.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).easing(motion::LINEAR).infinite());
        }
        view()
            .relative()
            .w(space::S9 * 2.0)
            .h(stroke::BORDER)
            .bg(color::border)
            .overflow_hidden()
            .child(view().absolute().top(space::S0).left(space::S0).h_full().w(space::S7).bg(color::accent).bind_transform(TransformKind::TranslateX, &run.interpolate(&[0.0, 1.0], &[-space::S7.0, space::S9.0 * 2.0])))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Text)
        .label(said)
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .bind_opacity(&shown)
        .style_when(move || props.names.with(Vec::is_empty), |s| s.hidden())
        .child(dynamic(move || {
            let words = typeset(text(said), style()).uppercase().number_of_lines(1).text_color(color::muted_foreground);
            if props.variant.get() == TypingIndicatorVariant::Bar {
                view().gap(space::S1).child(view().flex_row().items_center().gap(space::S1).child(view().text_color(color::accent).child(icon().glyph(IconGlyph::Pen).size(Size::Small))).child(words)).child(bar()).into_element()
            } else {
                let faces = props.names.with(|n| n.iter().take(FACES).cloned().collect::<Vec<_>>());
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(view().flex_row().children(faces.into_iter().enumerate().map(|(i, name)| view().ml(if i == 0 { space::S0 } else { -space::S2 }).p(stroke::HAIRLINE).bg(color::background).child(avatar().name(name).variant(AvatarVariant::Square).size(Size::Small))).collect::<Vec<_>>()))
                    .child(dots())
                    .child(words)
                    .into_element()
            }
        }))
}
