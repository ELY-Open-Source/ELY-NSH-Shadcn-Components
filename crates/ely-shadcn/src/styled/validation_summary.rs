//! 0126 ValidationSummary: every error of a form in one alert, each a link to its field (reference image 3 error states, image 7 fault log).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text::typeset,
        text_field::shake,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ValidationSummary`]; `box` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ValidationSummaryVariant {
    /// A card in a vermilion frame.
    #[default]
    Box,
    /// A full-width band: an accent header strip over the list.
    Banner,
}

/// The props of [`ValidationSummary`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ValidationSummaryProps {
    /// The heading; `{n}` is the number of errors.
    pub heading: Prop<SharedString>,
    /// The errors, one line each; empty shows nothing.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The field each error belongs to, by index.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// What screen readers call the summary.
    pub label: Prop<SharedString>,
    /// What screen readers hear on an error's link; `{field}` is its field.
    pub jump: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ValidationSummaryVariant>,
}

/// What a [`ValidationSummary`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ValidationSummaryEvent {
    /// An error was pressed: the app focuses its field.
    #[args(index)]
    Jump(u32),
}

/// An error list; it shakes once as errors arrive, the lines count in one after another, the arrow pulls on hover.
#[component]
pub fn ValidationSummary(props: ValidationSummaryProps, cx: Scope<ValidationSummaryEvent>) -> impl IntoElement {
    let banner = move || props.variant.get() == ValidationSummaryVariant::Banner;
    let count = move || props.items.with(Vec::len);
    let offset = animated_value(0.0);
    effect(move || {
        if count() > 0 {
            shake(&offset);
        }
    });
    let line = move |item: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let at = move || index.get();
        let (shown, hot) = (animated_value(0.0), signal(false));
        let order = index.get_untracked() as f32;
        if reduce_motion() {
            shown.set(1.0);
        } else {
            shown.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST * order).easing(motion::OUT));
        }
        let pull = animated_value(0.0);
        effect(move || animate(&pull, if hot.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
        state_transition(nsh_base::link())
            .accessibility_label(move || {
                let field = props.fields.with(|f| f.get(at()).cloned().unwrap_or_else(|| item.get()));
                Some(SharedString::from(props.jump.with(|j| j.replace("{field}", &field))))
            })
            .on_mouse_enter(move |_: &MouseEvent| hot.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hot.set(false))
            .on_press(move || cx.emit(ValidationSummaryEvent::Jump(at() as u32)))
            .flex_row()
            .items_center()
            .gap(space::S3)
            .min_h(touch_height(size::CONTROL_SMALL))
            .px(space::S3)
            .border_t(stroke::HAIRLINE)
            .border_color(color::border)
            .text_color(color::card_foreground)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.text_color(color::ring))
            .bind_opacity(&shown)
            .child(typeset(text(move || format!("E{:02}", at() + 1)), text::MICRO).text_color(color::destructive))
            .child(typeset(text(item), text::BODY).flex_grow(1.0).flex_shrink(1.0))
            .child(view().bind_transform(TransformKind::TranslateX, &pull.interpolate(&[0.0, 1.0], &[0.0, space::S1.0])).child(icon().glyph(IconGlyph::ArrowRight).size(Size::Small)))
    };
    dynamic(move || {
        (count() > 0).then(|| {
            view()
                .accessible(true)
                .role(AccessibilityRole::Alert)
                .label(props.label)
                .w_full()
                .rounded(move || if banner() { radius::NONE } else { radius::MICRO })
                .border(move || if banner() { space::S0 } else { stroke::BORDER })
                .border_b(stroke::BORDER)
                .border_color(color::destructive)
                .bg(color::card)
                .overflow_hidden()
                .bind_transform(TransformKind::TranslateX, &offset)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .px(space::S3)
                        .py(space::S2)
                        .bg(move || if banner() { color::accent() } else { AdaptiveColor::TRANSPARENT })
                        .text_color(move || if banner() { color::accent_foreground() } else { color::destructive() })
                        .child(icon().glyph(IconGlyph::Alert).variant(move || if banner() { IconVariant::Current } else { IconVariant::Accent }).size(Size::Small))
                        .child(typeset(text(move || props.heading.with(|h| h.replace("{n}", &count().to_string()))), text::LABEL)),
                )
                .child(each(props.items, SharedString::clone, line))
        })
    })
}
