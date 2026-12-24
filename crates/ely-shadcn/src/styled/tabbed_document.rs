//! 0288 TabbedDocument: open files as tabs over the shown one, a dot on those not saved, and a button that opens the last closed one again.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, IconGlyph, Size,
    adaptive::{touch_height, touch_min},
    icon, icon_button,
    motion::{animate, control_transition, spring, state_transition},
    styled::{
        data_table::{frame, ringed_inside},
        look::{appear, named, says, told},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`TabbedDocument`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabbedDocumentVariant {
    /// Tabs on a muted strip; the shown one is of a piece with its file.
    #[default]
    Default,
    /// Tabs on the file's own surface; the shown one is underlined.
    Line,
}

/// The props of [`TabbedDocument`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabbedDocumentProps {
    /// What screen readers call the row of tabs.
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
    /// The words: what screen readers call a close button (`{name}` the file), the new tab button and an unsaved tab (`{name}`), and what shows with no file open.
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
    /// The new tab button was pressed; the file closed last, if any, is open again.
    New,
}

/// The least height of a file's text.
const PAGE: Points = px(space::S16.0 * 2.0);

/// The mark of a file with unsaved changes.
fn dot() -> View {
    view().size(space::S2).flex_shrink(0.0).rounded(radius::FULL).bg(color::foreground)
}

/// The button in a tab that closes it: 20 pt, 44 pt on touch screens, as the tabs around it abut; while `dotted` the dot stands in for its cross until the keyboard comes to it.
pub(crate) fn close_button(label: impl Fn() -> SharedString + 'static, dotted: impl Fn() -> bool + Copy + 'static, press: impl Fn() + 'static) -> View {
    let layer = move |marks: bool| {
        let seen = |on: bool| if on { 1.0_f32 } else { 0.0 };
        control_transition(view()).absolute().inset(space::S0).items_center().justify_center().opacity(move || seen(dotted() == marks)).group_focus_visible(move |s| s.opacity(move || seen(!marks)))
    };
    let button = nsh_base::button()
        .accessibility_label(move || Some(label()))
        .on_press(press)
        .group()
        .size(touch_height(space::S5))
        .items_center()
        .justify_center()
        .rounded(radius::SM)
        .text_color(color::muted_foreground)
        .hover(|s| s.bg(color::accent).text_color(color::accent_foreground))
        .focus_visible(ringed_inside)
        .child(layer(true).child(dot()))
        .child(layer(false).child(icon().glyph(IconGlyph::Close).size(Size::Small)));
    view().child(state_transition(button))
}

/// The line under the shown tab, growing from its middle.
pub(crate) fn underline(on: impl Fn() -> bool + 'static) -> View {
    let grown = animated_value(if untracked(&on) { 1.0 } else { 0.0 });
    effect(move || spring(&grown, if on() { 1.0 } else { 0.0 }, motion::SNAP));
    view().absolute().left(space::S0).right(space::S0).bottom(space::S0).h(stroke::LINE).bg(color::foreground).bind_transform(TransformKind::ScaleX, &grown)
}

