//! 0166 Tabs: views of one place side by side, a strip of tabs over the chosen view's text; tabs may close and reopen.

use nsh_core::{TransformKind, element::linked_signal, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min},
    motion::state_transition,
    styled::{
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::ringed,
        tab::{INSET, TabVariant, tab},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, space, stroke, text},
};

/// The look of [`Tabs`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabsVariant {
    /// Tabs on a muted track, the chosen one raised.
    #[default]
    Default,
    /// Tabs over a line, the chosen one underlined.
    Line,
}

/// The props of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the tabs.
    #[prop(default)]
    pub tabs: Prop<Vec<SharedString>>,
    /// The text of each tab's panel.
    #[prop(default)]
    pub panels: Prop<Vec<SharedString>>,
    /// What screen readers call the close button of a tab, `{tab}` its name; empty shows no close buttons.
    #[prop(default)]
    pub close: Prop<SharedString>,
    /// What screen readers call the button that opens a closed tab again; empty shows none.
    #[prop(default)]
    pub add: Prop<SharedString>,
    /// The index of the tab shown; the component keeps the one chosen until the app sets another.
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

/// The side of a tab's close button.
const CLOSE: Points = space::S5;

/// Left and Right move between the tabs; the panel of the chosen one comes in from its side. Closing the chosen tab shows the one before it.
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let line = move || props.variant.get() == TabsVariant::Line;
    let closable = move || !props.close.with(|c| c.is_empty());
    let open = linked_signal(move || (0..props.tabs.with(Vec::len)).collect::<Vec<usize>>());
    let current = linked_signal(move || props.current.get() as usize);
    let from = stored(0.0_f32);
    let name = move |i: usize| props.tabs.with(|t| t.get(i).cloned().unwrap_or_default());
    let choose = move |i: usize| {
        from.replace(if i >= current.get_untracked() { 1.0 } else { -1.0 });
        current.set(i);
        cx.emit(TabsEvent::Change(i as u32));
    };
    let shut = move |i: usize| {
        let left = open.get_untracked().into_iter().filter(|at| *at != i).collect::<Vec<_>>();
        open.set(left.clone());
        cx.emit(TabsEvent::Close(i as u32));
        if current.get_untracked() == i && let Some(next) = left.iter().rev().find(|at| **at < i).or(left.first()) {
            choose(*next);
        }
    };
    let reopen = move || {
        let shown = open.get_untracked();
        if let Some(i) = (0..props.tabs.with_untracked(Vec::len)).find(|i| !shown.contains(i)) {
            open.update(|o| {
                o.push(i);
                o.sort_unstable();
            });
            cx.emit(TabsEvent::Add(i as u32));
            choose(i);
        }
    };
    let item = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        let close = move || {
            let button = nsh_base::button()
                .accessibility_label(move || Some(SharedString::from(props.close.with(|c| c.replace("{tab}", &name(i))))))
                .on_press(move || shut(i))
                .size(touch_height(CLOSE))
                .items_center()
                .justify_center()
                .rounded(radius::SM)
                .border(stroke::BORDER)
                .border_color(AdaptiveColor::TRANSPARENT)
                .text_color(color::muted_foreground)
                .hover(|s| s.bg(|| color::foreground().opacity(opacity::TINT)).text_color(color::foreground))
                .focus_visible(ringed)
                .child(icon().glyph(IconGlyph::Close).size(Size::Small));
            view().absolute().top(space::S0).bottom(space::S0).right(if is_desktop() { space::S1_5 } else { space::S0 }).justify_center().child(state_transition(button))
        };
        view()
            .relative()
            .child(
                tab()
                    .label(move || name(i))
                    .selected(move || current.get() == i)
                    .variant(move || if line() { TabVariant::Line } else { TabVariant::Default })
                    .on_press(move || choose(i))
                    // The close button lies over the tab's end: a short name still leaves a finger the rest.
                    .style_when(closable, |s| s.pr(|| touch_height(CLOSE + space::S2_5)).min_w(|| touch_min() + touch_height(CLOSE) + space::S2_5)),
            )
            .child(when(closable, close))
    };
    let strip = move || {
        nsh_base::tabs()
            .accessibility_label(move || Some(props.label.get()))
            .flex_row()
            .items_center()
            .rounded(radius::LG)
            .style_with(move |s| if line() { s.gap(space::S2) } else { s.p(INSET).bg(color::muted) })
            .child(each(move || open.get(), |i: &usize| *i, item))
    };
    let there = computed(move || open.with(|o| o.contains(&current.get())));
    let panel = dynamic(move || {
        let at = current.get();
        let (slide, fade) = (animated_value(0.0), animated_value(1.0));
        let side = from.get();
        if side != 0.0 && !reduce_motion() {
            let arrive = KeyframeTiming::new(motion::BASE).easing(motion::OUT);
            slide.keyframes([Keyframe::new(side * space::S2.0), Keyframe::new(0.0)], arrive);
            fade.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], arrive);
        }
        there.get().then(|| {
            view()
                .role(AccessibilityRole::TabPanel)
                .label(move || name(at))
                .bind_transform(TransformKind::TranslateX, &slide)
                .bind_opacity(&fade)
                .child(typeset(text(move || props.panels.with(|p| p.get(at).cloned().unwrap_or_default())), text::BODY).text_color(color::muted_foreground))
        })
    });
    let add = move || {
        icon_button()
            .glyph(IconGlyph::Plus)
            .label(props.add)
            .variant(IconButtonVariant::Ghost)
            .size(Size::Small)
            .disabled(move || open.with(Vec::len) == props.tabs.with(Vec::len))
            .on_press(reopen)
    };
    view()
        .w_full()
        .gap(space::S4)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(space::S2)
                .style_when(line, |s| s.border_b(stroke::BORDER).border_color(color::border))
                .child(when(move || !open.with(Vec::is_empty), move || scroll().horizontal().flex_shrink(1.0).child(strip())))
                .child(when(move || !props.add.with(|a| a.is_empty()), add)),
        )
        .child(panel)
}
