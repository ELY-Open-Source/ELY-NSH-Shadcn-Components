//! 0275 ReactionBar: the reactions to a message, each an emoji and how many chose it; own ones are marked.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, IconGlyph, Size,
    adaptive::{touch_height, touch_min},
    motion::{animate, state_transition},
    styled::{
        icon_button::icon_button,
        look::{named, ringed, says, told},
        text::{fill, typeset},
        toolbar::apart,
    },
    tokens::{TypeStyle, color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`ReactionBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ReactionBarVariant {
    /// Pills with a border.
    #[default]
    Default,
    /// No borders; own reactions on a quiet fill.
    Quiet,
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
    /// The indexes of the own reactions.
    #[prop(default)]
    pub mine: Prop<Vec<u32>>,
    /// What screen readers say: the button that adds one, which is left out without it, a reaction (`{emoji}`, `{n}`), and that it is an own one.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ReactionBarVariant>,
    /// The height: 28, 24 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`ReactionBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReactionBarEvent {
    /// A reaction was added (`true`) or taken back (`false`).
    #[args(index, on)]
    Toggle(u32, bool),
    /// The button that adds one was pressed.
    Add,
}

/// How far an emoji grows as it is chosen.
const BUMP: f32 = 1.25;

/// A press adds the own reaction or takes it back; the count rolls up or down with it.
#[component]
pub fn ReactionBar(props: ReactionBarProps, cx: Scope<ReactionBarEvent>) -> impl IntoElement {
    let quiet = move || props.variant.get() == ReactionBarVariant::Quiet;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let mine = signal(props.mine.get_untracked());
    effect(move || mine.set(props.mine.get()));
    let height = move || match props.size.get() {
        Size::Small => space::S6,
        Size::Default => size::CONTROL_SMALL - space::S1,
        Size::Large => size::CONTROL_SMALL,
    };
    let emojis = told(props.emojis);
    let pill = move |i: usize| {
        let at = i as u32;
        let on = move || mine.with(|m| m.contains(&at));
        let given = move || props.mine.with(|m| m.contains(&at));
        let count = move || props.counts.with(|c| c.get(i).copied().unwrap_or(0)).saturating_add(u32::from(on())).saturating_sub(u32::from(given()));
        let emoji = move || props.emojis.with(|e| e.get(i).cloned().unwrap_or_default());
        let (bump, roll) = (animated_value(1.0), animated_value(0.0));
        let said = move || {
            let line = if says(&word(1)) { fill(&word(1), &[("emoji", &emoji()), ("n", &count().to_string())]) } else { SharedString::from(format!("{} {}", emoji(), count())) };
            if on() && says(&word(2)) { SharedString::from(format!("{line}, {}", word(2))) } else { line }
        };
        let line = text::CAPTION.line_height;
        let number = dynamic(move || {
            let weight = if on() { text::TITLE.weight } else { text::LABEL.weight };
            typeset(text(move || SharedString::from(count().to_string())), TypeStyle { weight, ..text::CAPTION })
                .tabular_nums()
                .text_color(move || if on() { color::foreground() } else { color::muted_foreground() })
                .bind_opacity(&roll.interpolate(&[-1.0, 0.0, 1.0], &[0.0, 1.0, 0.0]))
                .bind_transform(TransformKind::TranslateY, &roll.interpolate(&[-1.0, 1.0], &[-line.0, line.0]))
        });
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(said()))
            .selected(on)
            .on_press(move || {
                let next = !untracked(on);
                mine.update(|m| if next { m.push(at) } else { m.retain(|&x| x != at) });
                if !reduce_motion() {
                    bump.keyframes([Keyframe::new(1.0), Keyframe::new(BUMP), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                    roll.set(if next { 1.0 } else { -1.0 });
                    animate(&roll, 0.0, motion::BASE, motion::OUT);
                }
                cx.emit(ReactionBarEvent::Toggle(at, next));
            })
            .flex_row()
            .items_center()
            .justify_center()
            .gap(space::S1_5)
            .h(move || touch_height(height()))
            .min_w(touch_min())
            .px(space::S2)
            .rounded(radius::FULL)
            .border(stroke::BORDER)
            .border_color(move || match (on(), quiet()) {
                (_, true) => AdaptiveColor::TRANSPARENT,
                (true, false) => color::primary(),
                (false, false) => color::border(),
            })
            .bg(move || match (on(), quiet()) {
                (true, true) => color::accent(),
                (true, false) => color::primary().opacity(opacity::TINT),
                _ => AdaptiveColor::TRANSPARENT,
            })
            .hover(|s| s.bg(move || if on() && !quiet() { color::primary().opacity(opacity::REST) } else { color::accent() }))
            .focus_visible(ringed)
            .child(view().bind_transform(TransformKind::Scale, &bump).child(typeset(text(emoji), text::BODY)))
            .child(view().h(line).overflow_hidden().child(number))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(apart(size::CONTROL_SMALL))
        .child(dynamic(move || view().flex_row().flex_wrap().gap(space::S1).children(emojis.get().into_iter().map(pill).collect::<Vec<_>>())))
        .child(named(move || word(0), move || icon_button().glyph(IconGlyph::Smile).label(move || word(0)).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(move || cx.emit(ReactionBarEvent::Add))))
}