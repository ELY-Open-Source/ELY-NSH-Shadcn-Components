//! 0275 ReactionBar: the reactions under a message, each an emoji and a count; your own ones framed in vermilion (reference image 3 chip rows, image 9 counters).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, IconGlyph, Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{icon_button::icon_button, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ReactionBar`]; `pills` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ReactionBarVariant {
    /// Framed keys in a wrapping row.
    #[default]
    Pills,
    /// Bare emoji and counts on one hairline strip.
    Strip,
}

/// The props of [`ReactionBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ReactionBarProps {
    /// What screen readers call the bar.
    pub label: Prop<SharedString>,
    /// The emoji reacted with.
    #[prop(default)]
    pub emojis: Prop<Vec<SharedString>>,
    /// How many reacted with each.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The indexes of the emoji this side reacted with.
    #[prop(default)]
    pub mine: Prop<Vec<u32>>,
    /// The words: the add key, a reaction (`{emoji}`, `{n}`), yours.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ReactionBarVariant>,
    /// The key height: 28, 24 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ReactionBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReactionBarEvent {
    /// A reaction was added (`true`) or taken back (`false`).
    #[args(index, on)]
    Toggle(u32, bool),
    /// The add key was pressed.
    Add,
}

/// A reaction bar: a press bumps the emoji and rolls the count a digit up or down, and the key's frame turns vermilion while it is yours.
#[component]
pub fn ReactionBar(props: ReactionBarProps, cx: Scope<ReactionBarEvent>) -> impl IntoElement {
    let strip = move || props.variant.get() == ReactionBarVariant::Strip;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let mine = signal(props.mine.get_untracked());
    effect(move || mine.set(props.mine.get()));
    let height = move || match props.size.get() {
        Size::Small => space::S6,
        Size::Default => space::S7,
        Size::Large => size::CONTROL,
    };
    let key = move |i: usize| {
        let on = move || mine.with(|m| m.contains(&(i as u32)));
        let base = move || props.counts.with(|c| c.get(i).copied().unwrap_or(0));
        let given = move || props.mine.with(|m| m.contains(&(i as u32)));
        let count = move || (base() + u32::from(on())).saturating_sub(u32::from(given()));
        let emoji = move || props.emojis.with(|e| e.get(i).cloned().unwrap_or_default());
        let (bump, roll) = (animated_value(1.0), animated_value(0.0));
        let said = move || {
            let line = word(1).replace("{emoji}", &emoji()).replace("{n}", &count().to_string());
            if on() { format!("{line}, {}", word(2)) } else { line }
        };
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(said())))
            .selected(on)
            .on_press(move || {
                let next = !on();
                mine.update(|m| if next { m.push(i as u32) } else { m.retain(|&x| x != i as u32) });
                if !reduce_motion() {
                    bump.keyframes([Keyframe::new(1.0), Keyframe::new(1.35), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                    roll.set(if next { 1.0 } else { -1.0 });
                    animate(&roll, 0.0, motion::BASE, motion::OUT);
                }
                cx.emit(ReactionBarEvent::Toggle(i as u32, next));
            })
            .flex_row()
            .items_center()
            .gap(space::S1)
            .h(move || touch_height(height()))
            .px(space::S2)
            .rounded(move || if strip() { radius::NONE } else { radius::PILL })
            .border(move || if strip() { space::S0 } else { stroke::BORDER })
            .border_color(move || if on() { color::accent() } else { color::border() })
            .bg(move || if on() && !strip() { color::muted() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.border_color(color::ring))
            .child(view().bind_transform(TransformKind::Scale, &bump).child(typeset(text(emoji), text::BODY)))
            .child(
                view()
                    .h(text::LABEL.line_height)
                    .overflow_hidden()
                    .child(
                        typeset(text(move || SharedString::from(count().to_string())), text::LABEL)
                            .text_color(move || if on() { color::accent() } else { color::muted_foreground() })
                            .bind_opacity(&roll.interpolate(&[-1.0, 0.0, 1.0], &[0.0, 1.0, 0.0]))
                            .bind_transform(TransformKind::TranslateY, &roll.interpolate(&[-1.0, 1.0], &[-text::LABEL.line_height.0, text::LABEL.line_height.0])),
                    ),
            )
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(move || if strip() { space::S0 } else { space::S1 })
        .style_when(strip, |s| s.border_t(stroke::HAIRLINE).border_b(stroke::HAIRLINE).border_color(color::border))
        .child(dynamic(move || view().flex_row().flex_wrap().gap(if strip() { space::S0 } else { space::S1 }).children((0..props.emojis.with(Vec::len)).map(key).collect::<Vec<_>>())))
        .child(icon_button().glyph(IconGlyph::Smile).label(move || word(0)).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ReactionBarEvent::Add)))
}
