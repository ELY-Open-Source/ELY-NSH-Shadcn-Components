//! 0287 DockLayout: panels in groups of tabs that are dragged between groups, onto an edge to split one, or into the dock at the bottom.

use nsh_base::dock::{DockAreaApi, DockAreaEvent, DockAreaLayout, DockDropIndicator, DockLayout as Layout, DockPanel, DockPlacement, DockRegion, DockTab, PanelId, dock_area};
use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    IconButtonVariant, IconGlyph, Size,
    adaptive::touch_height,
    icon_button,
    styled::{
        kanban::ground,
        look::{card, named, scrim_style},
        split_pane::{grip_states, grip_target, line_states},
        tabbed_document::{close_button, underline},
        text::typeset,
    },
    tokens::{color, opacity, radius, shadow, size, space, stroke, text},
};

/// The look of a [`DockLayout`]; `framed` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DockLayoutVariant {
    /// Each group on a card of its own, over a muted ground.
    #[default]
    Framed,
    /// The groups side by side in one frame, hairlines between them.
    Flush,
}

/// The props of [`DockLayout`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DockLayoutProps {
    /// What screen readers call the area and the lines between its groups.
    pub label: Prop<SharedString>,
    /// The panels' names: the first two in the left group, the third in the right one, the rest in the dock at the bottom.
    #[prop(default)]
    pub panels: Prop<Vec<SharedString>>,
    /// The panels' text.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The words: what screen readers call a tab's close button (`{panel}` its name), and the word where a dragged tab would land.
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

/// The height of the area.
const HEIGHT: Points = px(space::S16.0 * 6.0);

/// The width under which one group shows at a time.
const COMPACT: f32 = space::S16.0 * 9.0;

/// How many panels start in the center; the rest are in the dock.
const CENTER: usize = 3;

fn index(panel: &PanelId) -> usize {
    panel.to_string().parse().unwrap_or(usize::MAX)
}

fn start(count: usize) -> DockAreaLayout {
    let tabs = |range: std::ops::Range<usize>| range.filter(|i| *i < count).fold(Layout::tabs(), |t, i| t.panel(i.to_string()));
    let center = Layout::h_split().child(tabs(0..2), None).child(tabs(2..3), None);
    if count > CENTER { DockAreaLayout::new(center).with_dock(DockPlacement::Bottom, DockRegion::new(tabs(CENTER..count))) } else { DockAreaLayout::new(center) }
}

