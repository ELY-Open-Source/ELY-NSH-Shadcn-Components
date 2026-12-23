//! 0175 Toolbar: tools in ruled groups along one bar, the arrow keys walking them, the tools that do not fit folded into a menu (reference image 4 transport row, image 2 key bank).

use nsh_core::prelude::*;

use crate::{
    IconButtonVariant, Size, icon_button, menu_item,
    styled::{button::height, icon::IconGlyph, select::{popup, popup_away}},
    tokens::{color, radius, space, stroke},
};

/// The look of a [`Toolbar`]; `bar` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ToolbarVariant {
    /// A card bar ruled in ink, quiet keys.
    #[default]
    Bar,
    /// Framed keys on an open strip.
    Keys,
}

/// The props of [`Toolbar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// What screen readers call each tool.
    #[prop(default)]
    pub tools: Prop<Vec<SharedString>>,
    /// The glyph of each tool.
    #[prop(default)]
    pub glyphs: Prop<Vec<IconGlyph>>,
    /// What screen readers call each group.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// Each tool's group, an index in `groups`.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// What screen readers hear on the key of the folded tools.
    #[prop(default)]
    pub more: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ToolbarVariant>,
    /// The keys' side: 32, 40 or 48 pt.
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

/// A toolbar: narrowing the bar folds the last tools into the more key's menu, widening brings them back.
#[component]
pub fn Toolbar(props: ToolbarProps, cx: Scope<ToolbarEvent>) -> impl IntoElement {
    let keys = move || props.variant.get() == ToolbarVariant::Keys;
    let wide = signal(0.0_f32);
    let count = move || props.tools.with(Vec::len);
    let fits = move || {
        let side = height(props.size.get()).0 + space::S1.0;
        let all = count() as f32 * side + props.groups.with(Vec::len) as f32 * space::S3.0;
        if all <= wide.get() { count() } else { ((wide.get() - side - space::S3.0) / side).floor().max(0.0) as usize }
    };
    let name = move |i: usize| props.tools.with(|t| t.get(i).cloned().unwrap_or_default());
    let tool = move |i: usize| {
        icon_button()
            .glyph(move || props.glyphs.with(|g| g.get(i).copied().unwrap_or_default()))
            .label(Prop::bind(move || name(i)))
            .variant(move || if keys() { IconButtonVariant::Outline } else { IconButtonVariant::Quiet })
            .size(props.size)
            .on_press(move || cx.emit(ToolbarEvent::Use(i as u32)))
    };
    let group = move |g: usize, shown: usize| {
        let members = props.members.with(|m| m.iter().enumerate().filter(|(i, at)| **at as usize == g && *i < shown).map(|(i, _)| i).collect::<Vec<_>>());
        let empty = members.is_empty();
        nsh_base::toolbar_group()
            .accessibility_label(move || props.groups.with(|t| t.get(g).cloned()))
            .flex_row()
            .gap(space::S1)
            .pl(if g > 0 { space::S3 } else { space::S0 })
            .border_l(if g > 0 { stroke::HAIRLINE } else { space::S0 })
            .border_color(color::border)
            .style_when(move || empty, |s| s.hidden())
            .children(members.into_iter().map(tool))
    };
    let more = move |shown: usize| {
        let hidden = (shown..count()).collect::<Vec<_>>();
        nsh_base::menu()
            .placement(Placement::Bottom)
            .align(Align::End)
            .offset(space::S1)
            .popup_style(popup)
            .popup_starting_style(popup_away)
            .popup_ending_style(popup_away)
            .trigger(icon_button().glyph(IconGlyph::ChevronDown).label(props.more).variant(IconButtonVariant::Quiet).size(props.size))
            .child(view().min_w(space::S9 * 3.0).py(space::S1).children(hidden.into_iter().map(move |i| menu_item().label(move || name(i)).on_select(move || cx.emit(ToolbarEvent::Use(i as u32))))))
    };
    view()
        .w_full()
        .on_layout(move |b: &Bounds<Points>| wide.set(b.size.width.0 - space::S2.0 * 2.0))
        .child(
            nsh_base::toolbar()
                .accessibility_label(move || Some(props.label.get()))
                .flex_row()
                .items_center()
                .gap(space::S3)
                .p(space::S1)
                .px(space::S2)
                .rounded(radius::MICRO)
                .border(move || if keys() { space::S0 } else { stroke::BORDER })
                .border_color(color::foreground)
                .bg(move || if keys() { AdaptiveColor::TRANSPARENT } else { color::card() })
                .child(dynamic(move || {
                    let shown = fits();
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S3)
                        .children((0..props.groups.with(Vec::len)).map(move |g| group(g, shown)))
                        .children((shown < count()).then(|| more(shown)))
                })),
        )
}
