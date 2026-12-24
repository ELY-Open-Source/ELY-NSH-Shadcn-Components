//! 0132 FilterBar: the filters in use as chips to remove, buttons to add one or clear them all, and the count left.

use nsh_core::{LiveRegion, prelude::*};

use crate::{
    ButtonVariant, Size, button, tag,
    adaptive::touch_min,
    styled::{icon::IconGlyph, look::{appear, named, says}, text::typeset},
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
    /// The filters in use, a chip each; an empty text is left out.
    #[prop(default)]
    pub filters: Prop<Vec<SharedString>>,
    /// The label of the button that adds a filter; empty shows no button.
    pub add: Prop<SharedString>,
    /// The label of the button that clears them all, shown while there are any; empty shows no button.
    pub clear: Prop<SharedString>,
    /// What screen readers say for a chip's remove button, `{name}` the filter; empty shows no button.
    pub remove: Prop<SharedString>,
    /// The count at the end; `{n}` is `results`. Screen readers hear it change; empty shows none.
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

/// A toolbar that wraps; a chip added later fades in, and one removed hands the focus on to the add button.
#[component]
pub fn FilterBar(props: FilterBarProps, cx: Scope<FilterBarEvent>) -> impl IntoElement {
    let drawn = stored(false);
    request_animation_frame(move |_| {
        drawn.replace(true);
    });
    let adder = element_ref();
    let used = move || props.filters.with(|f| f.iter().cloned().enumerate().filter(|(_, name)| says(name)).collect::<Vec<_>>());
    // On touch screens each part stands in a line of its own touch height, clear of those over and under it.
    let cell = || view().max_w(relative(1.0)).min_h(touch_min()).justify_center();
    let chip = move |filter: ReadSignal<(usize, SharedString)>, _: ReadSignal<usize>| {
        let name = move || filter.get().1;
        let chip = tag()
            .label(Prop::bind(name))
            .remove(Prop::bind(move || SharedString::from(props.remove.with(|r| r.replace("{name}", &name())))))
            .on_remove(move || {
                cx.emit(FilterBarEvent::Remove(filter.get_untracked().0 as u32));
                adder.focus();
            });
        if drawn.get() { appear(cell()).child(chip) } else { cell().child(chip) }
    };
    view()
        .role(AccessibilityRole::Toolbar)
        .label(props.label)
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_x(space::S2)
        .gap_y(if is_desktop() { space::S2 } else { space::S0 })
        .style_when(
            move || props.variant.get() == FilterBarVariant::Card,
            |s| s.px(space::S3).py(if is_desktop() { space::S3 } else { space::S1 }).rounded(radius::LG).border(stroke::BORDER).border_color(color::border).bg(color::card),
        )
        .child(each(used, |(_, name): &(usize, SharedString)| name.clone(), chip))
        .child(when(move || props.add.with(|a| says(a)), move || {
            cell().child(button().label(props.add).element_ref(&adder).icon(Some(IconGlyph::Plus)).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(FilterBarEvent::Add)))
        }))
        .child(when(move || !used().is_empty() && props.clear.with(|c| says(c)), move || {
            cell().child(button().label(props.clear).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || {
                cx.emit(FilterBarEvent::Clear);
                adder.focus();
            }))
        }))
        .child(named(move || props.count.get(), move || {
            typeset(text(move || props.count.with(|c| c.replace("{n}", &props.results.get().to_string()))).number_of_lines(1), text::BODY)
                .max_w(relative(1.0))
                .ml(auto())
                .tabular_nums()
                .text_color(color::muted_foreground)
                .accessibility_live_region(|| LiveRegion::Polite)
        }))
}
