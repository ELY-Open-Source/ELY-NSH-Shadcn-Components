//! 0004 ButtonGroup: actions joined in one row that share their borders, round at the row's ends only.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    styled::button::{ButtonVariant, face, height},
    tokens::{radius, space, stroke},
};

/// The look of a [`ButtonGroup`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ButtonGroupVariant {
    /// Borders over the page.
    #[default]
    Outline,
    /// A quiet fill, the page showing between the actions.
    Secondary,
    /// Filled in the primary color, the page showing between the actions.
    Primary,
}

/// The props of [`ButtonGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ButtonGroupProps {
    /// The actions' labels, in order.
    pub items: Prop<Vec<SharedString>>,
    /// What screen readers call the group.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ButtonGroupVariant>,
    /// The height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses on any action.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`ButtonGroup`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ButtonGroupEvent {
    /// The action at `index` was pressed.
    #[args(index)]
    Press(u32),
}

/// The gap between joined parts in `look`: none where they share a border, else a hairline of the page.
pub(crate) fn seam(look: ButtonVariant) -> Points {
    if look == ButtonVariant::Outline { space::S0 } else { stroke::BORDER }
}

/// A part of a joined row in Button's `look`: round on the sides that end the row, its left border the one before's.
pub(crate) fn joined<E: ComponentBuilder + Styled>(
    element: E,
    look: impl Fn() -> ButtonVariant + Copy + 'static,
    first: impl Fn() -> bool + Copy + 'static,
    last: impl Fn() -> bool + Copy + 'static,
) -> E {
    let corner = |ends: bool| if ends { radius::MD } else { radius::NONE };
    face(element, look)
        .rounded_l(move || corner(first()))
        .rounded_r(move || corner(last()))
        .border_l(move || if first() || look() != ButtonVariant::Outline { stroke::BORDER } else { space::S0 })
        // A closure, as `face`'s own scale is: reactive styles beat static ones, whatever their order.
        .active(|s| s.scale(|| 1.0_f32))
        .focus_visible(|s| s.z_index(1))
}

/// Actions in one row, each its own press target and focus stop, scrolling sideways when they outrun the width.
#[component]
pub fn ButtonGroup(props: ButtonGroupProps, cx: Scope<ButtonGroupEvent>) -> impl IntoElement {
    let size = props.size;
    let look = move || match props.variant.get() {
        ButtonGroupVariant::Outline => ButtonVariant::Outline,
        ButtonGroupVariant::Secondary => ButtonVariant::Secondary,
        ButtonGroupVariant::Primary => ButtonVariant::Default,
    };
    let part = move |label: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let button = nsh_base::button()
            .disabled(props.disabled)
            .on_press(move || cx.emit(ButtonGroupEvent::Press(index.get_untracked() as u32)))
            .items_center()
            .justify_center()
            .h(move || touch_height(height(size.get())))
            .min_w(touch_min())
            .px(move || if size.get() == Size::Small { space::S3 } else { space::S4 });
        joined(button, look, move || index.get() == 0, move || index.get() + 1 == props.items.with(Vec::len)).child(text(label).number_of_lines(1))
    };
    view().self_start().max_w(relative(1.0)).flex_shrink(1.0).min_h(auto()).role(AccessibilityRole::Group).label(props.label).child(
        scroll()
            .horizontal()
            .m(-stroke::RING)
            .p(stroke::RING)
            .child(view().flex_row().gap(move || seam(look())).child(each(props.items, SharedString::clone, part))),
    )
}
