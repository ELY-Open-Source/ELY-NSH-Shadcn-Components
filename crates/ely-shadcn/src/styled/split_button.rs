//! 0005 SplitButton: a main action joined to a chevron that opens its other actions.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::{touch_min, live_slop},
    styled::{
        button::{ButtonVariant, height},
        button_group::{joined, seam},
        icon::{IconGlyph, icon},
        look::{popup, popup_away, scrim_style, turn},
        menu_item::menu_item,
    },
    tokens::{size, space},
};

/// The look of a [`SplitButton`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SplitButtonVariant {
    /// A border over the page.
    #[default]
    Outline,
    /// A quiet fill.
    Secondary,
    /// Filled in the primary color.
    Primary,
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
    /// The height: 32, 36 or 40 pt.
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

/// The main action, and a chevron that turns over as it opens the menu of `items`.
#[component]
pub fn SplitButton(props: SplitButtonProps, cx: Scope<SplitButtonEvent>) -> impl IntoElement {
    let size = props.size;
    let look = move || match props.variant.get() {
        SplitButtonVariant::Outline => ButtonVariant::Outline,
        SplitButtonVariant::Secondary => ButtonVariant::Secondary,
        SplitButtonVariant::Primary => ButtonVariant::Default,
    };
    let open = signal(false);
    let part = move || {
        nsh_base::button()
            .disabled(props.disabled)
            .hit_slop(move || live_slop(props.disabled.get(), nsh_core::Size::new(size::TOUCH_MIN, height(size.get()))))
            .min_w(touch_min())
            .items_center()
            .justify_center()
            .h(move || height(size.get()))
    };
    let main = joined(part(), look, || true, || false)
        .on_press(move || cx.emit(SplitButtonEvent::Press))
        .px(move || if size.get() == Size::Small { space::S3 } else { space::S4 })
        .child(text(props.label).number_of_lines(1));
    let chevron = joined(part(), look, || false, || true)
        .accessibility_label(move || Some(props.more.get()))
        .px(space::S2)
        .child(turn(view(), open).child(icon().glyph(IconGlyph::ChevronDown).size(Size::Small)));
    let item = move |name: ReadSignal<SharedString>, index: ReadSignal<usize>| menu_item().label(name).on_select(move || cx.emit(SplitButtonEvent::Select(index.get_untracked() as u32)));
    let menu = nsh_base::menu()
        .align(Align::End)
        .offset(space::S1)
        .margin(space::S2)
        .popup_style(|s| popup(s).origin_top_right().min_w(space::S16 * 3.0))
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .backdrop_style(scrim_style)
        .on_open_change(move |e: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::OpenChange(next, _) = e {
                open.set(*next);
            }
        })
        .trigger(chevron)
        .child(each(props.items, SharedString::clone, item));
    view().flex_row().self_start().gap(move || seam(look())).child(main).child(menu)
}
