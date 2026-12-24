//! 0292 PreferencesWindow: an app's settings by category, a sidebar of categories beside rows of switches and choices, and a way back to the defaults.

use std::time::Duration;

use nsh_core::prelude::*;

use crate::{
    ButtonVariant, IconButtonVariant, Size, SwitchVariant,
    adaptive::{touch_height, touch_min},
    button, icon_button,
    motion::{animate, state_transition},
    segmented_control,
    styled::{
        data_table::{frame, ringed_inside},
        diff_viewer::uncaptioned,
        look::{named, says, told},
        text::typeset,
    },
    switch,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`PreferencesWindow`]; `window` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum PreferencesWindowVariant {
    /// A bordered window with its title and a close button.
    #[default]
    Window,
    /// The settings alone, to fill a window of the app's.
    Plain,
}

/// The props of [`PreferencesWindow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PreferencesWindowProps {
    /// The words: the title, the button that restores the defaults, and what screen readers call the close button.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The category names.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// The category of each setting, an index in `categories`.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// The names of the settings.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The line under each name.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// Each setting's choices; one with none is a switch.
    #[prop(default)]
    pub choices: Prop<Vec<Vec<SharedString>>>,
    /// Each setting's default: the choice's index, or 1 for a switch that is on.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PreferencesWindowVariant>,
}

/// What a [`PreferencesWindow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PreferencesWindowEvent {
    /// A setting changed: its index and its value.
    #[args(row, value)]
    Change(u32, u32),
    /// Every setting went back to its default.
    Reset,
    /// The close button was pressed.
    Close,
}

/// The width of the sidebar.
const SIDEBAR: Points = px(space::S16.0 * 3.0);

/// The least room a setting's words keep beside its choices, which go under them where there is less.
const WORDS: Points = px(space::S16.0 * 3.0);

