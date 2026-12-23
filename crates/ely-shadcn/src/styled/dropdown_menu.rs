//! 0170 DropdownMenu: one setting picked from a menu, its name and the choice on the button that opens it.

use nsh_core::{element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    styled::{
        button::{ButtonVariant, height},
        look::{popup_away, scrim_style},
        menu::{DROP, chevron, choice, hugged, opener, rows, surface},
        text::typeset,
    },
    tokens::{color, size, space, text},
};

/// The look of a [`DropdownMenu`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DropdownMenuVariant {
    /// A bordered button with the setting's name before the choice.
    #[default]
    Outline,
    /// The choice alone, no border until a pointer is on it, for toolbars and headings.
    Ghost,
}

/// The props of [`DropdownMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropdownMenuProps {
    /// What screen readers call the menu.
    pub label: Prop<SharedString>,
    /// The setting's name, on the button; screen readers hear it before the choice in both looks, and `label` without either.
    #[prop(default)]
    pub trigger: Prop<SharedString>,
    /// The choices.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The index of the choice made; the menu keeps what is picked until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DropdownMenuVariant>,
    /// The button's height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DropdownMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropdownMenuEvent {
    /// A choice was made: its index.
    #[args(index)]
    Change(u32),
}

/// A button and the menu it opens, the choice checked; an index past the choices shows the setting's name alone.
#[component]
pub fn DropdownMenu(props: DropdownMenuProps, cx: Scope<DropdownMenuEvent>) -> impl IntoElement {
    let ghost = move || props.variant.get() == DropdownMenuVariant::Ghost;
    let value = linked_signal(move || props.value.get() as usize);
    let open = signal(false);
    let name = move |i: usize| props.items.with(|t| t.get(i).cloned().unwrap_or_default());
    let chosen = computed(move || name(value.get()));
    let named = move || !props.trigger.with(|t| t.is_empty()) && (!ghost() || chosen.with(|c| c.is_empty()));
    let item = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        choice(move || name(i), move || value.get() == i, move || {
            value.set(i);
            cx.emit(DropdownMenuEvent::Change(i as u32));
        })
    };
    let button = opener(nsh_base::button(), move || if ghost() { ButtonVariant::Ghost } else { ButtonVariant::Outline })
        .accessibility_label(move || {
            let said = format!("{} {}", props.trigger.get(), chosen.get());
            Some(if said.trim().is_empty() { props.label.get() } else { SharedString::from(said.trim().to_string()) })
        })
        .hit_slop(move || touch_slop(nsh_core::Size::new(size::TOUCH_MIN, height(props.size.get()))))
        .h(move || height(props.size.get()))
        .pl(move || if props.size.get() == Size::Small { space::S2_5 } else { space::S3 })
        .pr(move || if props.size.get() == Size::Small { space::S2 } else { space::S2_5 })
        .child(dynamic(move || named().then(|| typeset(text(props.trigger).number_of_lines(1), text::BODY).text_color(color::muted_foreground))))
        .child(dynamic(move || chosen.with(|c| !c.is_empty()).then(|| text(move || chosen.get()).number_of_lines(1).flex_shrink(1.0))))
        .child(chevron(open));
    let menu = nsh_base::menu()
        .offset(DROP)
        .margin(space::S2)
        .popup_style(surface)
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .backdrop_style(scrim_style)
        .on_open_change(move |e: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::OpenChange(next, _) = e {
                open.set(*next);
            }
        })
        .trigger(button)
        .child(rows().role(AccessibilityRole::Group).label(props.label).child(each(move || (0..props.items.with(Vec::len)).collect::<Vec<_>>(), |i: &usize| *i, item)));
    hugged(menu)
}
