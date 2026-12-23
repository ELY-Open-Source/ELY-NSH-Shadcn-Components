//! 0286 SplitPane: two titled panes with a handle between them that a drag or the arrow keys move, each pane reading out its share (reference image 3 split inspector, image 4 LCD readouts).

use nsh_base::{ResizeHandleContext, ResizeHandleState, h_resizable, resizable_panel, v_resizable};
use nsh_core::prelude::*;

use crate::{
    adaptive::touch_slop,
    ProgressBarVariant, Size, progress_bar,
    styled::text::typeset,
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`SplitPane`]; `columns` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SplitPaneVariant {
    /// Side by side on the desktops, stacked on phones.
    #[default]
    Columns,
    /// Stacked everywhere.
    Rows,
}

/// The props of [`SplitPane`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplitPaneProps {
    /// What screen readers call the handle.
    pub label: Prop<SharedString>,
    /// The two panes' titles.
    #[prop(default)]
    pub panes: Prop<Vec<SharedString>>,
    /// The two panes' text.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SplitPaneVariant>,
}

/// What a [`SplitPane`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SplitPaneEvent {
    /// A drag of the handle ended: the first pane's share, in percent.
    #[args(share)]
    Resize(u32),
}

/// A split: the handle's grip turns red and widens while it is held, and both panes' share readouts count with the drag.
#[component]
pub fn SplitPane(props: SplitPaneProps, cx: Scope<SplitPaneEvent>) -> impl IntoElement {
    let across = move || props.variant.get() == SplitPaneVariant::Columns && is_desktop();
    let extent = (signal(0.0_f32), signal(0.0_f32));
    let share = move |i: usize| {
        let (a, b) = (extent.0.get(), extent.1.get());
        let total = a + b;
        if total <= 0.0 { 0 } else { ((if i == 0 { a } else { b }) / total * 100.0).round() as u32 }
    };
    let pane = move |i: usize| {
        let title = move || props.panes.with(|p| p.get(i).cloned().unwrap_or_default());
        let body = move || props.bodies.with(|p| p.get(i).cloned().unwrap_or_default());
        let length = if i == 0 { extent.0 } else { extent.1 };
        view()
            .size_full()
            .bg(color::card)
            .overflow_hidden()
            .on_layout(move |frame: &Bounds<Points>| length.set(if across() { frame.size.width.0 } else { frame.size.height.0 }))
            .child(
                view()
                    .px(space::S3)
                    .py(space::S2)
                    .border_b(stroke::BORDER)
                    .border_color(color::border)
                    .child(progress_bar().label(title).value(move || f64::from(share(i))).format("{value}%").variant(ProgressBarVariant::Segments).size(Size::Small)),
            )
            .child(typeset(text(body), text::BODY).p(space::S3).text_color(color::card_foreground))
    };
    let grip = move |c: &ResizeHandleContext| {
        let held = c.state.is_active();
        let hot = held || c.state == ResizeHandleState::Hovered;
        let row = across();
        view()
            .size_full()
            .items_center()
            .justify_center()
            .bg(if hot { color::primary() } else { color::foreground() })
            .child(
                view()
                    .w(if row { space::S2 } else { space::S8 })
                    .h(if row { space::S8 } else { space::S2 })
                    .rounded(radius::SM)
                    .border(stroke::BORDER)
                    .border_color(if hot { color::primary() } else { color::foreground() })
                    .bg(if held { color::primary() } else { color::card() })
                    .hit_slop(touch_slop(if row { nsh_core::Size::new(space::S2, space::S8) } else { nsh_core::Size::new(space::S8, space::S2) })),
            )
    };
    let report = move |_: &Vec<Points>| cx.emit(SplitPaneEvent::Resize(share(0)));
    view()
        .w_full()
        .h(size::CONTROL_LARGE * 6.0)
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .overflow_hidden()
        .child(dynamic(move || {
            let group = if across() { h_resizable() } else { v_resizable() };
            group
                .handle_accessibility_label(move || Some(props.label.get()))
                .render_handle(grip)
                .on_resize(report)
                .child(resizable_panel().min_size(size::CONTROL_LARGE * 2.0).child(pane(0)))
                .child(resizable_panel().min_size(size::CONTROL_LARGE * 2.0).child(pane(1)))
                .into_element()
        }))
}
