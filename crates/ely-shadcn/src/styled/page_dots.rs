//! 0119 PageDots: which slide of a set shows, a pill springing along a row of dots, or bars filling as the set advances.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_min,
    motion::{animate, spring, state_transition},
    styled::look::ringed,
    tokens::{color, motion, radius, space},
};

/// The look of [`PageDots`]; `dots` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PageDotsVariant {
    /// Dots, a pill over the current one.
    #[default]
    Dots,
    /// Bars, those up to the current one filled.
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
    /// The dot's side: 6, 8 or 12 pt; a bar is half as tall and four times as long.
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

/// A press, Return or Space on a dot reports it; the pill springs to the current dot.
#[component]
pub fn PageDots(props: PageDotsProps, cx: Scope<PageDotsEvent>) -> impl IntoElement {
    let value = props.value;
    let bars = move || props.variant.get() == PageDotsVariant::Bars;
    let dot = move || match props.size.get() {
        Size::Small => space::S1_5,
        Size::Default => space::S2,
        Size::Large => space::S3,
    };
    let (wide, high) = (move || if bars() { dot() * 4.0 } else { dot() }, move || if bars() { dot() / 2.0 } else { dot() });
    let long = move || if bars() { wide() } else { dot() * 2.0 };
    let cell = move || nsh_core::Size::new((wide() + space::S3).max(touch_min()), (dot() + space::S3).max(touch_min()));
    let at = animated_value(value.get_untracked() as f32);
    effect(move || spring(&at, value.get() as f32, motion::SNAP));
    let item = move |page: ReadSignal<u32>, _: ReadSignal<usize>| {
        let here = move || page.get() == value.get();
        let fill = animated_value(if page.get_untracked() <= value.get_untracked() { 1.0 } else { 0.0 });
        effect(move || animate(&fill, if page.get() <= value.get() { 1.0 } else { 0.0 }, motion::BASE, motion::OUT));
        nsh_base::button()
            .accessibility_label(move || Some(props.item_label.with(|l| l.replace("{n}", &(page.get() + 1).to_string()).replace("{total}", &props.total.get().to_string())).into()))
            .selected(here)
            .on_press(move || cx.emit(PageDotsEvent::Change(page.get_untracked())))
            .w(move || cell().width)
            .h(move || cell().height)
            .items_center()
            .justify_center()
            .group()
            .child(view().absolute().w(move || if here() { long() } else { wide() }).h(high).rounded(radius::FULL).group_focus_visible(ringed))
            .child(
                state_transition(view())
                    .w(wide)
                    .h(high)
                    .rounded(radius::FULL)
                    .overflow_hidden()
                    .bg(color::input)
                    .group_hover(|s| s.bg(color::muted_foreground))
                    .child(dynamic(move || bars().then(|| view().size_full().bg(color::primary).origin_left().bind_transform(TransformKind::ScaleX, &fill)))),
            )
    };
    let pill = dynamic(move || {
        (!bars()).then(|| {
            view()
                .absolute()
                .top((cell().height - dot()) / 2.0)
                .left((cell().width - long()) / 2.0)
                .w(long())
                .h(dot())
                .rounded(radius::FULL)
                .bg(color::primary)
                .pointer_events(PointerEvents::None)
                .bind_transform(TransformKind::TranslateX, &at.interpolate(&[0.0, 1.0], &[0.0, cell().width.0]))
        })
    });
    view().role(AccessibilityRole::Group).label(props.label).flex_row().child(each(move || (0..props.total.get()).collect::<Vec<u32>>(), |p: &u32| *p, item)).child(pill)
}
