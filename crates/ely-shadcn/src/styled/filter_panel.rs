//! 0133 FilterPanel: groups of filter chips with a live count, applied or reset at the foot (reference image 3 CHIPS, image 6 side panels).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, ChipSelectVariant, Size, button, chip_select,
    motion::animate,
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`FilterPanel`]; `sheet` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FilterPanelVariant {
    /// A framed card, groups between hairlines.
    #[default]
    Sheet,
    /// A side rail: an ink header, accent chips.
    Rail,
}

/// The props of [`FilterPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterPanelProps {
    /// The title, upper case.
    pub title: Prop<SharedString>,
    /// The groups' names.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// Each group's options, separated by ` / `.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The apply key's label; `{n}` is `results`.
    pub apply: Prop<SharedString>,
    /// The reset key's label.
    pub reset: Prop<SharedString>,
    /// The number of results the chosen filters give.
    #[prop(default)]
    pub results: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FilterPanelVariant>,
}

/// What a [`FilterPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterPanelEvent {
    /// The chosen options changed, every group's in order.
    Change(Vec<String>),
    /// The apply key: the chosen options.
    Apply(Vec<String>),
    /// The reset key; every chip is off.
    Reset,
}

/// What separates a group's options.
const SPLIT: &str = " / ";

/// A filter panel; the header's tally of chosen options rolls up as chips turn on.
#[component]
pub fn FilterPanel(props: FilterPanelProps, cx: Scope<FilterPanelEvent>) -> impl IntoElement {
    let rail = move || props.variant.get() == FilterPanelVariant::Rail;
    let chosen = signal(Vec::<Vec<String>>::new());
    let all = move || chosen.with(|c| c.concat());
    let tally = animated_value(0.0);
    effect(move || {
        chosen.with(|_| ());
        tally.set(0.0);
        animate(&tally, 1.0, motion::BASE, motion::OUT);
    });
    let group = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let at = move || index.get();
        view()
            .gap(space::S2)
            .py(space::S3)
            .border_t(stroke::HAIRLINE)
            .border_color(color::border)
            .child(
                chip_select()
                    .label(name)
                    .items(Prop::bind(move || props.options.with(|o| o.get(at()).map(|g| g.split(SPLIT).map(|o| SharedString::from(o.to_string())).collect()).unwrap_or_default())))
                    .value(Prop::bind(move || chosen.with(|c| c.get(at()).map(|g| g.iter().map(|o| SharedString::from(o.clone())).collect()).unwrap_or_default())))
                    .variant(Prop::bind(move || if rail() { ChipSelectVariant::Accent } else { ChipSelectVariant::Outline }))
                    .size(Size::Small)
                    .on_change(move |picked: &Vec<String>| {
                        chosen.update(|c| {
                            if c.len() <= at() {
                                c.resize(at() + 1, Vec::new());
                            }
                            c[at()] = picked.clone();
                        });
                        cx.emit(FilterPanelEvent::Change(all()));
                    }),
            )
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .w_full()
        .max_w(space::S9 * 5.0)
        .rounded(radius::MICRO)
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .bg(color::card)
        .overflow_hidden()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .h(size::PANEL_HEADER)
                .px(space::S3)
                .bg(move || if rail() { color::inverse() } else { AdaptiveColor::TRANSPARENT })
                .text_color(move || if rail() { color::inverse_foreground() } else { color::foreground() })
                .child(typeset(text(props.title).number_of_lines(1), text::LABEL))
                .child(
                    typeset(text(move || format!("{:02}", chosen.with(|c| c.iter().map(Vec::len).sum::<usize>()))), text::LABEL)
                        .px(space::S1)
                        .bg(color::accent)
                        .text_color(color::accent_foreground)
                        .bind_transform(TransformKind::TranslateY, &tally.interpolate(&[0.0, 1.0], &[space::S1.0, 0.0]))
                        .bind_opacity(&tally),
                ),
        )
        .child(view().px(space::S3).child(each(props.groups, SharedString::clone, group)))
        .child(
            view()
                .flex_row()
                .justify_end()
                .gap(space::S2)
                .p(space::S3)
                .border_t(stroke::HAIRLINE)
                .border_color(color::foreground)
                .child(
                    button().label(props.reset).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || {
                        chosen.set(Vec::new());
                        cx.emit(FilterPanelEvent::Reset);
                    }),
                )
                .child(
                    button()
                        .label(Prop::bind(move || SharedString::from(props.apply.with(|a| a.replace("{n}", &props.results.get().to_string())))))
                        .variant(ButtonVariant::Primary)
                        .size(Size::Small)
                        .on_press(move || cx.emit(FilterPanelEvent::Apply(all()))),
                ),
        )
}
