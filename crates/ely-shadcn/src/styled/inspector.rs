//! 0289 Inspector: the selected module's settings in numbered folding sections, each field a cell edited in place (reference image 3 inspector panel, image 4 LCD readouts).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconGlyph, Size, icon,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{dialog::hatched, text::typeset},
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of an [`Inspector`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum InspectorVariant {
    /// An ink-framed panel; section headers on ink rules.
    #[default]
    Panel,
    /// No frame; sections on hairlines, for a sidebar.
    Flush,
}

/// The props of [`Inspector`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InspectorProps {
    /// What screen readers call the inspector.
    pub label: Prop<SharedString>,
    /// The section names.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// How many fields each section holds, in order.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The field names.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The field values.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The words shown while nothing is selected (no fields).
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<InspectorVariant>,
}

/// What an [`Inspector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InspectorEvent {
    /// A field was edited and committed: its index and its new value.
    #[args(index, value)]
    Change(u32, SharedString),
}

/// An inspector: a section's chevron turns as its cells drop in, a committed cell flashes its red rule, and an empty selection shows a hatched plate.
#[component]
pub fn Inspector(props: InspectorProps, cx: Scope<InspectorEvent>) -> impl IntoElement {
    let flush = move || props.variant.get() == InspectorVariant::Flush;
    let values = signal(props.values.get_untracked());
    effect(move || values.set(props.values.get()));
    let cell = move |i: usize| {
        let draft = signal(String::new());
        effect(move || draft.set(values.with(|v| v.get(i).map(|s| s.to_string()).unwrap_or_default())));
        let flash = animated_value(0.0);
        let name = move || props.fields.with(|f| f.get(i).cloned().unwrap_or_default());
        let commit = move || {
            let next = SharedString::from(draft.get_untracked().trim().to_string());
            if values.with_untracked(|v| v.get(i) == Some(&next)) {
                return;
            }
            values.update(|v| {
                if let Some(slot) = v.get_mut(i) {
                    *slot = next.clone();
                }
            });
            flash.set(1.0);
            animate(&flash, 0.0, motion::SLOW, motion::OUT);
            cx.emit(InspectorEvent::Change(i as u32, next));
        };
        view()
            .flex_1()
            .min_w(space::S9 * 2.0)
            .gap(space::S1)
            .p(space::S2)
            .border_r(stroke::HAIRLINE)
            .border_b(stroke::HAIRLINE)
            .border_color(color::border)
            .focus_within(|s| s.bg(color::muted))
            .child(typeset(text(name), text::MICRO).uppercase().text_color(color::muted_foreground))
            .child(
                nsh_base::input()
                    .value(draft)
                    .label(move || name().to_string())
                    .on_change(move |t: &str| draft.set(t.to_string()))
                    .on_submit(move |_: &str| commit())
                    .on_blur(move || commit())
                    .h(touch_height(size::CONTROL_SMALL))
                    .font_family(text::READOUT.font)
                    .font_weight(FontWeight(text::READOUT.weight))
                    .text_size(text::READOUT.size)
                    .text_color(color::card_foreground)
                    .caret_color(move || nsh_core::prelude::color(color::ring())),
            )
            .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(color::accent).bind_opacity(&flash))
    };
    let section = move |g: usize| {
        let open = signal(true);
        let turn = animated_value(0.0);
        effect(move || animate(&turn, if open.get() { 0.0 } else { -std::f32::consts::FRAC_PI_2 }, motion::BASE, motion::OUT));
        let start = props.counts.with(|c| c.iter().take(g).sum::<u32>()) as usize;
        let count = props.counts.with(|c| c.get(g).copied().unwrap_or(0)) as usize;
        let heading = move || props.sections.with(|s| s.get(g).cloned().unwrap_or_default());
        let cells = move || {
            let (fade, drop) = (animated_value(1.0), animated_value(0.0));
            if !reduce_motion() {
                fade.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                drop.keyframes([Keyframe::new(-space::S2.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
            view().flex_row().flex_wrap().bind_opacity(&fade).bind_transform(TransformKind::TranslateY, &drop).children((start..start + count).map(cell))
        };
        view()
            .child(
                state_transition(nsh_base::button())
                    .accessibility_label(move || Some(heading()))
                    .expanded(move || Some(open.get()))
                    .on_press(move || open.update(|o| *o = !*o))
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .h(touch_height(size::CONTROL))
                    .px(space::S3)
                    .border_b(move || if flush() { stroke::HAIRLINE } else { stroke::BORDER })
                    .border_color(move || if flush() { color::border() } else { color::foreground() })
                    .bg(color::background)
                    .hover(|s| s.bg(color::muted))
                    .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                    .child(view().bind_transform(TransformKind::Rotate, &turn).child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small)))
                    .child(typeset(text(SharedString::from(format!("{:02}", g + 1))), text::READOUT).text_color(color::accent))
                    .child(typeset(text(heading), text::LABEL).uppercase().flex_1().text_color(color::foreground).role(AccessibilityRole::Header))
                    .child(typeset(text(SharedString::from(count.to_string())), text::MICRO).text_color(color::muted_foreground)),
            )
            .child(when(move || open.get(), cells))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .border(move || if flush() { space::S0 } else { stroke::BORDER })
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(dynamic(move || {
            if props.fields.with(Vec::is_empty) {
                view()
                    .min_h(size::CONTROL_LARGE * 3.0)
                    .items_center()
                    .justify_center()
                    .p(space::S4)
                    .child(hatched())
                    .child(typeset(text(props.empty), text::BODY).text_center().px(space::S2).bg(color::card).text_color(color::muted_foreground))
                    .into_element()
            } else {
                view().children((0..props.sections.with(Vec::len)).map(section)).into_element()
            }
        }))
}
