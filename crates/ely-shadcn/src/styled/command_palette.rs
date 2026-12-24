//! 0171 CommandPalette: every command of the app in one searchable list, opened by a button or ⌘K, or standing in the page.

use nsh_core::{element::StyleRefinement, prelude::*};

use crate::{
    Size,
    adaptive::{touch_height, touch_min, touch_slop},
    styled::{
        button::{ButtonVariant, face},
        icon::{IconGlyph, IconVariant, icon},
        look::{appear, heading, named, row, row_states, says, scrim},
        menu::hugged,
        text::typeset,
    },
    tokens::{color, radius, shadow, size, space, stroke, text},
};

/// The look of a [`CommandPalette`]; `modal` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CommandPaletteVariant {
    /// A button that opens the palette over the page; ⌘K or Ctrl+K opens it too.
    #[default]
    Modal,
    /// The palette in the page, always open.
    Inline,
}

/// The props of [`CommandPalette`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandPaletteProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The label of the button that opens it; empty shows none.
    #[prop(default)]
    pub trigger: Prop<SharedString>,
    /// The hint in the search field; screen readers name the field by it, and by `label` without it.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The headings of the groups.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The commands of each group.
    #[prop(default)]
    pub commands: Prop<Vec<Vec<SharedString>>>,
    /// The shortcut of each command, in the shape of `commands`; an empty one shows none.
    #[prop(default)]
    pub shortcuts: Prop<Vec<Vec<SharedString>>>,
    /// Shown when nothing matches.
    #[prop(default)]
    pub empty: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CommandPaletteVariant>,
}

/// What a [`CommandPalette`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandPaletteEvent {
    /// A command was run: its group and its index in the group.
    #[args(group, command)]
    Run(u32, u32),
}

/// The widest the palette gets over the page: 512 pt.
const WIDTH: f32 = space::S16.0 * 8.0;

/// The keystroke that opens the palette.
const OPEN: &str = "mod+k";

/// The id of the item at `(group, index)` in a list of groups.
pub(crate) fn id_of(group: usize, index: usize) -> String {
    format!("{group}:{index}")
}

/// The place an [`id_of`] names.
pub(crate) fn place_of(id: &str) -> Option<(usize, usize)> {
    let (group, index) = id.split_once(':')?;
    Some((group.parse().ok()?, index.parse().ok()?))
}

/// The bar a search field stands in, over its results.
pub(crate) fn search_bar(style: StyleRefinement) -> StyleRefinement {
    style.flex_row().items_center().gap(space::S2).min_h(size::TOUCH_MIN).px(space::S3).border_b(stroke::BORDER).border_color(color::border)
}

/// The search field in a [`search_bar`].
pub(crate) fn search_entry(style: StyleRefinement) -> StyleRefinement {
    style
        .flex_1()
        .min_w(space::S0)
        .h(size::TOUCH_MIN)
        .font_family(text::INPUT.font)
        .font_weight(FontWeight(text::INPUT.weight))
        .text_size(text::INPUT.size)
        .text_color(color::foreground)
        .placeholder_color(color::muted_foreground)
        .caret_color(color::foreground)
}

/// The line between two groups of results, from edge to edge.
pub(crate) fn rule(style: StyleRefinement) -> StyleRefinement {
    style.h(stroke::BORDER).mx(-space::S1).my(space::S1).bg(color::border)
}

/// The height of a list that shows `count` rows under two headings; half a row shows that more follow.
pub(crate) fn list_height(count: f32) -> Points {
    let heading = text::CAPTION.line_height + space::S1_5 * 2.0;
    touch_height(size::CONTROL_SMALL) * count + heading * 2.0 + space::S1 * 3.0 + stroke::BORDER
}

/// The search icon at the start of a [`search_bar`].
pub(crate) fn search_mark() -> impl IntoElement {
    icon().glyph(IconGlyph::Search).variant(IconVariant::Muted).size(Size::Small)
}

