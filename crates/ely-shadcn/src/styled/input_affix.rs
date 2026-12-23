//! 0023 InputAffix: a field with fixed cells before and after the text, split by 2 pt rules (reference image 3 0057 TECHNICAL UNIT INPUTS 120.50 | Hz).

use nsh_core::{AutoCapitalize, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::text_field::{caption, field_height, entry, entry_type, field_box, hint_line},
    tokens::{color, motion, radius, space, stroke},
};

/// The props of [`InputAffix`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputAffixProps {
    /// The label above the box, shown upper case; screen readers name the field by it.
    pub label: Prop<SharedString>,
    /// The text; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The fixed text before the field (`$`, `https://`); none when empty.
    #[prop(default)]
    pub prefix: Prop<SharedString>,
    /// The fixed text after the field (`Hz`, `USD`); none when empty.
    #[prop(default)]
    pub suffix: Prop<SharedString>,
    /// The line under the box.
    #[prop(default)]
    pub hint: Prop<SharedString>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing; drawn gray with a dashed border.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What an [`InputAffix`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputAffixEvent {
    /// The text changed: the new text.
    Change(String),
    /// Return was pressed: the text.
    Submit(String),
}

/// A labeled field between a fixed prefix and suffix; the rules beside the text take the ring color while it edits.
#[component]
pub fn InputAffix(props: InputAffixProps, cx: Scope<InputAffixEvent>) -> impl IntoElement {
    let size = props.size;
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let focused = signal(false);
    let mark = animated_value(0.0);
    effect(move || animate(&mark, if focused.get() { 1.0 } else { 0.0 }, motion::FAST, motion::OUT));
    let rule = move || if focused.get() { color::ring() } else { color::input() };
    let pad = move || if size.get() == Size::Small { space::S2 } else { space::S3 };
    let field = nsh_base::input()
        .value(typed)
        .placeholder(move || props.placeholder.get().to_string())
        .label(props.label)
        .disabled(props.disabled)
        .auto_capitalize(AutoCapitalize::None)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_change(move |text: &str| {
            typed.set(text.to_string());
            cx.emit(InputAffixEvent::Change(text.to_string()));
        })
        .on_submit(move |text: &str| cx.emit(InputAffixEvent::Submit(text.to_string())));
    let affix = entry_type(Size::Default);
    view()
        .gap(space::S1)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .child(caption(text(props.label).number_of_lines(1)))
                .child(view().size(space::S2).rounded(radius::FULL).bg(color::primary).bind_transform(TransformKind::Scale, &mark)),
        )
        .child(
            field_box(view(), size, Prop::from(false), props.disabled)
                .h(move || touch_height(field_height(size.get())))
                .px(space::S0)
                .gap(space::S0)
                .overflow_hidden()
                .child(dynamic(move || {
                    (!props.prefix.with(|p| p.is_empty())).then(|| {
                        view()
                            .h_full()
                            .justify_center()
                            .px(pad)
                            .border_r(stroke::BORDER)
                            .border_color(rule)
                            .bg(color::muted)
                            .child(text(props.prefix).font_family(affix.font).text_size(move || entry_type(size.get()).size).text_color(color::foreground))
                    })
                }))
                .child(entry(field, size, Prop::from(false)).px(pad))
                .child(dynamic(move || {
                    (!props.suffix.with(|p| p.is_empty())).then(|| {
                        view()
                            .h_full()
                            .justify_center()
                            .px(pad)
                            .border_l(stroke::BORDER)
                            .border_color(rule)
                            .child(text(props.suffix).font_family(affix.font).text_size(move || entry_type(size.get()).size).text_color(color::foreground))
                    })
                })),
        )
        .child(dynamic(move || {
            (!props.hint.with(|h| h.is_empty())).then(|| hint_line(text(props.hint), Prop::from(false)))
        }))
}
