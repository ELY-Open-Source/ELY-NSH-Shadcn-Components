//! 0288 TabbedDocument: open files as tabs over the shown file, each with its unsaved mark and close key, and a key that reopens the last closed (reference image 3 file tabs, image 7 hazard red).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconGlyph, Size, icon,
    adaptive::touch_height,
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`TabbedDocument`]; `folder` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabbedDocumentVariant {
    /// Card tabs in hairline frames; the shown one joins the page under a red top rule.
    #[default]
    Folder,
    /// A flat strip; the shown tab is an ink block.
    Strip,
}

/// The props of [`TabbedDocument`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabbedDocumentProps {
    /// What screen readers call the tab row.
    pub label: Prop<SharedString>,
    /// The files' names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The files' text.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// The indexes of the files with unsaved changes.
    #[prop(default)]
    pub edited: Prop<Vec<u32>>,
    /// The words: close {name}, new tab, {name} unsaved, no open files.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TabbedDocumentVariant>,
}

/// What a [`TabbedDocument`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabbedDocumentEvent {
    /// A file was shown: its index.
    #[args(index)]
    Select(u32),
    /// A file was closed: its index.
    #[args(index)]
    Close(u32),
    /// The new tab key was pressed.
    New,
}

/// Document tabs: the shown tab's rule draws out from its middle, the page fades up under it, an unsaved mark turns into the close key under the pointer, and a reopened file rises into its tab.
#[component]
pub fn TabbedDocument(props: TabbedDocumentProps, cx: Scope<TabbedDocumentEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let name = move |i: usize| props.names.with(|n| n.get(i).cloned().unwrap_or_default());
    let strip = move || props.variant.get() == TabbedDocumentVariant::Strip;
    let open = signal((0..props.names.with_untracked(Vec::len)).collect::<Vec<usize>>());
    let closed = signal(Vec::<usize>::new());
    let shown = signal(0usize);
    let page = animated_value(1.0);
    let show = move |i: usize| {
        shown.set(i);
        if !reduce_motion() {
            page.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        cx.emit(TabbedDocumentEvent::Select(i as u32));
    };
    let close = move |i: usize| {
        let list = open.get_untracked();
        let at = list.iter().position(|d| *d == i).unwrap_or(0);
        let rest: Vec<usize> = list.into_iter().filter(|d| *d != i).collect();
        if shown.get_untracked() == i
            && let Some(next) = rest.get(at).or(rest.last())
        {
            show(*next);
        }
        open.set(rest);
        closed.update(|c| c.push(i));
        cx.emit(TabbedDocumentEvent::Close(i as u32));
    };
    let tab = move |i: usize, fresh: bool| {
        let here = move || shown.get() == i;
        let dirty = move || props.edited.with(|e| e.contains(&(i as u32)));
        let hovered = signal(false);
        let (draw, rise) = (animated_value(1.0), animated_value(0.0));
        effect(move || {
            if here() && !reduce_motion() {
                draw.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
        });
        if fresh && !reduce_motion() {
            rise.keyframes([Keyframe::new(space::S3.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        let ink = move || if here() && strip() { color::background() } else if here() { color::foreground() } else { color::muted_foreground() };
        let key = move || {
            state_transition(nsh_base::button())
                .accessibility_label(move || Some(SharedString::from(word(0).replace("{name}", &name(i)))))
                .on_press(move || close(i))
                .size(size::CONTROL_SMALL)
                .items_center()
                .justify_center()
                .rounded(radius::SM)
                .text_color(move || if dirty() { color::primary() } else { ink() })
                .hover(|s| s.bg(color::primary).text_color(color::primary_foreground))
                .focus_visible(|s| s.border(stroke::BORDER).border_color(color::ring))
                .child(icon().glyph(IconGlyph::Close).size(Size::Small))
        };
        view()
            .flex_row()
            .items_center()
            .bind_transform(TransformKind::TranslateY, &rise)
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .bg(move || if here() && strip() { color::foreground() } else if here() { color::card() } else { color::background() })
            .border_r(stroke::BORDER)
            .border_t(move || if strip() { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .child(
                state_transition(nsh_base::button())
                    .accessibility_label(move || Some(if dirty() { SharedString::from(word(2).replace("{name}", &name(i))) } else { name(i) }))
                    .selected(here)
                    .on_press(move || show(i))
                    .h(touch_height(size::CONTROL))
                    .justify_center()
                    .pl(space::S3)
                    .pr(space::S1)
                    .focus_visible(|s| s.border(stroke::BORDER).border_color(color::ring))
                    .child(typeset(text(move || name(i)), text::INPUT).number_of_lines(1).text_color(ink)),
            )
            .child(view().w(size::CONTROL_SMALL).mr(space::S1).items_center().justify_center().child(dynamic(move || {
                if hovered.get() || here() {
                    key().into_element()
                } else if dirty() {
                    view().size(space::S2).bg(color::primary).into_element()
                } else {
                    view().into_element()
                }
            })))
            .child(view().absolute().left(space::S0).right(space::S0).top(space::S0).h(stroke::BORDER).bg(move || if here() && !strip() { color::primary() } else { AdaptiveColor::TRANSPARENT }).bind_transform(TransformKind::ScaleX, &draw))
    };
    let reopen = move || {
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(word(1)))
            .on_press(move || {
                if let Some(i) = closed.get_untracked().last().copied() {
                    closed.update(|c| {
                        c.pop();
                    });
                    open.update(|o| o.push(i));
                    show(i);
                }
                cx.emit(TabbedDocumentEvent::New);
            })
            .size(touch_height(size::CONTROL))
            .items_center()
            .justify_center()
            .text_color(color::foreground)
            .hover(|s| s.bg(color::muted))
            .focus_visible(|s| s.border(stroke::BORDER).border_color(color::ring))
            .child(icon().glyph(IconGlyph::Plus).size(Size::Small))
    };
    let first = open.get_untracked();
    view()
        .w_full()
        .border(stroke::BORDER)
        .border_color(color::foreground)
        .bg(color::card)
        .child(
            view()
                .flex_row()
                .items_end()
                .bg(color::background)
                .border_b(stroke::BORDER)
                .border_color(color::border)
                .child(
                    scroll()
                        .horizontal()
                        .flex_1()
                        .child(view().accessible(true).role(AccessibilityRole::Tablist).label(props.label).flex_row().child(each(move || open.get(), |i: &usize| *i, move |i: ReadSignal<usize>, _: ReadSignal<usize>| {
                            let i = i.get_untracked();
                            tab(i, !first.contains(&i))
                        }))),
                )
                .child(reopen()),
        )
        .child(dynamic(move || {
            if open.with(Vec::is_empty) {
                typeset(text(move || word(3)), text::BODY).p(space::S6).text_center().text_color(color::muted_foreground).into_element()
            } else {
                typeset(text(move || props.bodies.with(|b| b.get(shown.get()).cloned().unwrap_or_default())), text::BODY)
                    .role(AccessibilityRole::TabPanel)
                    .min_h(size::CONTROL_LARGE * 3.0)
                    .p(space::S4)
                    .text_color(color::card_foreground)
                    .bind_opacity(&page)
                    .into_element()
            }
        }))
}