/// Typing narrows the commands, the arrow keys and the pointer move the highlight, Return runs the highlighted one; Escape clears the search, then closes.
#[component]
pub fn CommandPalette(props: CommandPaletteProps, cx: Scope<CommandPaletteEvent>) -> impl IntoElement {
    let open = signal(false);
    let items = move || {
        let heading = move |g: usize| props.groups.with(|t| t.get(g).filter(|h| says(h)).cloned());
        let item = move |g: usize, i: usize, name: &SharedString| {
            let item = nsh_base::CommandItem::new(id_of(g, i), name.clone());
            match heading(g) {
                Some(heading) => item.group(heading),
                None => item,
            }
        };
        props.commands.with(|c| c.iter().enumerate().flat_map(|(g, row)| row.iter().enumerate().filter(|(_, name)| says(name)).map(move |(i, name)| item(g, i, name))).collect::<Vec<_>>())
    };
    let keys = move |id: &str| place_of(id).and_then(|(g, i)| props.shortcuts.with(|s| s.get(g).and_then(|row| row.get(i)).cloned())).unwrap_or_default();
    let run = move |id: &SharedString| {
        if let Some((g, i)) = place_of(id) {
            open.set(false);
            cx.emit(CommandPaletteEvent::Run(g as u32, i as u32));
        }
    };
    let palette = move || {
        nsh_base::command()
            .items(items)
            .placeholder(move || Some(props.placeholder.get()))
            .accessibility_label(move || Some(props.label.get()))
            .search_accessibility_label(move || Some(if props.placeholder.with(|p| says(p)) { props.placeholder.get() } else { props.label.get() }))
            .on_select(run)
            .on_cancel(move || open.set(false))
            .search_prefix(search_mark())
            .search_bar_style(search_bar)
            .search_style(search_entry)
            .list_style(|s| s.max_h(list_height(if is_desktop() { 5.5 } else { 4.5 })).p(space::S1))
            .item_class(Some(row_states()))
            .item_style(|s| row(s, Size::Default))
            .group_style(heading)
            .separator_style(rule)
            .render_item(move |e: &nsh_base::CommandEntry| {
                let keys = keys(&e.id);
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(text(e.label.clone()).number_of_lines(1).flex_1())
                    .child(says(&keys).then(|| typeset(text(keys).number_of_lines(1), text::CAPTION).max_w(relative(0.5)).text_color(color::muted_foreground)))
            })
            .empty(named(move || props.empty.get(), move || typeset(text(props.empty), text::BODY).px(space::S4).py(space::S6).text_center().text_color(color::muted_foreground)))
            .w_full()
            .rounded(radius::LG)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::popover)
            .text_color(color::popover_foreground)
            .overflow_hidden()
    };
    let button = move || {
        let button = nsh_base::button()
            .accessibility_label(move || Some(props.trigger.get()))
            .has_popup(true)
            .on_press(move || open.set(true))
            .min_w(touch_min())
            .flex_row()
            .items_center()
            .gap(space::S2)
            .hit_slop(touch_slop(nsh_core::Size::new(size::TOUCH_MIN, size::CONTROL)))
            .h(size::CONTROL)
            .max_w(relative(1.0))
            .px(space::S3);
        face(button, || ButtonVariant::Outline)
            .child(search_mark())
            .child(typeset(text(props.trigger).number_of_lines(1), text::BODY).flex_shrink(1.0).text_color(color::muted_foreground))
            .child(is_desktop().then(|| typeset(text(key_label(OPEN)), text::CAPTION).pl(space::S6).text_color(color::muted_foreground)))
    };
    let modal = move || {
        let layer = view()
            .flex_1()
            .items_center()
            .px(space::S4)
            .pb(space::S4)
            .pt_safe_area_plus(if is_desktop() { space::S16 } else { space::S4 })
            .child(scrim().on_press(move || open.set(false)))
            .child(appear(view().w_full().max_w(px(WIDTH))).child(palette().auto_focus(true).shadow(shadow::LG)));
        nsh_base::dialog()
            .label(props.label)
            .animation(move || if reduce_motion() { ModalAnimation::None } else { ModalAnimation::Fade })
            .on_cancel(move || open.set(false))
            .child(layer)
    };
    dynamic(move || {
        if props.variant.get() == CommandPaletteVariant::Inline {
            return palette().shadow(shadow::SM).into_element();
        }
        on_key(OPEN, move |_| open.set(true));
        hugged(named(move || props.trigger.get(), button)).child(when(open, modal)).into_element()
    })
}