/// The categories are tabs the arrow keys move between, a sidebar on the desktops and a row that scrolls on phones; a restored setting glows once.
#[component]
pub fn PreferencesWindow(props: PreferencesWindowProps, cx: Scope<PreferencesWindowEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let of = move |list: Prop<Vec<SharedString>>, i: usize| list.with(|l| l.get(i).cloned().unwrap_or_default());
    let framed = move || props.variant.get() == PreferencesWindowVariant::Window;
    let values = signal(props.values.get_untracked());
    effect(move || values.set(props.values.get()));
    let picked = signal(0_usize);
    let categories = told(props.categories);
    let category = computed(move || categories.with(|c| if c.contains(&picked.get()) { Some(picked.get()) } else { c.first().copied() }));
    let restored = signal(Vec::<usize>::new());
    let clearing = stored(None::<Spawned<()>>);
    let value = move |r: usize| values.with(|v| v.get(r).copied().unwrap_or(0));
    let set = move |r: usize, next: u32| {
        values.update(|v| {
            if v.len() <= r {
                v.resize(r + 1, 0);
            }
            v[r] = next;
        });
        cx.emit(PreferencesWindowEvent::Change(r as u32, next));
    };
    let row = move |(at, r): (usize, usize)| {
        let (name, hint) = (move || of(props.rows, r), move || of(props.hints, r));
        let glow = animated_value(0.0);
        effect(move || {
            if restored.with(|v| v.contains(&r)) {
                glow.set(1.0);
                animate(&glow, 0.0, motion::EMPHASIS, motion::OUT);
            }
        });
        let options = computed(move || props.choices.with(|c| c.get(r).cloned().unwrap_or_default()));
        let control = dynamic(move || {
            if options.with(Vec::is_empty) {
                return switch().label(name).hint(hint).checked(move || value(r) == 1).variant(SwitchVariant::Row).on_change(move |on: &bool| set(r, u32::from(*on))).into_element();
            }
            let words = view()
                .flex_1()
                .basis(WORDS)
                .gap(space::S0_5)
                .child(typeset(text(name), text::LABEL).text_color(color::foreground))
                .child(typeset(text(hint), text::BODY).text_color(color::muted_foreground).style_when(move || !says(&hint()), |s| s.hidden()));
            let choice = segmented_control().label(name).items(options).value(move || value(r)).size(Size::Small).on_change(move |at: &u32| set(r, *at));
            view().flex_row().flex_wrap().items_center().gap_x(space::S6).gap_y(space::S3).child(words).child(uncaptioned(choice)).into_element()
        });
        view()
            .relative()
            .py(space::S4)
            .border_t(if at == 0 { space::S0 } else { stroke::BORDER })
            .border_color(color::border)
            .child(view().absolute().top(space::S1).bottom(space::S1).left(-space::S3).right(-space::S3).rounded(radius::MD).bg(color::accent).bind_opacity(&glow))
            .child(control)
    };
    let restore = move || {
        let start = props.values.get_untracked();
        let changed = (0..start.len()).filter(|r| values.with_untracked(|v| v.get(*r) != start.get(*r))).collect();
        values.set(start);
        restored.set(changed);
        if let Some(clock) = clearing.replace(Some(set_timeout(Duration::from_millis(motion::EMPHASIS as u64), move || restored.set(Vec::new())))) {
            clock.cancel();
        }
        cx.emit(PreferencesWindowEvent::Reset);
    };
    let shown = animated_value(1.0);
    let go = move |c: usize| {
        if category.get_untracked() != Some(c) {
            shown.set(0.0);
            animate(&shown, 1.0, motion::BASE, motion::OUT);
        }
        picked.set(c);
    };
    let tab = move |c: usize| {
        let here = move || category.get() == Some(c);
        let button = nsh_base::tab()
            .selected(here)
            .accessibility_label(move || Some(of(props.categories, c)))
            .on_press(move || go(c))
            .justify_center()
            .h(touch_height(size::CONTROL_SMALL))
            .min_w(touch_min())
            .px(space::S2_5)
            .rounded(radius::MD)
            .text_color(move || if here() { color::foreground() } else { color::muted_foreground() })
            .bg(move || if here() { color::accent() } else { AdaptiveColor::TRANSPARENT })
            .hover(|s| s.bg(color::accent).text_color(color::foreground))
            .focus_visible(ringed_inside)
            .child(typeset(text(move || of(props.categories, c)).number_of_lines(1), text::BODY).style_when(here, |s| s.font_weight(FontWeight(text::LABEL.weight))));
        state_transition(button)
    };
    let wide = is_desktop();
    let tabs = nsh_base::tabs().accessibility_label(move || Some(word(0))).gap(space::S1).p(space::S2).style_when(!wide, |s| s.flex_row()).child(dynamic(move || categories.get().into_iter().map(tab).collect::<Vec<_>>()));
    let sidebar = if wide {
        view().w(SIDEBAR).flex_shrink(0.0).border_r(stroke::BORDER).border_color(color::border).child(tabs).into_element()
    } else {
        view().border_b(stroke::BORDER).border_color(color::border).child(scroll().horizontal().child(tabs)).into_element()
    };
    let listed = told(props.rows);
    let settings = dynamic(move || {
        let here = category.get().map(|c| c as u32);
        let rows: Vec<usize> = listed.get().into_iter().filter(|r| here.is_some() && props.members.with(|m| m.get(*r).copied()) == here).collect();
        view().children(rows.into_iter().enumerate().map(row))
    });
    let page = view()
        .role(AccessibilityRole::TabPanel)
        .label(move || category.get().map(|c| of(props.categories, c)).unwrap_or_default())
        .flex_1()
        .px(space::S6)
        .pb(space::S4)
        .child(view().bind_opacity(&shown).child(settings))
        .child(named(move || word(1), move || view().flex_row().justify_end().pt(space::S2).child(button().label(move || word(1)).variant(ButtonVariant::Outline).size(Size::Small).on_press(restore))));
    let strip = move || {
        let title = view().flex_1().child(named(move || word(0), move || typeset(text(move || word(0)), text::TITLE).role(AccessibilityRole::Header).text_color(color::card_foreground)));
        let close = move || icon_button().label(move || word(2)).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || cx.emit(PreferencesWindowEvent::Close));
        view().flex_row().items_center().gap(space::S2).h(touch_height(size::HEADER)).pl(space::S4).pr(space::S2).border_b(stroke::BORDER).border_color(color::border).child(title).child(named(move || word(2), close))
    };
    frame(view())
        .w_full()
        .style_when(move || !framed(), |s| s.border(space::S0).rounded(radius::NONE).bg(|| AdaptiveColor::TRANSPARENT))
        .child(when(move || framed() && (says(&word(0)) || says(&word(2))), strip))
        .child(view().style_when(wide, |s| s.flex_row()).child(sidebar).child(page))
}
