//! 0065 Kbd: a key combination as flat hairline caps joined by plus marks, then what it does (reference image 2 keycaps, image 6 shortcut hints).

use nsh_core::prelude::*;

use crate::{
    Size,
    styled::{
        icon::{IconGlyph, IconVariant, icon},
        text::typeset,
    },
    tokens::{color, radius, space, stroke, text},
};

/// The look of a [`Kbd`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum KbdVariant {
    /// Hairline caps on the page.
    #[default]
    Outline,
    /// Ink caps with bone legends.
    Ink,
}

/// The props of [`Kbd`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KbdProps {
    /// The key legends in order, shown upper case.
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
        Size::Default => space::S4 + space::S1,
        Size::Large => space::S5,
    }
}

/// A shortcut hint; screen readers hear the legends, then the action.
#[component]
pub fn Kbd(props: KbdProps) -> impl IntoElement {
    let (variant, size) = (props.variant, props.size);
    let ink = move || variant.get() == KbdVariant::Ink;
    let face = move || if size.get() == Size::Large { text::LABEL } else { text::MICRO };
    let key = move |legend: SharedString, first: bool| {
        view()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .child((!first).then(|| icon().glyph(IconGlyph::Plus).variant(IconVariant::Muted).size(Size::Small)))
            .child(
                text(legend)
                    .font_family(move || face().font)
                    .font_weight(FontWeight(text::LABEL.weight))
                    .text_size(move || face().size)
                    .line_height(move || cap(size.get()))
                    .uppercase()
                    .min_w(move || cap(size.get()))
                    .h(move || cap(size.get()))
                    .px(space::S1)
                    .text_center()
                    .rounded(radius::KEY)
                    .border(stroke::HAIRLINE)
                    .border_color(color::foreground)
                    .bg(move || if ink() { color::foreground() } else { color::card() })
                    .text_color(move || if ink() { color::background() } else { color::foreground() }),
            )
    };
    view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .accessible(true)
        .label(move || SharedString::from(format!("{} {}", props.keys.with(|k| k.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ")), props.action.get()).trim().to_string()))
        .child(view().flex_row().items_center().gap(space::S1).child(dynamic(move || props.keys.get().into_iter().enumerate().map(|(i, k)| key(k, i == 0)).collect::<Vec<_>>())))
        .child(typeset(text(props.action), text::LABEL).text_color(color::muted_foreground))
}
