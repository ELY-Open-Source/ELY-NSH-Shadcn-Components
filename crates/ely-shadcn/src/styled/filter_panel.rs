//! 0133 FilterPanel: groups of filter chips, a button that says how many results they leave and one that resets them.

use nsh_core::prelude::*;

use crate::{
    BadgeVariant, ButtonVariant, badge, button, chip_select,
    styled::{form::frame, look::{self, says}, text::typeset},
    tokens::{color, space, text},
};

/// The look of a [`FilterPanel`]; `card` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FilterPanelVariant {
    /// A card.
    #[default]
    Card,
    /// No frame, for a sidebar or a sheet.
    Plain,
}

/// The props of [`FilterPanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterPanelProps {
    /// The title; a count of the chosen options stands beside it.
    pub title: Prop<SharedString>,
    /// The groups' names; a group without a name or without options is left out.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// Each group's options in one string, separated by ` / `, in the order of `groups`.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The label of the button that applies the filters; `{n}` is `results`, and empty shows no button.
    pub apply: Prop<SharedString>,
    /// The label of the button that turns every chip off; empty shows no button.
    pub reset: Prop<SharedString>,
    /// How many results the chosen options leave; update it on `change`.
    #[prop(default)]
    pub results: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FilterPanelVariant>,
}

/// What a [`FilterPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterPanelEvent {
    /// A chip was pressed: the chosen options of every group, in order.
    Change(Vec<String>),
    /// The apply button was pressed: the chosen options.
    Apply(Vec<String>),
    /// The reset button was pressed; every chip is off.
    Reset,
}

/// What separates a group's options.
const SPLIT: &str = " / ";

/// The apply button's share of the room left on a line with reset; without room for both, each fills a line.
const LEAD: f32 = 999.0;

/// Options that `options` no longer has are left out of what is chosen.
#[component]
pub fn FilterPanel(props: FilterPanelProps, cx: Scope<FilterPanelEvent>) -> impl IntoElement {
    let picked = signal(Vec::<Vec<String>>::new());
    let offered = move |group: usize| props.options.with(|o| o.get(group).filter(|_| props.groups.with(|g| g.get(group).is_some_and(|g| says(g)))).map(|g| g.split(SPLIT).filter(|o| says(o)).map(|o| SharedString::from(o.to_string())).collect::<Vec<_>>())).unwrap_or_default();
    let chosen = move |group: usize| {
        let on = picked.with(|p| p.get(group).cloned()).unwrap_or_default();
        offered(group).into_iter().filter(|o| on.iter().any(|p| **p == **o)).collect::<Vec<_>>()
    };
    let all = move || (0..props.groups.with(Vec::len)).flat_map(chosen).map(|o| o.to_string()).collect::<Vec<_>>();
    let count = computed(move || all().len());
    let named = move || props.groups.with(|g| (0..g.len()).filter(|at| !offered(*at).is_empty()).collect::<Vec<_>>());
    let group = move |at: ReadSignal<usize>, _: ReadSignal<usize>| {
        let at = at.get_untracked();
        chip_select()
            .label(Prop::bind(move || props.groups.with(|g| g.get(at).cloned()).unwrap_or_default()))
            .items(Prop::bind(move || offered(at)))
            .value(Prop::bind(move || chosen(at)))
            .on_change(move |on: &Vec<String>| {
                picked.update(|p| {
                    p.resize(p.len().max(at + 1), Vec::new());
                    p[at] = on.clone();
                });
                cx.emit(FilterPanelEvent::Change(untracked(all)));
            })
    };
    let tally = when(move || count.get() > 0, move || badge().label(Prop::bind(move || SharedString::from(count.get().to_string()))).variant(BadgeVariant::Secondary));
    let apply = look::named(move || props.apply.get(), move || {
        button()
            .label(Prop::bind(move || SharedString::from(props.apply.with(|a| a.replace("{n}", &props.results.get().to_string())))))
            .on_press(move || cx.emit(FilterPanelEvent::Apply(untracked(all))))
    });
    let reset = when(move || props.reset.with(|r| says(r)), move || {
        view().flex_grow(1.0).max_w(relative(1.0)).child(button().label(props.reset).variant(ButtonVariant::Outline).on_press(move || {
            picked.set(Vec::new());
            cx.emit(FilterPanelEvent::Reset);
        }))
    });
    frame(view(), move || props.variant.get() == FilterPanelVariant::Plain)
        .role(AccessibilityRole::Group)
        .label(props.title)
        .max_w(space::S16 * 6.0)
        .child(
            view()
                .flex_row()
                .gap(space::S2)
                .child(typeset(text(props.title), text::TITLE).flex_shrink(1.0).role(AccessibilityRole::Header).text_color(color::foreground))
                .child(view().h(text::TITLE.line_height).justify_center().child(tally)),
        )
        .child(each(named, |at: &usize| *at, group))
        .child(view().flex_row().flex_wrap().gap(space::S2).child(reset).child(view().flex_grow(LEAD).max_w(relative(1.0)).child(apply)))
}
