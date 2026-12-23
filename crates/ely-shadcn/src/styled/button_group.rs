//! 0004 ButtonGroup: actions side by side in one 2 pt frame, split by hairlines (reference image 2 segment rows).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    styled::button::{ButtonVariant, colors, face, height},
    tokens::{color, radius, space, stroke},
};

/// The look of a [`ButtonGroup`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ButtonGroupVariant {
    /// Bone segments in an ink frame.
    #[default]
    Outline,
    /// Ink segments.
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
    /// The height: 32, 40 or 48 pt.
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

/// Segments of Button's look sharing one frame, each its own press target and focus stop, scrolling sideways when they outrun the width.
#[component]
pub fn ButtonGroup(props: ButtonGroupProps, cx: Scope<ButtonGroupEvent>) -> impl IntoElement {
    let variant = props.variant;
    let look = move || match variant.get() {
        ButtonGroupVariant::Outline => ButtonVariant::Outline,
        ButtonGroupVariant::Primary => ButtonVariant::Primary,
    };
    let segment = move |label: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let segment = nsh_base::button()
            .disabled(props.disabled)
            .on_press(move || cx.emit(ButtonGroupEvent::Press(index.get_untracked() as u32)))
            .items_center()
            .justify_center()
            .h(move || touch_height(height(props.size.get()) - stroke::BORDER - stroke::BORDER))
            .min_w(touch_min)
            .px(move || if props.size.get() == Size::Small { space::S3 } else { space::S4 });
        face(segment, look)
            .rounded(radius::NONE)
            .border(space::S0)
            .border_l(move || if index.get() > 0 { stroke::BORDER } else { space::S0 })
            .border_color(move || colors(look()).1)
            .child(text(label).number_of_lines(1))
    };
    view()
        .self_start()
        .max_w(relative(1.0))
        .flex_shrink(1.0)
        .min_h(auto())
        .rounded(radius::MD)
        .border(stroke::BORDER)
        .border_color(move || if props.disabled.get() { color::muted_foreground() } else { colors(look()).1 })
        .overflow_hidden()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(scroll().horizontal().child(view().flex_row().child(each(props.items, SharedString::clone, segment))))
}
