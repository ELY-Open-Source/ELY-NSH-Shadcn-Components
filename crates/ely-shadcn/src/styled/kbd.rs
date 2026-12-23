//! 0065 Kbd: a key combination as small caps side by side, then what it does.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::text::typeset,
    tokens::{TypeStyle, color, radius, space, stroke, text},
};

/// The look of a [`Kbd`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KbdVariant {
    /// Muted caps.
    #[default]
    Default,
    /// Caps in a border.
    Outline,
}

/// The props of [`Kbd`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KbdProps {
    /// The key legends in order.
    pub keys: Prop<Vec<SharedString>>,
    /// What the combination does, after it; empty shows nothing.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KbdVariant>,
    /// The cap height: 20, 16 or 24 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The cap height at `size`.
fn cap(size: Size) -> Points {
    match size {
        Size::Small => space::S4,
        Size::Default => space::S5,
        Size::Large => space::S6,
    }
}

/// A shortcut hint; screen readers hear the legends, then the action.
#[component]
pub fn Kbd(props: KbdProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let outline = move || variant.get() == KbdVariant::Outline;
    let legend = TypeStyle { weight: text::LABEL.weight, ..text::CAPTION };
    let key = move |words: SharedString| {
        typeset(text(words), legend)
            .line_height(move || cap(size.get()) - stroke::BORDER * 2.0)
            .min_w(move || cap(size.get()))
            .h(move || cap(size.get()))
            .px(space::S1)
            .text_center()
            .rounded(radius::SM)
            .border(stroke::BORDER)
            .border_color(move || if outline() { color::border() } else { AdaptiveColor::TRANSPARENT })
            .bg(move || if outline() { color::background() } else { color::muted() })
            .text_color(color::muted_foreground)
    };
    view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.keys.with(|k| k.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ")), props.action.get()).trim().to_string()))
        .child(view().flex_row().items_center().gap(space::S1).child(dynamic(move || props.keys.get().into_iter().map(key).collect::<Vec<_>>())))
        .child(dynamic(move || (!props.action.with(|a| a.is_empty())).then(|| typeset(text(props.action), text::BODY).text_color(color::muted_foreground))))
}
