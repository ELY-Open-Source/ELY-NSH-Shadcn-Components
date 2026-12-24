//! 0300 OnboardingPager: pages to swipe through before an app is first used, with dots, skip and next.

use nsh_core::prelude::*;

use crate::{
    ButtonVariant, Size, button,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        look::{named as shown, ringed, says},
        pull_to_refresh::focus_frame,
        text::{fill, typeset},
    },
    tokens::{color, radius, shadow, size, space, stroke, text},
};

/// The look of an [`OnboardingPager`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum OnboardingPagerVariant {
    /// The dots over a button as wide as the page, skip in the corner: for phones.
    #[default]
    Default,
    /// Skip, the dots and the button in one row: for dialogs and wide screens.
    Inline,
}

/// The props of [`OnboardingPager`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OnboardingPagerProps {
    /// The pages' titles.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// The text under each title, in the same order.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The icon over each title, in the same order; pages without one start with their title.
    #[prop(default)]
    pub glyphs: Prop<Vec<IconGlyph>>,
    /// The words: skip, next, start on the last page, and what screen readers say for a page with `{n}` and `{total}`, or its title without that; a button without one is left out.
    pub labels: Prop<Vec<SharedString>>,
    /// The index of the page shown, the last one's for any past it; the pager keeps where it was swiped until the app sets another.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<OnboardingPagerVariant>,
}

/// What an [`OnboardingPager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OnboardingPagerEvent {
    /// A swipe, a dot, a key or next went to another page: its index.
    #[args(index)]
    Change(u32),
    /// Skip was pressed.
    Skip,
    /// Start was pressed on the last page.
    Start,
}

const SKIP: usize = 0;
const NEXT: usize = 1;
const START: usize = 2;
const PAGE: usize = 3;

/// The side of a dot; the pill of the page shown is twice as long.
const DOT: Points = space::S2;

