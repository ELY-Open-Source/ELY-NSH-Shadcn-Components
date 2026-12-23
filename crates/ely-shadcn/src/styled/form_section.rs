//! 0124 FormSection: a numbered, foldable part of a long form; the header key folds it, the body drops in (reference image 3 form blocks, image 7 section indexes).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        select::turn,
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`FormSection`]; `rule` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FormSectionVariant {
    /// A header over a hairline rule, the body on the page.
    #[default]
    Rule,
    /// A framed card; the header strip turns ink while open.
    Card,
}

/// The props of [`FormSection`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormSectionProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// A line under the title; empty shows none.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// The index before the title (`01`); empty shows none.
    #[prop(default)]
    pub index: Prop<SharedString>,
    /// Open; the section keeps what is pressed until the app sets another.
    #[prop(default)]
    pub expanded: Prop<bool>,
    /// What screen readers hear on the closed header; `{name}` is the title.
    pub expand: Prop<SharedString>,
    /// What screen readers hear on the open header; `{name}` is the title.
    pub collapse: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FormSectionVariant>,
    /// The fields.
    pub children: Prop<Children>,
}

/// What a [`FormSection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormSectionEvent {
    /// The header was pressed: open or not.
    #[args(expanded)]
    Toggle(bool),
}

/// A foldable section; the chevron turns over `BASE`, the body fades and drops one step in and stays mounted while folded.
#[component]
pub fn FormSection(props: FormSectionProps, cx: Scope<FormSectionEvent>) -> impl IntoElement {
    let variant = props.variant;
    let card = move || variant.get() == FormSectionVariant::Card;
    let open = signal(props.expanded.get_untracked());
    effect(move || open.set(props.expanded.get()));
    let ink = move || card() && open.get();
    let shown = animated_value(if open.get_untracked() { 1.0 } else { 0.0 });
    effect(move || {
        if open.get() {
            shown.set(0.0);
            animate(&shown, 1.0, motion::BASE, motion::OUT);
        }
    });
    let toggle = move || {
        open.set(!open.get_untracked());
        cx.emit(FormSectionEvent::Toggle(open.get_untracked()));
    };
    let header = state_transition(view())
        .accessible(true)
        .role(AccessibilityRole::Button)
        .label(move || {
            let template = if open.get() { props.collapse.get() } else { props.expand.get() };
            template.replace("{name}", &props.title.get())
        })
        .accessibility_state(move || AccessibilityState { expanded: Some(open.get()), ..AccessibilityState::default() })
        .on_press(move || toggle())
        .flex_row()
        .items_center()
        .gap(space::S3)
        .min_h(touch_height(size::PANEL_HEADER))
        .px(move || if card() { space::S3 } else { space::S0 })
        .py(space::S2)
        .bg(move || if ink() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
        .text_color(move || if ink() { color::inverse_foreground() } else { color::foreground() })
        .hover(move |s| s.bg(move || if ink() { color::inverse() } else { color::muted() }))
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(dynamic(move || {
            (!props.index.with(|i| i.is_empty())).then(|| {
                typeset(text(props.index), text::LABEL)
                    .px(space::S1)
                    .border(stroke::HAIRLINE)
                    .border_color(move || if ink() { color::inverse_foreground() } else { color::foreground() })
            })
        }))
        .child(
            view()
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .gap(space::S1)
                .child(typeset(text(props.title).number_of_lines(1), text::LABEL))
                .child(dynamic(move || {
                    (!props.description.with(|d| d.is_empty())).then(|| {
                        typeset(text(props.description), text::BODY).text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() })
                    })
                })),
        )
        .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small)));
    view()
        .w_full()
        .rounded(radius::MICRO)
        .border(move || if card() { stroke::HAIRLINE } else { space::S0 })
        .border_color(color::foreground)
        .bg(move || if card() { color::card() } else { AdaptiveColor::TRANSPARENT })
        .overflow_hidden()
        .child(header)
        .child(view().h(stroke::HAIRLINE).bg(move || if open.get() { color::foreground() } else { color::border() }))
        .child(
            view()
                .gap(space::S3)
                .py(space::S4)
                .px(move || if card() { space::S3 } else { space::S0 })
                .style_when(move || !open.get(), |s| s.hidden())
                .bind_opacity(&shown)
                .bind_transform(TransformKind::TranslateY, &shown.interpolate(&[0.0, 1.0], &[-space::S2.0, 0.0]))
                .child(props.children),
        )
}
