//! 0016 SearchField: a query box with a search icon, and a clear button once there is a query.

use nsh_core::{AutoCapitalize, ReturnKeyType, keymap::When, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, live_slop},
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, IconVariant, icon},
        look::{appear, dimmed, says},
        text_field::{entry, field_box, field_height},
    },
    tokens::{color, radius, size, space, stroke},
};

/// The look of a [`SearchField`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SearchFieldVariant {
    /// The field box.
    #[default]
    Outline,
    /// A row over a hairline, at the top of a list or a palette.
    Ghost,
}

/// The props of [`SearchField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SearchFieldProps {
    /// What screen readers say for the field.
    pub label: Prop<SharedString>,
    /// The query; the field keeps what is typed until the app sets another.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// What screen readers say for the clear button.
    pub clear: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SearchFieldVariant>,
    /// The height: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`SearchField`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchFieldEvent {
    /// The query changed: the new query.
    Change(String),
    /// Return was pressed: the query.
    Submit(String),
    /// The clear button or Escape emptied it.
    Clear,
    /// The box took (`true`) or lost (`false`) the keyboard focus.
    Focus(bool),
}

/// The room beside the text of a field box at `size`.
pub(crate) fn inset(size: Size) -> Points {
    if size == Size::Small { space::S2_5 } else { space::S3 }
}

/// A row over a hairline at `size`: a search field at the top of the list it filters.
pub(crate) fn search_row<E: Styled>(element: E, size: Prop<Size>) -> E {
    element
        .flex_row()
        .items_center()
        .gap(space::S2)
        .flex_shrink_0()
        .h(move || touch_height(field_height(size.get())))
        .px(move || inset(size.get()))
        .border_b(stroke::BORDER)
        .border_color(color::border)
}

/// The width and height of an [`end_button`] at `size`: 24, 28 or 32 pt; 44 pt wide and as tall as the box's inside on touch screens.
pub(crate) fn end_side(size: Size) -> nsh_core::Size<Points> {
    let side = touch_height(field_height(size) - space::S2);
    nsh_core::Size::new(side, if is_desktop() { side } else { size::TOUCH_MIN - stroke::BORDER * 2.0 })
}

/// A ghost button at the end of a field box at `size`, 4 pt from its edge or right at it on touch screens.
pub(crate) fn end_button<E: ComponentBuilder + Styled>(element: E, size: Prop<Size>) -> E {
    face(element, || ButtonVariant::Ghost)
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(move || end_side(size.get()).width)
        .h(move || end_side(size.get()).height)
        .mr(move || if is_desktop() { space::S1 } else { space::S0 } - inset(size.get()))
        .rounded(radius::SM)
        .text_color(color::muted_foreground)
        // The box fades as one.
        .disabled_style(|s| s.opacity(1.0))
}

/// Empties `query` once the field that writes it has no name left, and so does not show.
pub(crate) fn forget(query: Signal<String>, name: impl Fn() -> SharedString + 'static) {
    effect(move || {
        if !says(&name()) {
            query.set(String::new());
        }
    });
}

/// A search box: the clear button and Escape empty it and keep the focus in it.
#[component]
pub fn SearchField(props: SearchFieldProps, cx: Scope<SearchFieldEvent>) -> impl IntoElement {
    let (size, disabled) = (props.size, props.disabled);
    let typed = signal(props.value.get_untracked().to_string());
    effect(move || typed.set(props.value.get().to_string()));
    let empty = computed(move || typed.with(String::is_empty));
    let field_ref = element_ref();
    let clear = move || {
        typed.set(String::new());
        cx.emit(SearchFieldEvent::Change(String::new()));
        cx.emit(SearchFieldEvent::Clear);
        field_ref.focus();
    };
    let focused = signal(false);
    effect(move || {
        if focused.get() && !empty.get() {
            on_key_with("escape", KeyOptions { when: When::Always, ..KeyOptions::default() }, move |_| clear());
        }
    });
    let field = move || {
        nsh_base::input()
            .element_ref(&field_ref)
            .value(typed)
            .placeholder(move || props.placeholder.get().to_string())
            .label(props.label)
            .role(AccessibilityRole::Search)
            .disabled(disabled)
            .return_key_type(ReturnKeyType::Search)
            .auto_capitalize(AutoCapitalize::None)
            .auto_correct(false)
            .on_focus(move || {
                focused.set(true);
                cx.emit(SearchFieldEvent::Focus(true));
            })
            .on_blur(move || {
                focused.set(false);
                cx.emit(SearchFieldEvent::Focus(false));
            })
            .on_change(move |text: &str| {
                typed.set(text.to_string());
                cx.emit(SearchFieldEvent::Change(text.to_string()));
            })
            .on_submit(move |text: &str| cx.emit(SearchFieldEvent::Submit(text.to_string())))
    };
    let button = move || {
        let button = nsh_base::button().accessibility_label(move || Some(props.clear.get())).disabled(disabled).on_press(clear).hit_slop(move || live_slop(disabled.get(), end_side(size.get())));
        appear(view()).child(end_button(button, size).child(icon().glyph(IconGlyph::Close).size(Size::Small)))
    };
    view().child(dynamic(move || {
        let frame = match props.variant.get() {
            SearchFieldVariant::Outline => field_box(view(), size, Prop::from(false), disabled).h(move || touch_height(field_height(size.get()))),
            SearchFieldVariant::Ghost => search_row(view(), size).disabled(disabled).disabled_style(dimmed),
        };
        frame
            .child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small))
            .child(entry(field(), size, Prop::from(false)))
            .child(dynamic(move || (!empty.get() && !props.clear.with(|c| c.trim().is_empty())).then(button)))
    }))
}