/// The arrow keys move between the tabs; closing the shown one shows its neighbor.
#[component]
pub fn TabbedDocument(props: TabbedDocumentProps, cx: Scope<TabbedDocumentEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let name = move |i: usize| props.names.with(|n| n.get(i).cloned().unwrap_or_default());
    let line = move || props.variant.get() == TabbedDocumentVariant::Line;
    let count = computed(move || props.names.with(Vec::len));
    let told = told(props.names);
    let known = signal(count.get_untracked());
    let open = signal((0..count.get_untracked()).collect::<Vec<usize>>());
    let closed = signal(Vec::<usize>::new());
    let shown = signal(0_usize);
    let tabs = computed(move || told.with(|t| open.with(|o| o.iter().copied().filter(|i| t.contains(i)).collect::<Vec<_>>())));
    // Files the app adds open at the end; those it takes away close.
    effect(move || {
        let (n, before) = (count.get(), known.get_untracked());
        known.set(n);
        // A closed file that lost its name is over: what comes in its place opens.
        let over = told.with(|t| closed.with_untracked(|c| c.iter().copied().filter(|i| !t.contains(i)).collect::<Vec<_>>()));
        closed.update(|c| c.retain(|i| !over.contains(i)));
        open.update(|o| {
            o.extend(over);
            o.extend(before..n.max(before));
            o.retain(|i| *i < n);
        });
        if let Some(first) = tabs.with(|o| (!o.contains(&shown.get_untracked())).then(|| o.first().copied()).flatten()) {
            shown.set(first);
        }
    });
    let page = animated_value(1.0);
    let show = move |i: usize| {
        if shown.get_untracked() != i {
            page.set(0.0);
            animate(&page, 1.0, motion::BASE, motion::OUT);
        }
        shown.set(i);
        cx.emit(TabbedDocumentEvent::Select(i as u32));
    };
    let close = move |i: usize| {
        let list = tabs.get_untracked();
        let at = list.iter().position(|d| *d == i).unwrap_or(0);
        let rest: Vec<usize> = list.into_iter().filter(|d| *d != i).collect();
        if shown.get_untracked() == i
            && let Some(next) = rest.get(at).or(rest.last())
        {
            show(*next);
        }
        open.update(|o| o.retain(|d| *d != i));
        closed.update(|c| c.push(i));
        cx.emit(TabbedDocumentEvent::Close(i as u32));
    };
    let reopen = move || {
        if let Some(i) = closed.with_untracked(|c| c.iter().copied().rfind(|i| told.with_untracked(|t| t.contains(i)))) {
            closed.update(|c| c.retain(|d| *d != i));
            open.update(|o| o.push(i));
            show(i);
        }
        cx.emit(TabbedDocumentEvent::New);
    };
    let height = touch_height(size::CONTROL_LARGE);
    let first = open.get_untracked();
    let tab = move |i: usize| {
        let here = move || shown.get() == i;
        let dirty = move || props.edited.with(|e| e.contains(&(i as u32)));
        let hovered = signal(false);
        // The dot gives way to the cross under a pointer; without one it stands before the name.
        let closes = computed(move || (hovered.get() || here()) && says(&word(0)));
        let end = dynamic(move || {
            if closes.get() {
                close_button(move || word(0).replace("{name}", &name(i)).into(), move || dirty() && is_desktop() && !hovered.get(), move || close(i)).into_element()
            } else {
                view().size(touch_height(space::S5)).items_center().justify_center().children(dirty().then(dot)).into_element()
            }
        });
        let press = nsh_base::tab()
            .selected(here)
            .accessibility_label(move || Some(if dirty() && says(&word(2)) { word(2).replace("{name}", &name(i)).into() } else { name(i) }))
            .on_press(move || show(i))
            .h(height)
            .min_w(touch_min())
            .flex_row()
            .items_center()
            .gap(space::S2)
            .pl(space::S3)
            .pr(space::S1)
            .text_color(move || if here() { color::foreground() } else { color::muted_foreground() })
            .hover(|s| s.text_color(color::foreground))
            .focus_visible(ringed_inside)
            .child(dynamic(move || (!is_desktop() && closes.get() && dirty()).then(dot)))
            .child(typeset(text(move || name(i)).number_of_lines(1), text::BODY));
        let body = if first.contains(&i) { view() } else { appear(view()) };
        body.relative()
            .flex_row()
            .items_center()
            .pr(move || if is_desktop() { space::S2 } else { space::S0 })
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .border_r(move || if line() { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .bg(move || if here() && !line() { color::card() } else { AdaptiveColor::TRANSPARENT })
            .child(state_transition(press))
            .child(end)
            .child(dynamic(move || line().then(|| underline(here))))
    };
    let strip = view()
        .flex_row()
        .items_center()
        .min_h(height)
        .bg(move || if line() { AdaptiveColor::TRANSPARENT } else { color::muted() })
        .child(
            scroll().horizontal().flex_shrink(1.0).child(
                nsh_base::tabs()
                    .accessibility_label(move || Some(props.label.get()))
                    .flex_row()
                    .child(each(tabs, |i: &usize| *i, move |i: ReadSignal<usize>, _: ReadSignal<usize>| tab(i.get_untracked()))),
            ),
        )
        .child(named(move || word(1), move || view().flex_shrink(0.0).px(space::S1_5).child(icon_button().glyph(IconGlyph::Plus).label(move || word(1)).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(reopen))));
    let body = dynamic(move || {
        if tabs.with(Vec::is_empty) {
            return view().min_h(PAGE).items_center().justify_center().child(named(move || word(3), move || typeset(text(move || word(3)), text::BODY).text_color(color::muted_foreground))).into_element();
        }
        let body = move || props.bodies.with(|b| b.get(shown.get()).cloned().unwrap_or_default());
        let words = named(body, move || typeset(text(body), text::BODY).text_color(color::card_foreground));
        view().role(AccessibilityRole::TabPanel).label(move || name(shown.get())).min_h(PAGE).p(space::S6).bind_opacity(&page).child(words).into_element()
    });
    frame(view()).w_full().child(strip).child(view().h(stroke::BORDER).bg(color::border)).child(body)
}
