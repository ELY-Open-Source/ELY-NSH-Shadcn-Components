//! 0166 Tabs: views of one place side by side, a strip of closable tabs over the chosen view's panel (reference image 3 folder tabs, image 7 order book panes).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, Size, TabVariant, icon_button, tab,
    styled::{icon::IconGlyph, text::typeset},
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of [`Tabs`]; `underline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabsVariant {
    /// Tabs underlined in vermilion over an open panel.
    #[default]
    Underline,
    /// Folder tabs rising into a framed panel.
    Folder,
}

/// The props of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The tab names.
    #[prop(default)]
    pub tabs: Prop<Vec<SharedString>>,
    /// The panel text of each tab.
    #[prop(default)]
    pub panels: Prop<Vec<SharedString>>,
    /// What screen readers hear on a tab's close key; `{tab}` is its name. Empty shows no close keys.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// What screen readers hear on the key that reopens a closed tab; empty shows none.
    #[prop(default)]
    pub add: Prop<SharedString>,
    /// The tab shown at first.
    #[prop(default)]
    pub current: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TabsVariant>,
}

/// What [`Tabs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// Another tab was chosen: its index.
    #[args(index)]
    Change(u32),
    /// A tab was closed: its index.
    #[args(index)]
    Close(u32),
    /// A closed tab was opened again: its index.
    #[args(index)]
    Add(u32),
}

/// A tab strip: the new panel slides in from the side of the tab chosen, the old one gives way.
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let folder = move || props.variant.get() == TabsVariant::Folder;
    let open = signal((0..props.tabs.with_untracked(Vec::len)).collect::<Vec<usize>>());
    effect(move || open.set((0..props.tabs.with(Vec::len)).collect()));
    let current = signal(props.current.get_untracked() as usize);
    effect(move || current.set(props.current.get() as usize));
    let from = signal(1.0_f32);
    let name = move |i: usize| props.tabs.with(|t| t.get(i).cloned().unwrap_or_default());
    let choose = move |i: usize| {
        from.set(if i >= current.get_untracked() { 1.0 } else { -1.0 });
        current.set(i);
        cx.emit(TabsEvent::Change(i as u32));
    };
    let shut = move |i: usize| {
        let left = open.with_untracked(|o| o.iter().filter(|at| **at != i).copied().collect::<Vec<_>>());
        open.set(left.clone());
        cx.emit(TabsEvent::Close(i as u32));
        if current.get_untracked() == i {
            if let Some(next) = left.iter().rev().find(|at| **at < i).or(left.first()) {
                choose(*next);
            }
        }
    };
    let reopen = move || {
        let closed = (0..props.tabs.with_untracked(Vec::len)).find(|i| !open.with_untracked(|o| o.contains(i)));
        if let Some(i) = closed {
            open.update(|o| {
                o.push(i);
                o.sort_unstable();
            });
            cx.emit(TabsEvent::Add(i as u32));
            choose(i);
        }
    };
    let strip = nsh_base::tabs().accessibility_label(move || Some(props.label.get())).flex_row().items_end().child(dynamic(move || {
        view().flex_row().items_end().children(open.get().into_iter().map(move |i| {
            view()
                .flex_row()
                .items_center()
                .child(
                    tab()
                        .label(move || name(i))
                        .selected(move || current.get() == i)
                        .variant(move || if folder() { TabVariant::Folder } else { TabVariant::Underline })
                        .on_press(move || choose(i)),
                )
                .child(
                    icon_button()
                        .glyph(IconGlyph::Close)
                        .label(Prop::bind(move || SharedString::from(props.close.with(|c| c.replace("{tab}", &name(i))))))
                        .variant(IconButtonVariant::Quiet)
                        .size(Size::Small)
                        .on_press(move || shut(i))
                        .style_when(move || props.close.with(|c| c.is_empty()), |s| s.hidden()),
                )
        }))
    }));
    let panel = dynamic(move || {
        let at = current.get();
        let slide = animated_value(0.0);
        if !reduce_motion() {
            let start = from.get_untracked() * space::S6.0;
            slide.keyframes([Keyframe::new(start), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        let fade = animated_value(1.0);
        if !reduce_motion() {
            fade.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
        }
        view()
            .accessible(true)
            .role(AccessibilityRole::TabPanel)
            .label(move || name(at))
            .p(space::S4)
            .gap(space::S2)
            .bind_transform(TransformKind::TranslateX, &slide)
            .bind_opacity(&fade)
            .style_when(move || !open.with(|o| o.contains(&at)), |s| s.hidden())
            .child(typeset(text(move || name(at)), text::MICRO).uppercase().text_color(color::muted_foreground))
            .child(typeset(text(move || props.panels.with(|p| p.get(at).cloned().unwrap_or_default())), text::BODY).text_color(color::foreground))
    });
    view()
        .w_full()
        .child(
            view()
                .flex_row()
                .items_end()
                .border_b(stroke::BORDER)
                .border_color(color::foreground)
                .child(scroll().horizontal().flex_1().child(strip))
                .child(
                    icon_button()
                        .glyph(IconGlyph::Plus)
                        .label(props.add)
                        .variant(IconButtonVariant::Quiet)
                        .disabled(move || open.with(Vec::len) == props.tabs.with(Vec::len))
                        .on_press(reopen)
                        .style_when(move || props.add.with(|a| a.is_empty()), |s| s.hidden()),
                ),
        )
        .child(
            view()
                .min_h(size::CONTROL * 3.0)
                .overflow_hidden()
                .bg(color::card)
                .rounded_b(move || if folder() { radius::MICRO } else { radius::NONE })
                .border_l(move || if folder() { stroke::BORDER } else { space::S0 })
                .border_r(move || if folder() { stroke::BORDER } else { space::S0 })
                .border_b(move || if folder() { stroke::BORDER } else { space::S0 })
                .border_color(color::foreground)
                .child(panel),
        )
}
