//! 0277 ShareSheet: where to send a link, the link with a button to copy it, and what those who have it may do.

use std::time::Duration;

use nsh_core::{LiveRegion, TransformKind, prelude::*};

use crate::{
    DrawerVariant, IconGlyph, IconVariant, Size, copy_button, drawer, icon, segmented_control,
    adaptive::touch_height,
    motion::state_transition,
    styled::{
        look::{card, raised, ringed, says},
        text::typeset,
    },
    tokens::{TypeStyle, color, motion, radius, shadow, size, space, stroke, text},
};

/// The look of a [`ShareSheet`]; `sheet` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ShareSheetVariant {
    /// A drawer from the bottom, over the page while `open`.
    #[default]
    Sheet,
    /// The same in place, on a card of its own.
    Inline,
}

/// The props of [`ShareSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ShareSheetProps {
    /// The title.
    pub title: Prop<SharedString>,
    /// Whether the sheet shows.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Where it can go: copy link, email, message, QR code, export, print; the first is the button beside the link, and one without its word is left out.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// The link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// The words: shown once the link is copied, the heading of the access levels, the levels up to three, which show with their heading alone, and what screen readers call the button that closes the sheet.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ShareSheetVariant>,
}

/// What a [`ShareSheet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShareSheetEvent {
    /// A target was chosen: its index in `targets`; 0 is the link, copied.
    #[args(index)]
    Share(u32),
    /// The access level changed: 0 view, 1 comment, 2 edit.
    #[args(index)]
    Access(u32),
    /// Its button, Escape, a press on the page or a swipe asked it to close.
    Close,
}

/// The glyph of target `at`.
fn glyph(at: usize) -> IconGlyph {
    match at {
        1 => IconGlyph::Mail,
        2 => IconGlyph::Chat,
        3 => IconGlyph::Grid,
        4 => IconGlyph::Upload,
        5 => IconGlyph::Print,
        _ => IconGlyph::Link,
    }
}

/// The targets rise in one after another; the link says so while it has just been copied.
#[component]
pub fn ShareSheet(props: ShareSheetProps, cx: Scope<ShareSheetEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let name = move |at: usize| props.targets.with(|t| t.get(at).cloned().unwrap_or_default());
    let (access, copies, copied) = (signal(0u32), signal(0u32), signal(false));
    effect(move || {
        props.link.with(|_| ());
        copied.set(false);
    });
    let levels = move || (2..5).map(word).collect::<Vec<_>>();
    // The level in effect: one that lost its name gives way to the first with one, as the control shows.
    let given = move || std::iter::once(access.get()).chain(0..3).find(|at| says(&word(2 + *at as usize)));
    let target = move |at: usize| {
        let rise = animated_value(if reduce_motion() { 1.0 } else { 0.0 });
        if !reduce_motion() {
            rise.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST / 3.0 * at as f32).easing(motion::OUT));
        }
        let tile = view()
            .size(size::CONTROL_LARGE)
            .items_center()
            .justify_center()
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(color::input)
            .bg(raised)
            .shadow(shadow::XS)
            .group_hover(|s| s.bg(color::accent))
            .child(icon().glyph(glyph(at)).size(Size::Small));
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(name(at)))
            .on_press(move || cx.emit(ShareSheetEvent::Share(at as u32)))
            .group()
            .items_center()
            .gap(space::S2)
            .w(space::S16)
            .py(space::S1)
            .min_h(touch_height(space::S16))
            .rounded(radius::MD)
            .focus_visible(ringed)
            .bind_opacity(&rise)
            .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[space::S2.0, 0.0]))
            .child(tile)
            .child(typeset(text(move || name(at)).number_of_lines(1), TypeStyle { weight: text::LABEL.weight, ..text::CAPTION }).text_color(color::foreground))
    };
    let copy = move || {
        copied.set(true);
        copies.update(|n| *n += 1);
        let this = copies.get_untracked();
        set_timeout(Duration::from_millis(motion::HOLD as u64), move || {
            if copies.get_untracked() == this {
                copied.set(false);
            }
        });
        cx.emit(ShareSheetEvent::Share(0));
    };
    let link = move || {
        let done = move || copied.get() && says(&word(0));
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(
                view()
                    .flex_1()
                    .min_w(space::S0)
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .h(touch_height(size::CONTROL))
                    .px(space::S3)
                    .rounded(radius::MD)
                    .border(stroke::BORDER)
                    .border_color(color::input)
                    .bg(raised)
                    .shadow(shadow::XS)
                    .accessible(true)
                    .label(move || if done() { word(0) } else { props.link.get() })
                    .accessibility_live_region(|| LiveRegion::Polite)
                    .child(icon().glyph(move || if done() { IconGlyph::Check } else { IconGlyph::Link }).variant(IconVariant::Muted).size(Size::Small))
                    .child(typeset(text(move || if done() { word(0) } else { props.link.get() }).number_of_lines(1), text::INPUT).flex_shrink(1.0).text_color(color::foreground)),
            )
            .child(when(move || says(&name(0)), move || copy_button().value(props.link).label(move || name(0)).on_copy(copy)))
    };
    let body = move || {
        view()
            .gap(space::S5)
            .child(dynamic(move || {
                let shown = (1..props.targets.with(Vec::len)).filter(|at| says(&name(*at))).collect::<Vec<_>>();
                (!shown.is_empty()).then(|| view().flex_row().flex_wrap().gap(space::S1).children(shown.into_iter().map(target).collect::<Vec<_>>()))
            }))
            .child(when(move || props.link.with(|l| says(l)), link))
            .child(when(
                move || says(&word(1)) && given().is_some(),
                move || {
                    segmented_control()
                        .label(Prop::bind(move || word(1)))
                        .items(Prop::bind(levels))
                        .value(Prop::bind(move || given().unwrap_or_default()))
                        .size(Size::Small)
                        .on_change(move |at: &u32| {
                            access.set(*at);
                            cx.emit(ShareSheetEvent::Access(*at));
                        })
                },
            ))
    };
    dynamic(move || {
        if props.variant.get() == ShareSheetVariant::Inline {
            card(view())
                .accessible(true)
                .role(AccessibilityRole::Group)
                .label(props.title)
                .w_full()
                .gap(space::S5)
                .p(space::S6)
                .child(typeset(text(props.title), text::TITLE).line_height(text::TITLE.size).role(AccessibilityRole::Header).text_color(color::card_foreground))
                .child(body())
                .into_element()
        } else {
            drawer().open(props.open).title(props.title).close(Prop::bind(move || word(5))).grabber(Prop::bind(move || word(5))).variant(DrawerVariant::Bottom).on_close(move || cx.emit(ShareSheetEvent::Close)).child(body()).into_element()
        }
    })
}