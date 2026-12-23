//! 0283 WindowTitleBar: the row a window draws as its title bar, the app's name, the open document and its unsaved mark, clear of the system's own buttons.

use nsh_core::{element::desktop::current_window, prelude::*};

use crate::{
    IconGlyph, IconVariant, Size,
    adaptive::touch_height,
    icon,
    styled::{
        look::appear,
        text::{measure, typeset},
    },
    tokens::{TypeStyle, color, radius, size, space, stroke, text},
};

/// The look of a [`WindowTitleBar`]; `leading` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum WindowTitleBarVariant {
    /// The name and the document at the left.
    #[default]
    Leading,
    /// The name and the document in the middle of the bar.
    Centered,
}

/// The props of [`WindowTitleBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct WindowTitleBarProps {
    /// The app's name.
    pub title: Prop<SharedString>,
    /// The open document's name or path; empty shows none, as does a bar too narrow for it.
    #[prop(default)]
    pub document: Prop<SharedString>,
    /// The word beside the unsaved mark; empty while the document is saved.
    #[prop(default)]
    pub edited: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<WindowTitleBarVariant>,
    /// The app's buttons at the right; they reach the bar's edges, as window controls do.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The gap between the name, the document and the mark.
const GAP: Points = space::S3;

/// A bar that moves the window when dragged; its words turn gray while the window is in the background.
#[component]
pub fn WindowTitleBar(props: WindowTitleBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let window = current_window();
    let focused = signal(true);
    effect(move || focused.set(window.state().is_none_or(|s| s.focused)));
    let centered = move || props.variant.get() == WindowTitleBarVariant::Centered;
    let tone = move || if focused.get() { color::foreground() } else { color::muted_foreground() };
    let (bar, side) = (signal(0.0_f32), signal(0.0_f32));
    // The room for the words beside the app's buttons, and what the name needs with the parts after it.
    let room = move || bar.get() - space::S4.0 * 2.0 - if centered() { side.get() * 2.0 } else { side.get() };
    let part = |words: SharedString, style: TypeStyle, mark: Points| if words.is_empty() { 0.0 } else { (GAP + mark + space::S1_5).0 + measure(&words, style) };
    let marked = computed(move || measure(&props.title.get(), text::LABEL) + part(props.edited.get(), text::CAPTION, space::S1_5));
    let need = computed(move || marked.get() + part(props.document.get(), text::BODY, size::ICON_SMALL));
    let document = dynamic(move || {
        let shown = !props.document.with(|d| d.is_empty()) && (bar.get() == 0.0 || need.get() <= room());
        shown.then(|| {
            view()
                .flex_row()
                .items_center()
                .gap(space::S1_5)
                .child(icon().glyph(IconGlyph::File).variant(IconVariant::Muted).size(Size::Small))
                .child(typeset(text(props.document).number_of_lines(1), text::BODY).text_color(color::muted_foreground))
        })
    });
    let mark = dynamic(move || {
        (!props.edited.with(|e| e.is_empty())).then(|| {
            appear(view())
                .flex_row()
                .items_center()
                .flex_shrink(0.0)
                .gap(space::S1_5)
                .child(view().size(space::S1_5).rounded(radius::FULL).bg(tone))
                .child(typeset(text(props.edited).number_of_lines(1), text::CAPTION).text_color(color::muted_foreground).style_when(move || bar.get() > 0.0 && marked.get() > room(), |s| s.hidden()))
                .accessible(true)
                .label(props.edited)
        })
    });
    let words = view()
        .flex_row()
        .items_center()
        .flex_shrink(1.0)
        .gap(GAP)
        .px(space::S4)
        .child(typeset(text(props.title).number_of_lines(1), text::LABEL).flex_shrink(1.0).role(AccessibilityRole::Header).text_color(tone))
        .child(document)
        .child(mark);
    let buttons = view().flex_row().items_center().flex_shrink(0.0).on_layout(move |b: &Bounds<Points>| side.set(b.size.width.0)).child(props.children);
    let content = view()
        .flex_1()
        .self_stretch()
        .flex_row()
        .items_center()
        .child(view().style_when(centered, move |s| s.flex_1().min_w(move || px(side.get()))))
        .child(words)
        .child(view().self_stretch().flex_1().min_w(move || px(side.get())).flex_row().justify_end().child(buttons));
    nsh_base::title_bar()
        .accessibility_label(props.title)
        .min_h(touch_height(size::CONTROL_LARGE))
        .on_layout(move |b: &Bounds<Points>| bar.set(b.size.width.0))
        .bg(color::background)
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .child(content)
}
