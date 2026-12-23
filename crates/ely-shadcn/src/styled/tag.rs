//! 0074 Tag: a flat chip for a name, with a remove key that punches it out (reference image 3 0025 TAGINPUT chips, image 7 [M5] [BTC/USD]).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, space, stroke, text},
};

/// The look of a [`Tag`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TagVariant {
    /// Card chip with an ink hairline.
    #[default]
    Outline,
    /// Ink chip, bone type.
    Primary,
    /// Muted chip with a vermilion left rail, a category mark.
    Secondary,
}

/// The props of [`Tag`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagProps {
    /// The name, shown upper case.
    pub label: Prop<SharedString>,
    /// What screen readers call the remove key, `{label}` the name; empty shows no key.
    #[prop(default)]
    pub remove: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TagVariant>,
    /// The height: 24, 20 or 32 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No removing; drawn gray.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// What a [`Tag`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagEvent {
    /// The remove key was pressed; the chip has punched out, the app drops it.
    Remove,
}

/// The height and type at `size`.
fn metrics(size: Size) -> (Points, TypeStyle) {
    match size {
        Size::Small => (space::S4 + space::S1, text::CAPTION),
        Size::Default => (space::S6, text::LABEL),
        Size::Large => (space::S8, text::LABEL),
    }
}

/// A chip; its remove key (Return or Space) shrinks it away over `FAST`, then reports.
#[component]
pub fn Tag(props: TagProps, cx: Scope<TagEvent>) -> impl IntoElement {
    let (variant, size, disabled) = (props.variant, props.size, props.disabled);
    let gone = animated_value(1.0);
    let ink = move || variant.get() == TagVariant::Primary;
    let tone = move || if disabled.get() { color::muted_foreground() } else if ink() { color::background() } else { color::foreground() };
    let key = move || {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(SharedString::from(props.remove.with(|r| r.replace("{label}", &props.label.get())))))
            .disabled(disabled)
            .on_press(move || {
                animate(&gone, 0.0, motion::FAST, motion::IN);
                set_timeout(std::time::Duration::from_millis(motion::FAST as u64), move || cx.emit(TagEvent::Remove));
            })
            .hit_slop(move || touch_slop(nsh_core::Size::new(metrics(size.get()).0 - stroke::BORDER, metrics(size.get()).0 - stroke::BORDER)))
            .size(move || metrics(size.get()).0 - stroke::BORDER)
            .items_center()
            .justify_center()
            .rounded(radius::SM)
            .text_color(tone)
            .hover(|s| s.bg(color::primary).text_color(color::primary_foreground))
            .focus_visible(|s| s.bg(color::ring).text_color(color::background))
            .child(icon().glyph(IconGlyph::Close).size(Size::Small))
    };
    view()
        .flex_row()
        .items_center()
        .gap(space::S1)
        .h(move || metrics(size.get()).0)
        .pl(space::S2)
        .pr(move || if props.remove.with(|r| r.is_empty()) { space::S2 } else { stroke::BORDER })
        .rounded(radius::SM)
        .border(stroke::BORDER)
        .border_l(move || if variant.get() == TagVariant::Secondary { stroke::BORDER * 2.0 } else { stroke::BORDER })
        .border_color(move || match variant.get() {
            _ if disabled.get() => color::muted_foreground(),
            TagVariant::Secondary => color::primary(),
            _ => color::foreground(),
        })
        .bg(move || match variant.get() {
            TagVariant::Outline => color::card(),
            TagVariant::Primary => color::foreground(),
            TagVariant::Secondary => color::muted(),
        })
        .bind_transform(TransformKind::Scale, &gone)
        .bind_opacity(&gone)
        .child(dynamic(move || typeset(text(props.label).number_of_lines(1), metrics(size.get()).1).text_color(tone)))
        .child(dynamic(move || (!props.remove.with(|r| r.is_empty())).then(key)))
}
