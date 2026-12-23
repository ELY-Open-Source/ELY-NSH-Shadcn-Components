//! 0132 FilterBar: the active filters as removable tags, an add key, clear-all and the result count (reference image 3 TAGS, image 7 readouts).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size, TagVariant, button,
    motion::animate,
    styled::text::typeset,
    tag,
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of a [`FilterBar`]; `strip` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FilterBarVariant {
    /// Outline tags on the page over a hairline.
    #[default]
    Strip,
    /// Ink tags in a framed tray.
    Tray,
}

/// The props of [`FilterBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterBarProps {
    /// What screen readers call the bar.
    pub label: Prop<SharedString>,
    /// The active filters.
    #[prop(default)]
    pub filters: Prop<Vec<SharedString>>,
    /// The add key's label.
    pub add: Prop<SharedString>,
    /// The clear-all key's label.
    pub clear: Prop<SharedString>,
    /// What screen readers hear on a tag's remove key; `{name}` is the filter.
    pub remove: Prop<SharedString>,
    /// The count readout; `{n}` is `results`.
    pub count: Prop<SharedString>,
    /// The number of results.
    #[prop(default)]
    pub results: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FilterBarVariant>,
}

/// What a [`FilterBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterBarEvent {
    /// A tag's remove key: its index.
    #[args(index)]
    Remove(u32),
    /// The add key.
    Add,
    /// The clear-all key.
    Clear,
}

/// A filter bar; tags pop in, and the count blinks accent as it changes.
#[component]
pub fn FilterBar(props: FilterBarProps, cx: Scope<FilterBarEvent>) -> impl IntoElement {
    let tray = move || props.variant.get() == FilterBarVariant::Tray;
    let flash = animated_value(0.0);
    effect(move || {
        props.results.get();
        if !reduce_motion() {
            flash.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
        }
    });
    let chip = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let pop = animated_value(0.0);
        animate(&pop, 1.0, motion::BASE, motion::OUT);
        view().bind_transform(TransformKind::Scale, &pop.interpolate(&[0.0, 1.0], &[0.8, 1.0])).bind_opacity(&pop).child(
            tag()
                .label(name)
                .remove(Prop::bind(move || SharedString::from(props.remove.with(|r| r.replace("{name}", &name.get())))))
                .variant(Prop::bind(move || if tray() { TagVariant::Ink } else { TagVariant::Outline }))
                .size(Size::Small)
                .on_remove(move || cx.emit(FilterBarEvent::Remove(index.get_untracked() as u32))),
        )
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Toolbar)
        .label(props.label)
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(space::S2)
        .p(move || if tray() { space::S2 } else { space::S0 })
        .pb(space::S2)
        .rounded(radius::MICRO)
        .border(move || if tray() { stroke::HAIRLINE } else { space::S0 })
        .border_b(stroke::HAIRLINE)
        .border_color(move || if tray() { color::foreground() } else { color::border() })
        .bg(move || if tray() { color::muted() } else { AdaptiveColor::TRANSPARENT })
        .child(each(props.filters, SharedString::clone, chip))
        .child(button().label(props.add).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(FilterBarEvent::Add)))
        .child(dynamic(move || {
            (!props.filters.with(Vec::is_empty)).then(|| button().label(props.clear).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(FilterBarEvent::Clear)))
        }))
        .child(
            view()
                .flex_grow(1.0)
                .items_end()
                .child(
                    view()
                        .relative()
                        .px(space::S2)
                        .child(view().absolute().inset(space::S0).bg(color::accent).bind_opacity(&flash))
                        .child(typeset(text(move || props.count.with(|c| c.replace("{n}", &props.results.get().to_string()))), text::LABEL).text_color(color::foreground)),
                ),
        )
}
