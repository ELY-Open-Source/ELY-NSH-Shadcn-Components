//! 0005 SplitButton: a main action and a chevron opening its other actions (reference image 2 EXPORT ▾ / RUN NOW ▾ / ACTIONS).

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_height, touch_min, touch_slop},
    styled::{
        button::{ButtonVariant, colors, face, height},
        icon::{IconGlyph, icon},
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`SplitButton`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SplitButtonVariant {
    /// Bone fill, ink border (image 2 EXPORT).
    #[default]
    Outline,
    /// Ink fill.
    Primary,
    /// Accent fill (image 2 RUN NOW).
    Accent,
}

/// The props of [`SplitButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SplitButtonProps {
    /// The main action's label.
    pub label: Prop<SharedString>,
    /// The other actions' labels, in the menu.
    pub items: Prop<Vec<SharedString>>,
    /// What screen readers call the chevron.
    pub more: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SplitButtonVariant>,
    /// The height: 32, 40 or 48 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses on either part.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`SplitButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SplitButtonEvent {
    /// The main action was pressed.
    Press,
    /// The menu's action at `index` was chosen.
    #[args(index)]
    Select(u32),
}

/// The main action and a chevron in one 2 pt frame; the chevron opens a menu of `items`.
#[component]
pub fn SplitButton(props: SplitButtonProps, cx: Scope<SplitButtonEvent>) -> impl IntoElement {
    let variant = props.variant;
    let look = move || match variant.get() {
        SplitButtonVariant::Outline => ButtonVariant::Outline,
        SplitButtonVariant::Primary => ButtonVariant::Primary,
        SplitButtonVariant::Accent => ButtonVariant::Accent,
    };
    let inner = move || height(props.size.get()) - stroke::BORDER - stroke::BORDER;
    let corner = radius::MICRO - stroke::BORDER;
    let main = face(
        nsh_base::button()
            .disabled(props.disabled)
            .on_press(move || cx.emit(SplitButtonEvent::Press))
            .hit_slop(move || touch_slop(nsh_core::Size::new(touch_min(), inner())))
            .items_center()
            .justify_center()
            .h(inner)
            .min_w(touch_min)
            .px(move || if props.size.get() == Size::Small { space::S3 } else { space::S4 }),
        look,
    )
    .rounded(radius::NONE)
    .rounded_l(corner)
    .border(space::S0)
    .child(text(props.label).number_of_lines(1));
    let chevron = face(
        nsh_base::button()
            .disabled(props.disabled)
            .accessibility_label(move || Some(props.more.get()))
            .hit_slop(move || touch_slop(nsh_core::Size::new(touch_min(), inner())))
            .items_center()
            .justify_center()
            .size(inner)
            .min_w(touch_min),
        look,
    )
    .rounded(radius::NONE)
    .rounded_r(corner)
    .border(space::S0)
    .border_l(stroke::HAIRLINE)
    .border_color(move || colors(look()).2)
    .child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small));
    let label = text::LABEL;
    let item = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        nsh_base::menu_item()
            .accessibility_label(move || Some(name.get()))
            .on_select(move || cx.emit(SplitButtonEvent::Select(index.get_untracked() as u32)))
            .flex_row()
            .items_center()
            .h(move || touch_height(height(props.size.get())))
            .px(space::S4)
            .border_t(move || if index.get() > 0 { stroke::HAIRLINE } else { space::S0 })
            .border_color(color::border)
            .text_color(color::card_foreground)
            .hover(|s| s.bg(color::muted))
            .active(|s| s.bg(color::primary).text_color(color::primary_foreground))
            .child(
                text(name)
                    .number_of_lines(1)
                    .font_family(label.font)
                    .font_weight(FontWeight(label.weight))
                    .text_size(label.size)
                    .uppercase(),
            )
    };
    let menu = nsh_base::menu()
        .offset(space::S1)
        .popup_style(move |s| s.bg(color::card()).border(stroke::BORDER).border_color(color::border()).rounded(radius::MICRO).overflow_hidden())
        .backdrop_style(|s| s.bg(color::background()).opacity(0.6))
        .trigger(chevron)
        .child(each(props.items, SharedString::clone, item));
    view()
        .flex_row()
        .self_start()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if props.disabled.get() { color::disabled() } else { colors(look()).1 })
        .child(main)
        .child(menu)
}
