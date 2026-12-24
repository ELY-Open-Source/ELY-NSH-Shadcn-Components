//! 0134 SortMenu: a button that says how a list is sorted and drops the fields and the two directions to sort by.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        button::face,
        icon::{IconGlyph, IconVariant, icon},
        look::{popup, popup_away, says, scrim_style},
        text::{fill, typeset},
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`SortMenu`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SortMenuVariant {
    /// A bordered button.
    #[default]
    Outline,
    /// No border until a pointer is on it, for toolbars and table heads.
    Ghost,
}

/// Which way a [`SortMenu`] sorts; `ascending` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SortDirection {
    /// Smallest first.
    #[default]
    Ascending,
    /// Largest first.
    Descending,
}

/// The props of [`SortMenu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SortMenuProps {
    /// The quiet words before the chosen field.
    pub label: Prop<SharedString>,
    /// The fields to sort by; one without a name is left out.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// The chosen field's index, the last one's for any past it; the menu keeps what is chosen until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The direction; kept like `value`.
    #[prop(default)]
    pub direction: Prop<SortDirection>,
    /// The name of the ascending direction; empty leaves it out.
    pub ascending: Prop<SharedString>,
    /// The name of the descending direction; empty leaves it out.
    pub descending: Prop<SharedString>,
    /// What screen readers say for the button, `{name}` the field and `{field}` the direction; empty reads what it shows.
    pub trigger: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SortMenuVariant>,
}

/// What a [`SortMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SortMenuEvent {
    /// A field or a direction was chosen: the field's index, and whether the largest comes first.
    #[args(key, descending)]
    Change(u32, bool),
}

/// A row of the menu.
#[derive(Clone, Copy)]
enum Pick {
    Key(u32),
    Down(bool),
}

/// The arrow at the button's end points up while ascending and turns over as the direction flips.
#[component]
pub fn SortMenu(props: SortMenuProps, cx: Scope<SortMenuEvent>) -> impl IntoElement {
    let descending = move |d: SortDirection| d == SortDirection::Descending;
    let (key, down, open) = (signal(props.value.get_untracked()), signal(descending(props.direction.get_untracked())), signal(false));
    effect(move || key.set(props.value.get()));
    effect(move || down.set(descending(props.direction.get())));
    let turn = move |down: bool| if down { 90.0 } else { -90.0 };
    let angle = animated_value(turn(down.get_untracked()));
    effect(move || animate(&angle, turn(down.get()), motion::BASE, motion::OUT));
    let fields = computed(move || props.keys.with(|keys| (0..keys.len() as u32).filter(|k| says(&keys[*k as usize])).collect::<Vec<_>>()));
    // A field that went, or has no name, gives way to the named one before it, else to the first.
    let at = computed(move || fields.with(|f| f.iter().rfind(|k| **k <= key.get()).or(f.first()).copied()));
    // Without a field there is nothing to open.
    effect(move || {
        if at.get().is_none() {
            open.set(false);
        }
    });
    let on = move |pick: Pick| match pick {
        Pick::Key(k) => at.get() == Some(k),
        Pick::Down(d) => down.get() == d,
    };
    let named = move |pick: Pick| match pick {
        Pick::Key(k) => props.keys.with(|keys| keys.get(k as usize).cloned().unwrap_or_default()),
        Pick::Down(true) => props.descending.get(),
        Pick::Down(false) => props.ascending.get(),
    };
    let field = move || at.get().map(|k| named(Pick::Key(k))).unwrap_or_default();
    let row = move |pick: Pick| {
        let row = nsh_base::menu_item()
            .checked(move || Some(on(pick)))
            .role(Some(AccessibilityRole::MenuItemRadio))
            .accessibility_label(move || Some(named(pick)))
            .on_select(move || {
                match pick {
                    Pick::Key(k) => key.set(k),
                    Pick::Down(d) => down.set(d),
                }
                if let Some(key) = at.get_untracked() {
                    cx.emit(SortMenuEvent::Change(key, down.get_untracked()));
                }
            })
            .flex_row()
            .items_center()
            .gap(space::S2)
            .h(touch_height(size::CONTROL_SMALL))
            .px(space::S2)
            .rounded(radius::SM)
            .text_color(color::popover_foreground)
            .hover(|s| s.bg(color::accent))
            .focus(|s| s.bg(color::accent))
            .child(typeset(text(move || named(pick)).number_of_lines(1), text::BODY).flex_1())
            .child(view().w(size::ICON_SMALL).child(when(move || on(pick), || icon().glyph(IconGlyph::Check).size(Size::Small))));
        state_transition(row)
    };
    let trigger = nsh_base::button()
        .accessibility_label(move || {
            let (field, direction) = (field(), named(Pick::Down(down.get())));
            Some(SharedString::from(props.trigger.with(|t| fill(t, &[("name", &field), ("field", &direction)])))).filter(|words| says(words))
        })
        .hit_slop(touch_slop(nsh_core::Size::new(size::TOUCH_MIN, size::CONTROL_SMALL)))
        .flex_row()
        .items_center()
        .gap(space::S2)
        .max_w(relative(1.0))
        .h(size::CONTROL_SMALL)
        .px(space::S3);
    let trigger = face(trigger, move || if props.variant.get() == SortMenuVariant::Ghost { ButtonVariant::Ghost } else { ButtonVariant::Outline })
        .style_when(move || open.get(), |s| s.bg(color::accent))
        .child(typeset(text(props.label).number_of_lines(1), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground))
        .child(typeset(text(field).number_of_lines(1), text::LABEL).flex_shrink(1.0))
        .child(view().bind_transform(TransformKind::Rotate, &angle).child(icon().glyph(IconGlyph::ArrowRight).variant(IconVariant::Muted).size(Size::Small)));
    let directed = move |down: bool| says(&named(Pick::Down(down)));
    nsh_base::menu()
        .style_when(move || at.get().is_none(), |s| s.hidden())
        .open(move || Some(open.get()))
        .on_open_change(move |e: &nsh_base::MenuEvent| {
            if let nsh_base::MenuEvent::OpenChange(next, _) = e {
                open.set(*next);
            }
        })
        .offset(space::S1)
        .popup_style(popup)
        .popup_starting_style(popup_away)
        .popup_ending_style(popup_away)
        .backdrop_style(scrim_style)
        .trigger(trigger)
        .child(
            view()
                .min_w(space::S16 * 3.0)
                .child(each(fields, |k: &u32| *k, move |k: ReadSignal<u32>, _: ReadSignal<usize>| row(Pick::Key(k.get_untracked()))))
                .child(when(move || directed(false) || directed(true), || nsh_base::menu_separator().h(stroke::BORDER).my(space::S1).mx(-space::S1).bg(color::border)))
                .child(when(move || directed(false), move || row(Pick::Down(false))))
                .child(when(move || directed(true), move || row(Pick::Down(true)))),
        )
}
