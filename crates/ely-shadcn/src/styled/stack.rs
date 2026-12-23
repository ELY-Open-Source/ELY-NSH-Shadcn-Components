//! 0098 Stack: the layout primitive; children side by side while they fit and stacked on narrow screens, its other looks a box, a row, a column, a grid, a page column, a centered field or a safe-area inset, on the 8 pt grid (reference image 1 panel grid, image 7 dashboard columns).

use nsh_core::prelude::*;

use crate::{
    Size,
    tokens::{size, space},
};

/// How a [`Stack`] lays out its children; `fold` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum StackVariant {
    /// Side by side while each gets 256 pt, stacked on narrower screens.
    #[default]
    Fold,
    /// Alias 0097 Box: a column padded by the gap, no layout of its own.
    Plain,
    /// Alias 0099 HStack: a row, centered across it, wrapping when full.
    Row,
    /// Alias 0100 VStack: a column, stretched across it.
    Column,
    /// Alias 0101 Grid: equal columns, `columns` of them, fewer and even where a cell would be under 176 pt.
    Grid,
    /// Alias 0104 Container: a page column at most 960 pt wide, centered, padded at its sides.
    Container,
    /// Alias 0105 Center: children centered both ways in the space it gets.
    Center,
    /// Alias 0107 SafeArea: padded clear of notches, bars and rounded corners.
    Safe,
}

/// The props of [`Stack`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StackProps {
    /// The layout.
    #[prop(default)]
    pub variant: Prop<StackVariant>,
    /// The gap between children: 8 pt, 4 pt small, 16 pt large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The grid look's column count.
    #[prop(default = 2)]
    pub columns: Prop<u16>,
    /// The children.
    pub children: Prop<Children>,
}

/// The gap at `size`.
fn gap(size: Size) -> Points {
    match size {
        Size::Small => space::S1,
        Size::Default => space::S2,
        Size::Large => space::S4,
    }
}

/// The narrowest a stack cell gets before the stack folds to a column.
const STACK_CELL: f32 = space::S9.0 * 4.0;

/// The narrowest a grid cell gets before the grid takes fewer columns.
const GRID_CELL: f32 = size::CONTROL.0 * 5.5;

/// The widest a container gets.
const CONTAINER: f32 = space::S9.0 * 15.0;

/// A layout box; switching the look lays the same children out again; in a row it narrows to the space left, never below its content's height.
#[component]
pub fn Stack(props: StackProps) -> impl IntoElement {
    let (variant, size, children) = (props.variant, props.size, props.children);
    let g = move || gap(size.get());
    let wide = signal(f32::INFINITY);
    let across = move || {
        let n = props.columns.get().max(1);
        let fit = (((wide.get() + g().0) / (GRID_CELL + g().0)) as u16).clamp(1, n);
        n.div_ceil(n.div_ceil(fit))
    };
    dynamic(move || {
        let layout = match variant.get() {
            StackVariant::Plain => view().gap(g).p(g),
            StackVariant::Fold => view().grid().grid_template_columns(SharedString::from(format!("repeat(auto-fit, minmax({STACK_CELL}px, 1fr))"))).gap(g),
            StackVariant::Row => view().flex_row().flex_wrap().items_center().gap(g),
            StackVariant::Column => view().items_stretch().gap(g),
            StackVariant::Grid => view().grid().grid_cols(across).gap(g).on_layout(move |frame: &Bounds<Points>| wide.set(frame.size.width.0)),
            StackVariant::Container => view().w_full().max_w(px(CONTAINER)).self_center().px(move || g() * 2.0).gap(g),
            StackVariant::Center => view().flex_grow(1.0).items_center().justify_center().gap(g),
            StackVariant::Safe => view().p_safe_area().gap(g),
        };
        layout.flex_shrink(1.0).min_h(auto()).child(children).into_element()
    })
}
