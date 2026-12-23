//! 0287 DockLayout: panels in tab groups that the user drags between groups, onto a group's edge to split it, or into the bottom dock (reference image 3 inspector panels, image 10 hatching).

use nsh_base::dock::{DockAreaApi, DockAreaLayout, DockDropIndicator, DockLayout as Layout, DockPanel, DockPlacement, DockRegion, DockTab, PanelId, dock_area};
use nsh_core::prelude::*;

use crate::{
    IconGlyph, Size, icon,
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`DockLayout`]; `framed` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DockLayoutVariant {
    /// Groups in ink frames; the shown tab is an ink block.
    #[default]
    Framed,
    /// Groups on hairlines; the shown tab carries a red rule.
    Flush,
}

/// The props of [`DockLayout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DockLayoutProps {
    /// What screen readers call the area.
    pub label: Prop<SharedString>,
    /// The panels' names: two in the left group, one in the right, the rest in the bottom dock.
    #[prop(default)]
    pub panels: Prop<Vec<SharedString>>,
    /// The panels' text.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The words: close {panel}, the drop target.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DockLayoutVariant>,
}

/// What a [`DockLayout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DockLayoutEvent {
    /// A panel became the shown tab of its group: its index.
    #[args(index)]
    Show(u32),
    /// A panel was closed: its index.
    #[args(index)]
    Close(u32),
}

fn index(panel: &PanelId) -> usize {
    panel.to_string().parse().unwrap_or(usize::MAX)
}

fn start(count: usize) -> DockAreaLayout {
    let tabs = |range: std::ops::Range<usize>| range.filter(|i| *i < count).fold(Layout::tabs(), |t, i| t.panel(i.to_string()));
    let center = Layout::h_split().child(tabs(0..2), None).child(tabs(2..3), None);
    if count > 3 { DockAreaLayout::new(center).with_dock(DockPlacement::Bottom, DockRegion::new(tabs(3..count))) } else { DockAreaLayout::new(center) }
}

/// A dock: a dragged tab leaves a dashed red target where it would land, groups split and close up as panels move, and phones show one group with the dock as a sheet.
#[component]
pub fn DockLayout(props: DockLayoutProps, cx: Scope<DockLayoutEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let name = move |i: usize| props.panels.with(|p| p.get(i).cloned().unwrap_or_default());
    let flush = move || props.variant.get() == DockLayoutVariant::Flush;
    let area = component_ref::<nsh_base::dock::DockArea>();
    let tab = move |t: &DockTab| {
        let (panel, on, closable) = (t.panel.clone(), t.active, t.closable);
        let i = index(&panel);
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(size::CONTROL)
            .pl(space::S3)
            .pr(space::S1)
            .border_r(stroke::HAIRLINE)
            .border_color(color::border)
            .bg(move || if on && !flush() { color::foreground() } else { color::card() })
            .child(typeset(text(name(i)), text::LABEL).uppercase().number_of_lines(1).text_color(move || if on && !flush() { color::background() } else if on { color::foreground() } else { color::muted_foreground() }))
            .child(when(move || closable, move || {
                let panel = panel.clone();
                state_transition(nsh_base::button())
                    .accessibility_label(move || Some(SharedString::from(word(0).replace("{panel}", &name(i)))))
                    .on_press(move || {
                        if let Some(api) = area.api::<DockAreaApi>() {
                            api.close_panel(panel.clone());
                        }
                    })
                    .size(size::CONTROL_SMALL)
                    .items_center()
                    .justify_center()
                    .rounded(radius::KEY)
                    .text_color(move || if on && !flush() { color::background() } else { color::muted_foreground() })
                    .hover(|s| s.bg(color::muted).text_color(color::foreground))
                    .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
                    .child(icon().glyph(IconGlyph::Close).size(Size::Small))
            }))
            .child(view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::BORDER).bg(move || if on && flush() { color::accent() } else { AdaptiveColor::TRANSPARENT }))
    };
    let panel = move |p: &DockPanel| {
        let i = index(&p.id);
        view()
            .size_full()
            .gap(space::S2)
            .p(space::S3)
            .bg(color::card)
            .border_t(stroke::BORDER)
            .border_color(color::foreground)
            .child(typeset(text(name(i)), text::MICRO).uppercase().text_color(color::muted_foreground))
            .child(typeset(text(props.bodies.with(|b| b.get(i).cloned().unwrap_or_default())), text::BODY).text_color(color::card_foreground))
    };
    let target = move |_: &DockDropIndicator| {
        view()
            .size_full()
            .items_center()
            .justify_center()
            .border(stroke::BORDER)
            .border_dashed()
            .border_color(color::accent)
            .bg(color::muted)
            .child(typeset(text(word(1)), text::MICRO).uppercase().px(space::S2).bg(color::card).text_color(color::accent))
    };
    view()
        .accessible(true)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .h(size::CONTROL_LARGE * 9.0)
        .border(move || if flush() { stroke::HAIRLINE } else { stroke::BORDER })
        .border_color(move || if flush() { color::border() } else { color::foreground() })
        .bg(color::background)
        .overflow_hidden()
        .child(
            dock_area()
                .default_layout(Some(start(props.panels.with_untracked(Vec::len))))
                .render_tab(tab)
                .render_panel(panel)
                .render_drop_indicator(target)
                .on_panel_active_change(move |e: &nsh_base::dock::DockAreaEvent| {
                    if let nsh_base::dock::DockAreaEvent::PanelActiveChange(p, true) = e {
                        cx.emit(DockLayoutEvent::Show(index(p) as u32));
                    }
                })
                .on_panel_remove(move |p: &PanelId| cx.emit(DockLayoutEvent::Close(index(p) as u32)))
                .component_ref(&area)
                .size_full(),
        )
}
