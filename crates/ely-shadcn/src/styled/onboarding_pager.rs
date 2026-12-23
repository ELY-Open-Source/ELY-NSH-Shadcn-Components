//! 0300 OnboardingPager: full pages that snap under a swipe; a landing page raises its dot-matrix step numeral and fills its share of the step meter, the page marks track the place, and next turns into the start key on the last page (reference image 2 dot-matrix numerals, image 4 LED meter).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of an [`OnboardingPager`]; `paper` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OnboardingPagerVariant {
    /// Card pages with an ink numeral.
    #[default]
    Paper,
    /// Ink pages with a light numeral.
    Ink,
}

/// The props of [`OnboardingPager`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OnboardingPagerProps {
    /// Each page's title.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each page's body.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The words: skip, next, start, then each page's place with `{n}` and `{total}`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The page shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<OnboardingPagerVariant>,
}

/// What an [`OnboardingPager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OnboardingPagerEvent {
    /// Another page came to rest.
    #[args(index)]
    Change(u32),
    /// Skip was pressed.
    Skip,
    /// Start was pressed on the last page.
    Start,
}

/// NSH's carousel snaps and keys the pages; it follows `value` and reports where a swipe rests.
#[component]
pub fn OnboardingPager(props: OnboardingPagerProps, cx: Scope<OnboardingPagerEvent>) -> impl IntoElement {
    let at = signal(props.value.get_untracked());
    effect(move || at.set(props.value.get()));
    let wide = signal(0.0_f32);
    let total = move || props.titles.with(Vec::len);
    let last = move || at.get() as usize + 1 >= total();
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let place = move |i: usize| SharedString::from(word(3).replace("{n}", &(i + 1).to_string()).replace("{total}", &total().to_string()));
    let ink = move || props.variant.get() == OnboardingPagerVariant::Ink;
    let fore = move || if ink() { color::inverse_foreground() } else { color::foreground() };
    let go = move |i: u32| {
        at.set(i);
        cx.emit(OnboardingPagerEvent::Change(i));
    };
    let page = move |i: usize| {
        let landed = animated_value(0.0);
        effect(move || animate(&landed, if at.get() as usize == i { 1.0 } else { 0.0 }, motion::EMPHASIS, motion::OUT));
        let meter = move |k: usize| view().flex_1().h(space::S1).bg(move || if k <= i { color::accent() } else { color::led_off() });
        nsh_base::carousel_item()
            .accessibility_label(move || Some(SharedString::from(format!("{}: {}", place(i), props.titles.with(|t| t.get(i).cloned().unwrap_or_default())))))
            .w(move || px(wide.get()))
            .min_h(touch_height(space::S9 * 5.0))
            .justify_end()
            .gap(space::S3)
            .p(space::S5)
            .bg(move || if ink() { color::inverse() } else { color::card() })
            .child(
                typeset(text(format!("{:02}", i + 1)), text::DISPLAY)
                    .text_color(fore)
                    .bind_opacity(&landed.interpolate(&[0.0, 1.0], &[0.2, 1.0]))
                    .bind_transform(TransformKind::TranslateY, &landed.interpolate(&[0.0, 1.0], &[space::S6.0, 0.0])),
            )
            .child(view().flex_row().gap(stroke::BORDER).children((0..total()).map(meter)))
            .child(typeset(text(move || props.titles.with(|t| t.get(i).cloned().unwrap_or_default())), text::TITLE).text_color(fore))
            .child(
                typeset(text(move || props.bodies.with(|b| b.get(i).cloned().unwrap_or_default())), text::BODY)
                    .text_color(move || if ink() { color::inverse_line() } else { color::muted_foreground() })
                    .bind_opacity(&landed),
            )
    };
    let marks = nsh_base::carousel_pagination()
        .flex_row()
        .gap(space::S2)
        .indicator_style(|s| s.bg(color::accent).top(space::S0).bottom(space::S0))
        .child(dynamic(move || {
            (0..total())
                .map(|i| nsh_base::carousel_pagination_item().index(i as u32).accessibility_label(move || Some(place(i))).w(space::S5).h(touch_height(space::S1)).justify_center().child(view().h(space::S1).bg(color::led_off)))
                .collect::<Vec<_>>()
        }));
    nsh_base::carousel()
        .index(move || Some(at.get()))
        .accessibility_label(move || Some(place(at.get() as usize)))
        .on_change(move |i: &u32| go(*i))
        .w_full()
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .overflow_hidden()
        .child(
            nsh_base::carousel_content()
                .w_full()
                .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
                .child(dynamic(move || (0..total()).map(page).collect::<Vec<_>>())),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S3)
                .p(space::S3)
                .border_t(stroke::BORDER)
                .border_color(color::foreground)
                .bg(color::background)
                .child(view().flex_1().child(button().label(move || word(0)).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(OnboardingPagerEvent::Skip))).style_when(last, |s| s.opacity(0.0)).pointer_events(move || if last() { PointerEvents::None } else { PointerEvents::Auto }))
                .child(marks)
                .child(
                    view().flex_1().items_end().child(
                        button()
                            .label(move || if last() { word(2) } else { word(1) })
                            .variant(move || if last() { ButtonVariant::Accent } else { ButtonVariant::Primary })
                            .on_press(move || if last() { cx.emit(OnboardingPagerEvent::Start) } else { go(at.get_untracked() + 1) }),
                    ),
                ),
        )
}
