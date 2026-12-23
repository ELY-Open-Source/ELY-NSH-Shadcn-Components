//! 0065 Kbd: a key combination as small caps side by side, then what it does.

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{number_display::YIELD, text::typeset},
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
    /// The key legends in order; an empty one shows no cap.
    pub keys: Prop<Vec<SharedString>>,
    /// What the combination does, after it; empty shows nothing.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KbdVariant>,
    /// The cap height: 16, 20 or 24 pt.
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
    let keys = computed(move || props.keys.with(|k| k.iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>()));
    let key = move |words: SharedString| {
        typeset(text(words), legend)
            .line_height(move || cap(size.get()) - stroke::BORDER * 2.0)
            .min_w(move || cap(size.get()))
            .h(move || cap(size.get()))
            .px(space::S1)
            .max_w(relative(1.0))
            .number_of_lines(1)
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
        .flex_shrink(1.0)
        .min_h(auto())
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", keys.with(|k| k.join(" ")), props.action.get()).trim().to_string()))
        .child(dynamic(move || {
            let caps = keys.get().into_iter().map(key).collect::<Vec<_>>();
            (!caps.is_empty()).then(|| view().flex_row().items_center().flex_wrap().gap(space::S1).flex_shrink(1.0).children(caps))
        }))
        .child(dynamic(move || (!props.action.with(|a| a.is_empty())).then(|| typeset(text(props.action), text::BODY).flex_shrink(YIELD).min_w(auto()).text_color(color::muted_foreground))))
}
