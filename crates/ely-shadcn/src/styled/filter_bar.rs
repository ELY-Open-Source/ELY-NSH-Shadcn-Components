//! 0132 FilterBar: the filters in use as chips to remove, buttons to add one or clear them all, and the count left.

use nsh_core::{LiveRegion, prelude::*};

use crate::{
    ButtonVariant, Size, button, tag,
    styled::{icon::IconGlyph, look::appear, text::typeset},
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`FilterBar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FilterBarVariant {
    /// On the page.
    #[default]
    Default,
    /// In a bordered bar, for the head of a table or a list.
    Card,
}

/// The props of [`FilterBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterBarProps {
    /// What screen readers call the bar.
    pub label: Prop<SharedString>,
    /// The filters in use, a chip each.
    #[prop(default)]
    pub filters: Prop<Vec<SharedString>>,
    /// The label of the button that adds a filter.
    pub add: Prop<SharedString>,
    /// The label of the button that clears them all; it shows while there are any.
    pub clear: Prop<SharedString>,
    /// What screen readers say for a chip's remove button; `{name}` is the filter.
    pub remove: Prop<SharedString>,
    /// The count at the end; `{n}` is `results`. Screen readers hear it change.
    pub count: Prop<SharedString>,
    /// How many results the filters leave.
    #[prop(default)]
    pub results: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FilterBarVariant>,
}

/// What a [`FilterBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterBarEvent {
    /// A chip's remove button was pressed: the filter's index. The app takes it out of `filters`.
    #[args(index)]
    Remove(u32),
    /// The add button was pressed.
    Add,
    /// The clear button was pressed.
    Clear,
}

/// A toolbar that wraps; a chip added later fades in.
#[component]
pub fn FilterBar(props: FilterBarProps, cx: Scope<FilterBarEvent>) -> impl IntoElement {
    let drawn = stored(false);
    request_animation_frame(move |_| {
        drawn.replace(true);
    });
    let chip = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let chip = tag()
            .label(name)
            .remove(Prop::bind(move || SharedString::from(props.remove.with(|r| r.replace("{name}", &name.get())))))
            .on_remove(move || cx.emit(FilterBarEvent::Remove(index.get_untracked() as u32)));
        if drawn.get() { appear(view()).child(chip) } else { view().child(chip) }
    };
    view()
        .role(AccessibilityRole::Toolbar)
        .label(props.label)
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S2)
        .style_when(
            move || props.variant.get() == FilterBarVariant::Card,
            |s| s.p(space::S3).rounded(radius::LG).border(stroke::BORDER).border_color(color::border).bg(color::card),
        )
        .child(each(props.filters, SharedString::clone, chip))
        .child(button().label(props.add).icon(Some(IconGlyph::Plus)).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(FilterBarEvent::Add)))
        .child(when(move || !props.filters.with(Vec::is_empty), move || {
            button().label(props.clear).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || cx.emit(FilterBarEvent::Clear))
        }))
        .child(
            typeset(text(move || props.count.with(|c| c.replace("{n}", &props.results.get().to_string()))).number_of_lines(1), text::BODY)
                .ml(auto())
                .tabular_nums()
                .text_color(color::muted_foreground)
                .accessibility_live_region(|| LiveRegion::Polite),
        )
}
