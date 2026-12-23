//! 0106 ScrollArea: a scrolling region whose bar is a ruled rail with a vermilion carriage; the carriage follows the scroll on the compositor (reference image 4 fader slots, image 7 order book scroll).

use nsh_core::{ScrollbarSetting, TransformKind, prelude::*};

use crate::{
    Size,
    tokens::{color, radius, space, stroke},
};

/// The look of a [`ScrollArea`]; `rail` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ScrollAreaVariant {
    /// A ruled rail at the right with a vermilion carriage the length of the view.
    #[default]
    Rail,
    /// The platform's own scroll indicator.
    Native,
}

/// The props of [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    /// What screen readers call the region.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ScrollAreaVariant>,
    /// The height: 320, 192 or 512 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// What scrolls.
    pub children: Prop<Children>,
}

/// The height at `size`.
fn height(size: Size) -> Points {
    match size {
        Size::Small => space::S9 * 3.0,
        Size::Default => space::S9 * 5.0,
        Size::Large => space::S9 * 8.0,
    }
}

/// A scroll region; the carriage moves with the offset, no engine work per frame.
#[component]
pub fn ScrollArea(props: ScrollAreaProps) -> impl IntoElement {
    let rail = move || props.variant.get() == ScrollAreaVariant::Rail;
    let offset = animated_value(0.0);
    let (seen, whole) = (signal(0.0_f32), signal(0.0_f32));
    let carriage = dynamic(move || {
        let (seen, whole) = (seen.get(), whole.get());
        (rail() && whole > seen && seen > 0.0).then(|| {
            let length = (seen * seen / whole).max(space::S5.0);
            let travel = offset.interpolate(&[0.0, whole - seen], &[0.0, seen - length]);
            view()
                .absolute()
                .top(space::S0)
                .right(space::S0)
                .bottom(space::S0)
                .w(space::S2)
                .items_center()
                .border_l(stroke::HAIRLINE)
                .border_color(color::border)
                .child(view().absolute().top(space::S0).bottom(space::S0).w(stroke::HAIRLINE).bg(color::border))
                .child(view().absolute().top(space::S0).w(space::S1).h(px(length)).rounded(radius::KEY).bg(color::accent).bind_transform(TransformKind::TranslateY, &travel))
        })
    });
    view()
        .relative()
        .h(move || height(props.size.get()))
        .border(stroke::HAIRLINE)
        .border_color(color::foreground)
        .child(
            scroll()
                .accessible(true)
                .label(props.label)
                .size_full()
                .scrollbar(move || if rail() { ScrollbarSetting::Hidden } else { ScrollbarSetting::Shown })
                .scroll_value(&offset)
                .on_layout(move |b: &Bounds<Points>| seen.set(b.size.height.0))
                .child(view().pr(move || if rail() { space::S3 } else { space::S0 }).on_layout(move |b: &Bounds<Points>| whole.set(b.size.height.0)).child(props.children)),
        )
        .child(carriage)
}
