//! 0175 Toolbar: icon buttons in groups along one bar; the ones that do not fit fold into a menu.

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_min,
    motion::duration,
    styled::{
        button::height,
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{popup_away, raised, scrim_style},
        menu::{DROP, rows, surface},
        menu_item::menu_item,
        nav_bar::{fits, strut},
        text::typeset,
    },
    tokens::{color, motion, radius, shadow, space, stroke, text},
};

/// The look of a [`Toolbar`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToolbarVariant {
    /// Quiet buttons in a bordered bar.
    #[default]
    Default,
    /// Bordered buttons without a bar around them.
    Outline,
}

/// The props of [`Toolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The names of the tools: screen readers hear them, a resting pointer shows them, and so does the menu of the folded ones.
    #[prop(default)]
    pub tools: Prop<Vec<SharedString>>,
    /// The icon of each tool.
    #[prop(default)]
    pub glyphs: Prop<Vec<IconGlyph>>,
    /// What screen readers call each group.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The group of each tool, an index in `groups`; those without one come last.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// What screen readers call the button of the menu the tools fold into.
    #[prop(default)]
    pub more: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ToolbarVariant>,
    /// The side of the buttons: 32, 36 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`Toolbar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolbarEvent {
    /// A tool was used: its index.
    #[args(index)]
    Use(u32),
}

/// A hint with an icon's name, shown under a resting pointer or with the keyboard focus.
pub(crate) fn tip(words: impl Fn() -> SharedString + 'static) -> nsh_base::TooltipElement {
    let Easing::Bezier(x1, y1, x2, y2) = motion::OUT else {
        unreachable!("motion::OUT is a cubic Bézier")
    };
    let away = || Some(SharedString::from("opacity-0 scale-95"));
    nsh_base::tooltip().starting_class(away()).ending_class(away()).transition().duration(duration(motion::FAST)).ease_bezier(x1, y1, x2, y2).child(
        typeset(text(words).number_of_lines(1), text::CAPTION).px(space::S3).py(space::S1_5).rounded(radius::MD).shadow(shadow::MD).bg(color::foreground).text_color(color::background),
    )
}

/// The room between two buttons `side` wide: touches need 44 pt from one to the next.
pub(crate) fn apart(side: Points) -> Points {
    (touch_min() - side).max(space::S1)
}

/// The arrow keys walk the tools as one stop of Tab; the last ones fold into the menu as the bar gets narrower and come back as it widens.
#[component]
pub fn Toolbar(props: ToolbarProps, cx: Scope<ToolbarEvent>) -> impl IntoElement {
    let outline = move || props.variant.get() == ToolbarVariant::Outline;
    let wide = signal(f32::MAX);
    let count = move || props.tools.with(Vec::len);
    let side = move || height(props.size.get());
    let gap = move || apart(side());
    // Between two groups: a line in the bar, room between bordered buttons.
    let between = move || if outline() { space::S1 } else { stroke::BORDER };
    let name = move |i: usize| props.tools.with(|t| t.get(i).cloned().unwrap_or_default());
    let glyph = move |i: usize| props.glyphs.with(|g| g.get(i).copied());
    // The group of tool `i`, past the last named one without one.
    let group_of = move |i: usize| {
        let named = props.groups.with(Vec::len);
        props.members.with(|m| m.get(i).map_or(named, |g| (*g as usize).min(named)))
    };
    let members = move |g: usize, shown: usize| (0..shown.min(count())).filter(|i| group_of(*i) == g).collect::<Vec<_>>();
    let filled = move |shown: usize| (0..=props.groups.with(Vec::len)).filter(|g| !members(*g, shown).is_empty()).collect::<Vec<_>>();
    // The width of the bar with its first `shown` tools, and the menu's button when there are more.
    let width = move |shown: usize| {
        let folds = usize::from(shown < count());
        let (buttons, runs) = ((shown + folds) as f32, (filled(shown).len() + folds) as f32);
        let ends = if outline() { 0.0 } else { (space::S1 + stroke::BORDER).0 * 2.0 };
        buttons * side().0 + (buttons - runs) * gap().0 + (runs - 1.0).max(0.0) * (gap() * 2.0 + between()).0 + ends
    };
    let shown = computed(move || (0..=count()).rev().find(|n| fits(width(*n), wide)).unwrap_or(0));
    let divider = move || nsh_base::toolbar_separator().w(between).h(space::S5).mx(gap).self_center().bg(move || if outline() { AdaptiveColor::TRANSPARENT } else { color::border() });
    let tool = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
        let i = index.get_untracked();
        icon_button()
            .glyph(move || glyph(i).unwrap_or_default())
            .label(move || name(i))
            .variant(move || if outline() { IconButtonVariant::Outline } else { IconButtonVariant::Ghost })
            .size(props.size)
            .tooltip(tip(move || name(i)))
            .on_press(move || cx.emit(ToolbarEvent::Use(i as u32)))
    };
    let group = move |index: ReadSignal<usize>, place: ReadSignal<usize>| {
        let g = index.get_untracked();
        view()
            .flex_row()
            .child(dynamic(move || (place.get() > 0).then(divider)))
            .child(nsh_base::toolbar_group().accessibility_label(move || props.groups.with(|t| t.get(g).cloned())).flex_row().gap(gap).child(each(move || members(g, shown.get()), |i: &usize| *i, tool)))
    };
    let more = move || {
        let item = move |index: ReadSignal<usize>, _: ReadSignal<usize>| {
            let i = index.get_untracked();
            menu_item().label(move || name(i)).icon(move || glyph(i)).on_select(move || cx.emit(ToolbarEvent::Use(i as u32)))
        };
        let menu = nsh_base::menu()
            .align(Align::End)
            .offset(DROP + space::S1)
            .margin(space::S2)
            .popup_style(surface)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .backdrop_style(scrim_style)
            .trigger(icon_button().glyph(IconGlyph::More).label(props.more).variant(move || if outline() { IconButtonVariant::Outline } else { IconButtonVariant::Ghost }).size(props.size))
            .child(rows().child(each(move || (shown.get()..count()).collect::<Vec<_>>(), |i: &usize| *i, item)));
        view().flex_row().child(dynamic(move || (shown.get() > 0).then(divider))).child(menu)
    };
    view()
        .w_full()
        .flex_shrink(1.0)
        .items_start()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0))
        .child(strut(move || width(count())))
        .child(
            nsh_base::toolbar()
                .accessibility_label(move || Some(props.label.get()))
                .flex_row()
                .items_center()
                .style_when(move || !outline(), |s| s.p(space::S1).rounded(radius::LG).border(stroke::BORDER).border_color(color::border).bg(raised).shadow(shadow::XS))
                .child(each(move || filled(shown.get()), |g: &usize| *g, group))
                .child(when(move || shown.get() < count(), more)),
        )
}
