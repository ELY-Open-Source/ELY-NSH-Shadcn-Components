//! 0016 SearchField: a query box with a search glyph and a clear key (reference image 3 COMMANDPALETTE search row).

use nsh_core::{keymap::When, AutoCapitalize, ReturnKeyType, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_slop},
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, IconVariant, icon, side},
        text_field::{entry, field_height},
    },
    tokens::{color, motion, radius, space, stroke},
};

/// The look of a [`SearchField`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum SearchFieldVariant {
    /// A bordered box on the page.
    #[default]
    Outline,
    /// A borderless row over a hairline, at the top of a palette or list (image 3 COMMANDPALETTE).
    Quiet,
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
    /// What screen readers say for the clear key.
    pub clear: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<SearchFieldVariant>,
    /// The box height: 32, 24 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing; drawn gray with a dashed border.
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
    /// The clear key or Escape emptied it.
    Clear,
    /// The box took (`true`) or lost (`false`) the keyboard focus.
    Focus(bool),
}

/// A search box: the clear key pops in once there is a query; it and Escape empty the box and keep the focus in it.
#[component]
pub fn SearchField(props: SearchFieldProps, cx: Scope<SearchFieldEvent>) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let quiet = move || variant.get() == SearchFieldVariant::Quiet;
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
    let field = nsh_base::input()
        .element_ref(&field_ref)
        .value(typed)
        .placeholder(move || props.placeholder.get().to_string())
        .label(props.label)
        .disabled(props.disabled)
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
        .on_submit(move |text: &str| cx.emit(SearchFieldEvent::Submit(text.to_string())));
    let frame = view()
        .role(AccessibilityRole::Search)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .px(move || if size.get() == Size::Small { space::S2 } else { space::S3 })
        .h(move || touch_height(field_height(size.get())))
        .rounded(move || if quiet() { radius::NONE } else { radius::MD })
        .border(move || if quiet() { stroke::BORDER } else { stroke::BORDER })
        .border_t(move || if quiet() { space::S0 } else { stroke::BORDER })
        .border_x(move || if quiet() { space::S0 } else { stroke::BORDER })
        .bg(move || if quiet() { color::popover() } else { color::card() })
        .border_color(move || if quiet() { color::border() } else { color::input() })
        .focus_within(|s| s.border_color(color::ring))
        .disabled(props.disabled)
        .disabled_style(|s| s.bg(color::background).border_dashed().border_color(color::muted_foreground).text_color(color::muted_foreground))
        .child(icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small))
        .child(entry(field, size, Prop::from(false)))
        .child(dynamic(move || {
            (!empty.get()).then(|| {
                let pop = animated_value(0.0);
                animate(&pop, 1.0, motion::FAST, motion::OUT);
                state_transition(
                    nsh_base::button()
                        .accessibility_label(move || Some(props.clear.get()))
                        .disabled(props.disabled)
                        .on_press(clear)
                        .hit_slop(move || {
                            let glyph = side(Size::Small);
                            touch_slop(nsh_core::Size::new(glyph, glyph))
                        })
                        .rounded(radius::SM)
                        .text_color(color::muted_foreground)
                        .hover(|s| s.text_color(color::foreground))
                        .focus(|s| s.text_color(color::ring))
                        .bind_transform(TransformKind::Scale, &pop)
                        .child(icon().glyph(IconGlyph::Close).size(Size::Small)),
                )
            })
        }));
    state_transition(frame)
}
