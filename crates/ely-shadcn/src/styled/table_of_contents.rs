//! 0177 TableOfContents: the headings of a long page down a ruled column, the section in view marked (reference image 1 numbered callouts, image 7 spec sheet index).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::text::typeset,
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`TableOfContents`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TableOfContentsVariant {
    /// Headings beside a ruled rail, a vermilion stop at the current one.
    #[default]
    Rail,
    /// Headings with their numbers in a column, the current one on a muted band.
    Numbered,
}

/// The props of [`TableOfContents`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableOfContentsProps {
    /// The heading over the list.
    pub title: Prop<SharedString>,
    /// The page's headings.
    #[prop(default)]
    pub headings: Prop<Vec<SharedString>>,
    /// The depth of each heading, 0 for the top.
    #[prop(default)]
    pub levels: Prop<Vec<u32>>,
    /// The section in view.
    #[prop(default)]
    pub current: Prop<u32>,
    /// What screen readers hear on the current heading; `{heading}` is its name.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TableOfContentsVariant>,
}

/// What a [`TableOfContents`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TableOfContentsEvent {
    /// A heading was chosen: its index.
    #[args(index)]
    Jump(u32),
}

/// A contents list: the vermilion stop slides down the rail to the section in view.
#[component]
pub fn TableOfContents(props: TableOfContentsProps, cx: Scope<TableOfContentsEvent>) -> impl IntoElement {
    let numbered = move || props.variant.get() == TableOfContentsVariant::Numbered;
    let current = signal(props.current.get_untracked() as usize);
    effect(move || current.set(props.current.get() as usize));
    let tops = signal(Vec::<(f32, f32)>::new());
    let (drop, stretch) = (animated_value(0.0), animated_value(0.0));
    effect(move || {
        let (y, h) = tops.with(|t| t.get(current.get()).copied().unwrap_or_default());
        animate(&drop, y, motion::BASE, motion::OUT);
        animate(&stretch, h / stroke::BORDER.0, motion::BASE, motion::OUT);
    });
    let entry = move |i: usize| {
        let here = move || current.get() == i;
        let name = move || props.headings.with(|t| t.get(i).cloned().unwrap_or_default());
        let depth = move || props.levels.with(|l| l.get(i).copied().unwrap_or_default()) as f32;
        state_transition(nsh_base::link())
            .accessibility_label(move || Some(if here() { SharedString::from(props.label.with(|l| l.replace("{heading}", &name()))) } else { name() }))
            .current(move || here())
            .on_press(move || {
                current.set(i);
                cx.emit(TableOfContentsEvent::Jump(i as u32));
            })
            .on_layout(move |b: &Bounds<Points>| {
                tops.update(|t| {
                    if t.len() <= i {
                        t.resize(i + 1, (0.0, 0.0));
                    }
                    t[i] = (b.origin.y.0, b.size.height.0);
                })
            })
            .flex_row()
            .items_center()
            .gap(space::S2)
            .min_h(touch_height(size::CONTROL_SMALL))
            .pl(move || space::S3 + space::S3 * depth())
            .pr(space::S2)
            .bg(move || if here() && numbered() { color::muted() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.bg(color::muted))
            .child(typeset(text(format!("{:02}", i + 1)), text::MICRO).text_color(move || if here() { color::accent() } else { color::muted_foreground() }).style_when(move || !numbered(), |s| s.hidden()))
            .child(typeset(text(name), text::BODY).flex_1().text_color(move || if here() { color::foreground() } else { color::muted_foreground() }))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Navigation)
        .label(props.title)
        .w_full()
        .gap(space::S2)
        .child(typeset(text(props.title), text::MICRO).uppercase().pb(space::S1).border_b(stroke::BORDER).border_color(color::foreground).text_color(color::foreground))
        .child(
            view()
                .relative()
                .border_l(move || if numbered() { space::S0 } else { stroke::HAIRLINE })
                .border_color(color::border)
                .child(view().absolute().top(space::S0).left(space::S0).w(stroke::FOCUS).h(stroke::BORDER).bg(color::accent).origin_top_left().style_when(numbered, |s| s.hidden()).bind_transform(TransformKind::TranslateY, &drop).bind_transform(TransformKind::ScaleY, &stretch))
                .child(dynamic(move || view().children((0..props.headings.with(Vec::len)).map(entry)))),
        )
}