/// Groups split and close up as their panels move; where it is narrow one group shows, and a button brings the dock up as a sheet.
#[component]
pub fn DockLayout(props: DockLayoutProps, cx: Scope<DockLayoutEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let name = move |i: usize| props.panels.with(|p| p.get(i).cloned().unwrap_or_default());
    let body = move |i: usize| props.bodies.with(|b| b.get(i).cloned().unwrap_or_default());
    let framed = move || props.variant.get() == DockLayoutVariant::Framed;
    let area = component_ref::<nsh_base::dock::DockArea>();
    let wide = signal(0.0_f32);
    let narrow = computed(move || (wide.get() > 0.0).then(|| wide.get() < COMPACT));
    let closed = signal(Vec::<usize>::new());
    // Panels the app adds go to the center or the dock by their place; those it takes away leave.
    let known = signal(props.panels.with_untracked(Vec::len));
    effect(move || {
        let (count, before) = (props.panels.with(Vec::len), known.get_untracked());
        known.set(count);
        let Some(api) = area.api::<DockAreaApi>().filter(|_| count != before) else { return };
        for i in before..count {
            api.add_panel(PanelId::from(i.to_string()), Some(if i < CENTER { DockPlacement::Center } else { DockPlacement::Bottom }), None);
        }
        for i in (count..before).filter(|i| !closed.with_untracked(|c| c.contains(i))) {
            api.remove_panel(PanelId::from(i.to_string()));
        }
        closed.update(|c| c.retain(|i| *i < count));
    });
    // The panels of the dock, which name the button that brings it up.
    let docked = move || {
        let open = (CENTER..props.panels.with(Vec::len)).filter(|i| !closed.with(|c| c.contains(i)));
        open.map(|i| name(i).to_string()).collect::<Vec<_>>().join(", ")
    };
    let more = move |_: &DockTab| {
        when(
            move || narrow.get() == Some(true) && !docked().is_empty(),
            move || {
                let button = icon_button().glyph(IconGlyph::ChevronsUpDown).label(move || SharedString::from(docked())).variant(IconButtonVariant::Ghost).size(Size::Small);
                view().h(touch_height(size::CONTROL)).justify_center().px(space::S1_5).child(button.on_press(move || {
                    if let Some(api) = area.api::<DockAreaApi>() {
                        api.toggle_dock(DockPlacement::Bottom);
                    }
                }))
            },
        )
    };
    let tab = move |t: &DockTab| {
        let (panel, on, i) = (t.panel.clone(), t.active, index(&t.panel));
        let close = t.closable.then(|| {
            named(move || word(0), move || {
                let panel = panel.clone();
                close_button(
                    move || word(0).replace("{panel}", &name(i)).into(),
                    || false,
                    move || {
                        if let Some(api) = area.api::<DockAreaApi>() {
                            api.close_panel(panel.clone());
                        }
                    },
                )
            })
        });
        view()
            .relative()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .h(touch_height(size::CONTROL))
            .pl(space::S3)
            .pr(space::S1_5)
            .child(typeset(text(move || name(i)).number_of_lines(1), text::LABEL).text_color(if on { color::foreground } else { color::muted_foreground }))
            .children(close)
            .child(underline(move || on))
    };
    let panel = move |p: &DockPanel| {
        let i = index(&p.id);
        view().size_full().p(space::S4).child(typeset(text(move || body(i)), text::BODY).text_color(color::muted_foreground))
    };
    let target = move |_: &DockDropIndicator| {
        view()
            .size_full()
            .items_center()
            .justify_center()
            .rounded(radius::MD)
            .border(stroke::LINE)
            .border_color(color::primary)
            .bg(|| color::primary().opacity(opacity::TINT))
            .child(typeset(text(move || word(1)).number_of_lines(1), text::LABEL).text_color(color::foreground))
    };
    let preview = move |t: &DockTab| {
        let i = index(&t.panel);
        card(view()).rounded(radius::MD).shadow(shadow::XL).px(space::S3).py(space::S2).child(typeset(text(move || name(i)), text::LABEL))
    };
    let group = move |s: StyleRefinement| {
        s.bg(color::card)
            .overflow_hidden()
            .rounded(move || if framed() { radius::LG } else { radius::NONE })
            .border(move || if framed() { stroke::BORDER } else { space::S0 })
            .border_color(color::border)
            .m(move || if framed() { space::S1 } else { space::S0 })
    };
    let dock = dock_area()
        .default_layout(Some(start(props.panels.with_untracked(Vec::len))))
        .compact(narrow)
        .render_tab(tab)
        .render_toolbar(more)
        .render_panel(panel)
        .render_drop_indicator(target)
        .render_drag_preview(preview)
        .group_style(group)
        .tab_bar_style(|s| s.flex_row().items_center().border_b(stroke::BORDER).border_color(color::border))
        .tab_class(Some(SharedString::from(format!("focus-visible:inset-ring-[{}px] focus-visible:inset-ring-ring", stroke::LINE.0))))
        .handle_class(move || Some(line_states(!framed())))
        // The dock's own handle stands on its edge, half outside.
        .dock_class(Some(SharedString::from("overflow-visible")))
        .handle_thumb_class(Some(grip_states()))
        .render_handle(grip_target)
        .handle_accessibility_label(move || Some(props.label.get()))
        .sheet_style(|s| s.bg(color::popover).border_t(stroke::BORDER).border_color(color::border).rounded_t(radius::LG).shadow(shadow::LG))
        .backdrop_style(scrim_style)
        .on_panel_active_change(move |e: &DockAreaEvent| {
            if let DockAreaEvent::PanelActiveChange(p, true) = e {
                cx.emit(DockLayoutEvent::Show(index(p) as u32));
            }
        })
        .on_panel_remove(move |p: &PanelId| {
            if index(p) >= props.panels.with_untracked(Vec::len) {
                return;
            }
            closed.update(|c| c.push(index(p)));
            cx.emit(DockLayoutEvent::Close(index(p) as u32));
        })
        .component_ref(&area)
        .size_full();
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .h(HEIGHT)
        .rounded(move || if framed() { radius::XL } else { radius::LG })
        .border(move || if framed() { space::S0 } else { stroke::BORDER })
        .p(move || if framed() { space::S1 } else { space::S0 })
        .border_color(color::border)
        .bg(move || if framed() { ground() } else { color::card() })
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(dock)
}
