//! 0171 CommandPalette: every command of the app behind one key and ⌘K, found by typing, run by Return (reference image 9 db.query console, image 3 DROPDOWN).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    ButtonVariant, button,
    adaptive::touch_height,
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`CommandPalette`]; `modal` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum CommandPaletteVariant {
    /// A key that opens the palette over the screen; ⌘K or Ctrl+K opens it too.
    #[default]
    Modal,
    /// The palette always in place, in the page.
    Inline,
}

/// The props of [`CommandPalette`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandPaletteProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The name on the key that opens it.
    #[prop(default)]
    pub trigger: Prop<SharedString>,
    /// The search field's hint.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The group headings.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The commands of each group.
    #[prop(default)]
    pub commands: Prop<Vec<Vec<SharedString>>>,
    /// The shortcut shown beside each command, in the shape of `commands`.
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

/// The highlighted row: a muted band.
const HOT: &str = "group focus:bg-muted";
/// The highlighted row's vermilion tick.
const TICK: &str = "opacity-0 group-focus:opacity-100";

/// A command palette: the panel drops in from above, the highlighted row lights a vermilion tick.
#[component]
pub fn CommandPalette(props: CommandPaletteProps, cx: Scope<CommandPaletteEvent>) -> impl IntoElement {
    let inline = move || props.variant.get() == CommandPaletteVariant::Inline;
    let open = signal(false);
    on_key("mod+k", move |_| open.set(true));
    let items = move || {
        props.groups.with(|groups| {
            props.commands.with(|commands| {
                groups
                    .iter()
                    .enumerate()
                    .flat_map(|(g, heading)| {
                        commands.get(g).into_iter().flatten().enumerate().map(move |(i, name)| nsh_base::CommandItem::new(format!("{g}:{i}"), name.clone()).group(heading.clone()))
                    })
                    .collect::<Vec<_>>()
            })
        })
    };
    let shortcut = move |id: &str| {
        let (g, i) = id.split_once(':').and_then(|(g, i)| Some((g.parse::<usize>().ok()?, i.parse::<usize>().ok()?))).unwrap_or_default();
        props.shortcuts.with(|s| s.get(g).and_then(|row| row.get(i)).map(|k| k.trim().to_string()).unwrap_or_default())
    };
    let run = move |id: &SharedString| {
        let Some((g, i)) = id.split_once(':').and_then(|(g, i)| Some((g.parse::<u32>().ok()?, i.parse::<u32>().ok()?))) else {
            log::error!("CommandPalette: a command id without its place: {id}");
            return;
        };
        open.set(false);
        cx.emit(CommandPaletteEvent::Run(g, i));
    };
    let palette = move || {
        nsh_base::command()
            .items(items)
            .placeholder(move || Some(props.placeholder.get()))
            .accessibility_label(move || Some(props.label.get()))
            .search_accessibility_label(move || Some(props.placeholder.get()))
            .auto_focus(true)
            .on_select(move |id: &SharedString| run(id))
            .on_cancel(move || open.set(false))
            .search_bar_style(|s| s.flex_row().items_center().gap(space::S2).h(touch_height(size::CONTROL_LARGE)).px(space::S3).border_b(stroke::BORDER).border_color(color::foreground))
            .list_style(|s| s.max_h(space::S9 * 6.0).py(space::S1))
            .item_class(Some(SharedString::from(HOT)))
            .item_style(|s| s.flex_row().items_center().gap(space::S3).min_h(touch_height(size::CONTROL)).px(space::S3))
            .group_style(|s| s.px(space::S3).pt(space::S2).pb(space::S1).text_color(color::muted_foreground))
            .separator_style(|s| s.h(stroke::HAIRLINE).bg(color::border))
            .render_item(move |e: &nsh_base::CommandEntry| {
                let keys = shortcut(&e.id);
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S3)
                    .flex_1()
                    .child(view().w(stroke::BORDER).h(space::S4).bg(color::accent).app_class(Some(SharedString::from(TICK))))
                    .child(typeset(text(e.label.clone()), text::LABEL).uppercase().flex_1().text_color(color::foreground))
                    .child(typeset(text(keys.clone()), text::MICRO).px(space::S1).rounded(radius::KEY).border(stroke::HAIRLINE).border_color(color::border).text_color(color::muted_foreground).style_when(move || keys.is_empty(), |s| s.hidden()))
            })
            .render_group(|g: &nsh_base::CommandGroup| typeset(text(g.heading.clone()), text::MICRO).uppercase())
            .empty(typeset(text(props.empty), text::BODY).p(space::S4).text_center().text_color(color::muted_foreground))
            .w_full()
            .rounded(radius::MICRO)
            .border(stroke::BORDER)
            .border_color(color::foreground)
            .bg(color::card)
            .overflow_hidden()
    };
    view().w_full().child(dynamic(move || {
        if inline() {
            return palette().into_element();
        }
        view()
            .child(button().label(props.trigger).variant(ButtonVariant::Outline).on_press(move || open.set(true)))
            .child(when(
                move || open.get(),
                move || {
                    let drop = animated_value(0.0);
                    if !reduce_motion() {
                        drop.keyframes([Keyframe::new(-space::S6.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                    }
                    nsh_base::dialog()
                        .label(props.label)
                        .on_cancel(move || open.set(false))
                        .child(
                            view()
                                .flex_1()
                                .items_center()
                                .pt(space::S9)
                                .px(space::S4)
                                .bg(color::background)
                                // Closes on a press; neither a Tab stop nor an element screen readers meet, so its palette is read on its own.
                                .focusable(false)
                                .accessible(false)
                                .on_press(move || open.set(false))
                                .child(view().w_full().max_w(space::S9 * 12.0).focusable(false).accessible(false).on_press(|| {}).bind_transform(TransformKind::TranslateY, &drop).child(palette())),
                        )
                },
            ))
            .into_element()
    }))
}
