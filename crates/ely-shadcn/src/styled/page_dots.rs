//! 0119 PageDots: which slide of a set shows, a row of square dots under a vermilion carriage that slides to the current one, or bar segments filling as the set advances (reference image 2 LED rows, image 1 dot grid).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{animate, state_transition},
    tokens::{color, motion, space, stroke},
};

/// The look of [`PageDots`]; `dots` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PageDotsVariant {
    /// Square dots; the carriage slides to the current one.
    #[default]
    Dots,
    /// Bar segments; those up to the current one fill.
    Bars,
}

/// The props of [`PageDots`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PageDotsProps {
    /// How many slides there are.
    pub total: Prop<u32>,
    /// The current slide's index; the app sets it on `change`.
    #[prop(default)]
    pub value: Prop<u32>,
    /// What screen readers call the group.
    pub label: Prop<SharedString>,
    /// What screen readers say for a dot: `{n}` and `{total}`.
    pub item_label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PageDotsVariant>,
    /// The dot side: 8, 4 or 12 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`PageDots`] report.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PageDotsEvent {
    /// A dot was pressed: its index.
    #[args(index)]
    Change(u32),
}

/// A press, Return or Space on a dot reports it; the carriage slides over `BASE`.
#[component]
pub fn PageDots(props: PageDotsProps, cx: Scope<PageDotsEvent>) -> impl IntoElement {
    let (value, variant) = (props.value, props.variant);
    let bars = move || variant.get() == PageDotsVariant::Bars;
    let dot = move || match props.size.get() {
        Size::Small => space::S1,
        Size::Default => space::S2,
        Size::Large => space::S3,
    };
    let along = move || if bars() { dot().0 * 4.0 } else { dot().0 };
    let (cell_w, cell_h) = (move || along().max(touch_min().0), move || dot().max(touch_min()));
    let gap = if touch_min().0 > 0.0 { space::S0 } else { space::S2 };
    let pitch = move || cell_w() + gap.0;
    let slide = animated_value(value.get_untracked() as f32);
    effect(move || animate(&slide, value.get() as f32, motion::BASE, motion::OUT));
    let pages = computed(move || (0..props.total.get()).collect::<Vec<u32>>());
    let item = move |page: ReadSignal<u32>, _: ReadSignal<usize>| {
        let on = move || page.get() == value.get();
        let lit = move || if bars() { page.get() <= value.get() } else { on() };
        state_transition(nsh_base::button())
            .accessibility_label(move || {
                Some(props.item_label.with(|l| l.replace("{n}", &(page.get() + 1).to_string()).replace("{total}", &props.total.get().to_string())).into())
            })
            .selected(on)
            .on_press(move || cx.emit(PageDotsEvent::Change(page.get_untracked())))
            .w(move || px(cell_w()))
            .h(cell_h)
            .items_center()
            .justify_center()
            .child(
                view()
                    .w(move || px(along()))
                    .h(dot)
                    .border(stroke::HAIRLINE)
                    .border_color(color::foreground)
                    .bg(move || if lit() && bars() { color::foreground() } else { AdaptiveColor::TRANSPARENT }),
            )
            .border(stroke::HAIRLINE)
            .border_color(AdaptiveColor::TRANSPARENT)
            .hover(|s| s.bg(color::muted_foreground))
            .focus_visible(|s| s.border_color(color::ring))
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .relative()
        .flex_row()
        .gap(gap)
        .child(each(pages, |p: &u32| *p, item))
        .child(dynamic(move || {
            (!bars()).then(|| {
                view()
                    .absolute()
                    .top(move || (cell_h() - dot()) / 2.0)
                    .left(move || px((cell_w() - along()) / 2.0))
                    .size(dot)
                    .bg(color::accent)
                    .bind_transform(TransformKind::TranslateX, &slide.interpolate(&[0.0, 1.0], &[0.0, pitch()]))
            })
        }))
}
