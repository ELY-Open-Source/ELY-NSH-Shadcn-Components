//! 0286 SplitPane: two titled panes and the line between them, whose grip a drag or the arrow keys move.

use nsh_base::{ResizeHandleContext, h_resizable, resizable_panel, v_resizable};
use nsh_core::prelude::*;

use crate::{
    adaptive::touch_min,
    styled::{data_table::frame, look::named, text::typeset},
    tokens::{color, motion, opacity, size, space, stroke, text},
};

/// The look of a [`SplitPane`]; `columns` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SplitPaneVariant {
    /// Side by side on the desktops, one over the other on phones.
    #[default]
    Columns,
    /// One over the other everywhere.
    Rows,
}

/// The props of [`SplitPane`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplitPaneProps {
    /// What screen readers call the line between the panes.
    pub label: Prop<SharedString>,
    /// The two panes' titles; the share each pane takes stands across from it.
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
    /// The line was moved: the first pane's share, in percent.
    #[args(share)]
    Resize(u32),
}

/// The height of both panes.
const HEIGHT: Points = px(space::S16.0 * 4.0);

/// The least of a pane.
const LEAST: Points = px(size::CONTROL_LARGE.0 * 2.0);

/// The width of the grip at rest, and how much thicker it gets under a pointer.
const GRIP: (Points, f32) = (space::S1, 1.5);

/// The colors of the line between panes by state; at rest it shows only while `drawn`, as panes with borders of their own need none.
pub(crate) fn line_states(drawn: bool) -> SharedString {
    let rest = if drawn { "bg-border" } else { "bg-transparent" };
    format!("{rest} transition-colors motion-reduce:transition-none group-hover:bg-ring group-active:bg-ring group-focus-visible:bg-ring").into()
}

/// The grip on the line between panes: it thickens under a pointer, darkens while held and is ringed by the keyboard.
pub(crate) fn grip_states() -> SharedString {
    let (width, wider) = GRIP;
    let ring = format!("group-focus-visible:ring-[{}px] group-focus-visible:ring-ring/{}", stroke::RING.0, opacity::RING * 100.0);
    format!(
        "h-[{}px] w-[{}px] rounded-full bg-muted-foreground transition motion-reduce:transition-none duration-[{}ms] group-hover:scale-x-[{wider}] group-hover:bg-foreground group-active:scale-x-[{wider}] group-active:bg-primary {ring}",
        space::S6.0,
        width.0,
        motion::FAST,
    )
    .into()
}

/// What takes touches around the grip, as wide as a finger; nothing with a pointer, which the line's own band serves.
pub(crate) fn grip_target(_: &ResizeHandleContext) -> View {
    view().size_full().items_center().justify_center().child(view().absolute().size(touch_min()))
}

/// The share of `a` beside `b`, in percent.
fn percent(a: f32, b: f32) -> u32 {
    if a + b > 0.0 { (a / (a + b) * 100.0).round() as u32 } else { 0 }
}

/// Two panes that keep 80 pt each and read out their share as the line moves.
#[component]
pub fn SplitPane(props: SplitPaneProps, cx: Scope<SplitPaneEvent>) -> impl IntoElement {
    let across = move || props.variant.get() == SplitPaneVariant::Columns && is_desktop();
    let extent = (signal(0.0_f32), signal(0.0_f32));
    // The first pane's share; the second has the rest, so that both add up to 100.
    let share = move || percent(extent.0.get(), extent.1.get());
    let pane = move |i: usize| {
        let of = move |list: Prop<Vec<SharedString>>| list.with(|l| l.get(i).cloned().unwrap_or_default());
        let length = if i == 0 { extent.0 } else { extent.1 };
        let reading = move || if extent.0.get() <= 0.0 { SharedString::default() } else { format!("{}%", if i == 0 { share() } else { 100 - share() }).into() };
        view()
            .size_full()
            .gap(space::S1)
            .p(space::S4)
            .overflow_hidden()
            .on_layout(move |b: &Bounds<Points>| length.set(if across() { b.size.width.0 } else { b.size.height.0 }))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(space::S2)
                    .child(view().flex_shrink(1.0).child(named(move || of(props.panes), move || typeset(text(move || of(props.panes)).number_of_lines(1), text::LABEL).role(AccessibilityRole::Header).text_color(color::card_foreground))))
                    .child(named(reading, move || typeset(text(reading), text::CAPTION).tabular_nums().text_color(color::muted_foreground))),
            )
            .child(named(move || of(props.bodies), move || typeset(text(move || of(props.bodies)), text::BODY).text_color(color::muted_foreground)))
    };
    let split = dynamic(move || {
        let group = if across() { h_resizable() } else { v_resizable() };
        group
            .handle_accessibility_label(move || Some(props.label.get()))
            .handle_class(Some(line_states(true)))
            .handle_thumb_class(Some(grip_states()))
            .render_handle(grip_target)
            .on_resize(move |sizes: &Vec<Points>| {
                if let [first, second, ..] = sizes[..] {
                    cx.emit(SplitPaneEvent::Resize(percent(first.0, second.0)));
                }
            })
            .child(resizable_panel().min_size(LEAST).child(pane(0)))
            .child(resizable_panel().min_size(LEAST).child(pane(1)))
    });
    frame(view()).w_full().h(HEIGHT).child(split)
}