/// Fills its frame; the arrow keys, Home and End turn the pages too. Without room for a dot each the place is told in words.
#[component]
pub fn OnboardingPager(props: OnboardingPagerProps, cx: Scope<OnboardingPagerEvent>) -> impl IntoElement {
    let inline = move || props.variant.get() == OnboardingPagerVariant::Inline;
    let total = move || props.titles.with(Vec::len);
    let turned = signal(props.value.get_untracked());
    effect(move || turned.set(props.value.get()));
    let at = computed(move || turned.get().min(total().saturating_sub(1) as u32));
    let last = move || at.get() as usize + 1 >= total();
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned()).unwrap_or_default();
    let named = move |i: usize| says(&word(i));
    let title = move |i: usize| props.titles.with(|t| t.get(i).cloned()).unwrap_or_default();
    let body = move |i: usize| props.bodies.with(|b| b.get(i).cloned()).unwrap_or_default();
    let place = move |i: usize| {
        if named(PAGE) { SharedString::from(fill(&word(PAGE), &[("n", &(i + 1).to_string()), ("total", &total().to_string())])) } else if says(&title(i)) { title(i) } else { SharedString::from(format!("{}/{}", i + 1, total())) }
    };
    let go = move |i: u32| {
        turned.set(i);
        cx.emit(OnboardingPagerEvent::Change(i));
    };
    let (wide, side) = (signal(0.0_f32), signal(0.0_f32));
    let page = move |i: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = i.get_untracked();
        let tile = dynamic(move || {
            props.glyphs.with(|g| g.get(i).copied()).map(|glyph| {
                view()
                    .size(space::S16)
                    .items_center()
                    .justify_center()
                    .rounded(radius::XL)
                    .border(stroke::BORDER)
                    .border_color(color::border)
                    .bg(color::card)
                    .shadow(shadow::SM)
                    .text_color(color::foreground)
                    .child(icon().glyph(glyph).size(Size::Large))
            })
        });
        nsh_base::carousel_item()
            .accessibility_label(move || Some(if named(PAGE) && says(&title(i)) { SharedString::from(format!("{}: {}", place(i), title(i))) } else { place(i) }))
            .w(move || px(wide.get()))
            .items_center()
            .justify_center()
            .gap(space::S6)
            .p(space::S8)
            .child(tile)
            .child(
                view()
                    .max_w(space::S16 * 5.0)
                    .gap(space::S2)
                    .child(shown(move || title(i), move || typeset(text(move || title(i)), text::H2).role(AccessibilityRole::Header).text_center().text_color(color::foreground)))
                    .child(shown(move || body(i), move || typeset(text(move || body(i)), text::BODY).text_center().text_pretty().text_color(color::muted_foreground))),
            )
    };
    let cell = touch_height(DOT + space::S3);
    let pager = element_ref();
    // The pill lies under the dots and travels with a turn of the page, so the dot over it is clear.
    let dot = move |i: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = i.get_untracked();
        let (current, frame, held) = (computed(move || at.get() as usize == i), element_ref(), stored(false));
        frame.on_focus_in(move || {
            held.replace(true);
        });
        frame.on_focus_out(move || {
            held.try_with(|h| *h = false);
        });
        // The dot of the page shown leads nowhere: it takes no presses and hands the focus on to the pager, which the arrow keys turn.
        effect(move || {
            if current.get() && held.get() {
                pager.focus();
            }
        });
        view().element_ref(&frame).disabled(current).child(
            nsh_base::carousel_pagination_item()
                .index(i as u32)
                .accessibility_label(move || Some(place(i)))
                .group()
                .size(cell)
                .items_center()
                .justify_center()
                .child(state_transition(view()).size(DOT).rounded(radius::FULL).bg(move || if current.get() { AdaptiveColor::TRANSPARENT } else { color::input() }).group_focus_visible(ringed)),
        )
    };
    // The foot between its paddings, endless until it is laid out, and what the dots take of it.
    let room = move || if wide.get() > 0.0 { wide.get() - space::S4.0 * 2.0 } else { f32::INFINITY };
    let line = move || cell.0 * total() as f32;
    let crowded = computed(move || line() > room());
    let folded = computed(move || inline() && !crowded.get() && line() + (side.get() + space::S4.0) * 2.0 > room());
    // As wide as the widest button of any page, laid out unseen, so that no turn of the page moves the dots.
    let gauge = typeset(text(move || [SKIP, NEXT, START].map(word).join("\n")), text::LABEL)
        .absolute()
        .invisible()
        .whitespace_nowrap()
        .min_w(touch_min())
        .px(space::S4 + stroke::BORDER)
        .on_layout(move |b: &Bounds<Points>| side.set(b.size.width.0));
    // More dots than fit on a line give way to the words for the page.
    let marks = dynamic(move || {
        if crowded.get() {
            return typeset(text(move || place(at.get() as usize)), text::BODY).tabular_nums().text_color(color::muted_foreground).into_element();
        }
        nsh_base::carousel_pagination()
            .flex_row()
            .indicator_style(move |s| s.top((cell - DOT) / 2.0).h(DOT).mx((cell - DOT * 2.0) / 2.0).rounded(radius::FULL).bg(color::primary))
            .child(each(move || (0..total()).collect::<Vec<_>>(), |i: &usize| *i, dot))
            .into_element()
    });
    let skip = move || button().label(Prop::bind(move || word(SKIP))).variant(ButtonVariant::Ghost).size(Size::Small).on_press(move || cx.emit(OnboardingPagerEvent::Skip));
    let next = move || button().label(Prop::bind(move || if last() { word(START) } else { word(NEXT) })).on_press(move || {
        if untracked(last) { cx.emit(OnboardingPagerEvent::Start) } else { go(at.get_untracked() + 1) }
    });
    nsh_base::carousel()
        .element_ref(&pager)
        .style_when(move || total() == 0, |s| s.hidden())
        .index(move || Some(at.get()))
        .accessibility_label(move || Some(place(at.get() as usize)))
        .on_change(move |i: &u32| go(*i))
        .group()
        .size_full()
        .min_h(size::CONTROL * 12.0)
        .overflow_hidden()
        .bg(color::background)
        .child(
            nsh_base::carousel_content()
                .flex_1()
                .w_full()
                .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
                .child(each(move || (0..total()).collect::<Vec<_>>(), |i: &usize| *i, page)),
        )
        .child(
            view()
                .items_center()
                .gap(space::S4)
                .px(space::S6)
                .pb(space::S6)
                .style_when(inline, |s| s.flex_row().py(space::S3).px(space::S4).border_t(stroke::BORDER).border_color(color::border))
                .style_when(move || folded.get(), move |s| s.pt(space::S3 + cell))
                .child(gauge)
                .child(view().style_when(inline, |s| s.flex_1().items_start()).child(when(move || inline() && !last() && named(SKIP), skip)))
                // Without room between the buttons the dots stand over them.
                .child(view().style_when(move || folded.get(), |s| s.absolute().top(space::S1_5).left(space::S0).right(space::S0).items_center()).child(marks))
                .child(view().style_when(inline, |s| s.flex_1().items_end()).style_when(move || !inline(), |s| s.w_full()).child(when(move || total() > 0 && named(if last() { START } else { NEXT }), next))),
        )
        .child(when(move || !inline() && !last() && named(SKIP), move || view().absolute().top(space::S3).right(space::S3).max_w(relative(0.5)).child(skip())))
        .child(focus_frame())
}
