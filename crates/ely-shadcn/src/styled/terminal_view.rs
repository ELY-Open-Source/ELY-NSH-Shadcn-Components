//! 0268 TerminalView: a console that prints the app's output and hands it each command typed, with whether it is connected.

use nsh_core::prelude::*;

use crate::{
    Size,
    motion::animate,
    styled::{
        badge::{BadgeVariant, badge},
        copy_button::{CopyButtonVariant, copy_button},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        look::{named, ringed, says},
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`TerminalView`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TerminalViewVariant {
    /// A bordered card, the connection and the buttons over the console.
    #[default]
    Panel,
    /// The console on a quiet fill, the connection and the buttons over it at the right, no line between.
    Bare,
}

/// The props of [`TerminalView`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TerminalViewProps {
    /// What screen readers call the console.
    pub label: Prop<SharedString>,
    /// Printed before each command.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// The output so far, a string per line: lines added at the end print as they come, any other list prints anew.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Whether the other end is there: without it the output fades and the console takes no typing.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// The words, in order: the clear button, the copy button, connected, disconnected.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TerminalViewVariant>,
    /// The height of the console: 16, 8 or 24 lines.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TerminalView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TerminalViewEvent {
    /// Return was pressed: the command typed.
    #[args(command)]
    Command(String),
    /// The clear button emptied the console.
    Clear,
}

/// Returns to the start of the line and empties it, and rubs out the narrow character before the cursor.
const WIPE: &str = "\r\x1b[K";
const RUB: &str = "\x08 \x08";

/// The console's colors: the theme's for states and code, which read on its surfaces, the bright ones the same.
fn palette() -> nsh_base::TerminalPalette {
    let normal = [color::muted_foreground(), color::destructive(), color::success(), color::warning(), color::syntax_number(), color::syntax_keyword(), color::syntax_type(), color::card_foreground()];
    let mut palette = nsh_base::TerminalPalette::default();
    palette.ansi = Some(std::array::from_fn(|i| nsh_core::prelude::color(normal[i % normal.len()])).into());
    palette
}

/// The lines at `size`.
fn rows(size: Size) -> f32 {
    match size {
        Size::Small => 8.0,
        Size::Default => 16.0,
        Size::Large => 24.0,
    }
}

/// Output prints over the line being typed, which comes back after it; the copy button takes the whole transcript.
#[component]
pub fn TerminalView(props: TerminalViewProps, cx: Scope<TerminalViewEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == TerminalViewVariant::Panel;
    let word = move |at: usize| props.labels.with(|l| l.get(at).filter(|w| says(w)).cloned().unwrap_or_default());
    let console = component_ref::<nsh_base::Terminal>();
    let (ready, transcript) = (signal(false), signal(SharedString::default()));
    let (draft, printed) = (stored(String::new()), stored(None::<Vec<SharedString>>));
    // All that stands before the prompt, and the cells in a line.
    let (above, columns) = (stored(String::new()), stored(0_usize));
    let api = move || {
        let api = console.api::<nsh_base::TerminalApi>();
        if api.is_none() {
            log::error!(target: "ely::terminal", "the console was used before it mounted");
        }
        api
    };
    let write = move |data: &str| {
        if let Some(api) = api() {
            api.write(data.to_string());
            transcript.set(api.text().into());
        }
    };
    // Whether the line being typed is sure to be on one row: what is not ASCII counts as wide, and the prompt's colors count too.
    let single = move |more: usize| {
        let cells = |words: &str| words.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum::<usize>();
        cells(&props.prompt.get_untracked()) + draft.with(|d| cells(d)) + more < columns.with(|c| *c)
    };
    // Writes everything again, as only the console knows on how many rows a long line stands.
    let rewrite = move || {
        if let Some(api) = api() {
            api.reset();
            write(&format!("{}{}{}", above.with(|a| a.clone()), props.prompt.get_untracked(), draft.with(|d| d.clone())));
        }
    };
    let print = move |lines: Vec<SharedString>| {
        let known = printed.with(|p| p.as_ref().filter(|p| lines.starts_with(p)).map(Vec::len));
        let anew = known.is_none() && printed.with(|p| p.is_some());
        if known == Some(lines.len()) {
            return;
        }
        let fresh: String = lines[known.unwrap_or(0)..].iter().map(|line| format!("{line}\r\n")).collect();
        printed.replace(Some(lines));
        if anew {
            above.replace(String::new());
        }
        above.with(|a| a.push_str(&fresh));
        if anew || known.is_some() && !single(0) {
            return rewrite();
        }
        write(&format!("{}{fresh}{}{}", if known.is_some() { WIPE } else { "" }, props.prompt.get(), draft.with(|d| d.clone())));
    };
    effect(move || {
        if ready.get() {
            let lines = props.lines.get();
            untracked(move || print(lines));
        }
    });
    let take = move |data: &SharedString| {
        if !props.connected.get_untracked() || data.starts_with('\x1b') {
            return;
        }
        for c in data.chars() {
            match c {
                '\r' | '\n' => {
                    above.with(|a| a.push_str(&format!("{}{}\r\n", props.prompt.get_untracked(), draft.with(|d| d.clone()))));
                    write("\r\n");
                    cx.emit(TerminalViewEvent::Command(draft.replace(String::new())));
                }
                '\x7f' | '\x08' => {
                    // Only ASCII is sure to be one cell wide; after others the line is written again.
                    match draft.with(|d| d.pop()) {
                        Some(_) if !single(2) => rewrite(),
                        Some(gone) if gone.is_ascii() => write(RUB),
                        Some(_) => write(&format!("{WIPE}{}{}", props.prompt.get_untracked(), draft.with(|d| d.clone()))),
                        None => {}
                    }
                }
                c if !c.is_control() => {
                    draft.with(|d| d.push(c));
                    write(&c.to_string());
                }
                _ => {}
            }
        }
    };
    let clear = move || {
        let Some(api) = api() else { return };
        api.reset();
        draft.replace(String::new());
        above.replace(String::new());
        write(&props.prompt.get_untracked());
        cx.emit(TerminalViewEvent::Clear);
    };
    let seen = animated_value(if props.connected.get_untracked() { 1.0 } else { opacity::DISABLED });
    effect(move || animate(&seen, if props.connected.get() { 1.0 } else { opacity::DISABLED }, motion::BASE, motion::OUT));
    let said = move || word(if props.connected.get() { 2 } else { 3 });
    let state = move || named(said, move || badge().label(said).variant(move || if props.connected.get() { BadgeVariant::Live } else { BadgeVariant::Secondary }));
    let buttons = move || {
        view()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .gap(if is_desktop() { space::S1 } else { space::S3 })
            .child(named(move || word(1), move || copy_button().value(transcript).label(move || word(1)).variant(CopyButtonVariant::Ghost).size(Size::Small)))
            .child(named(move || word(0), move || icon_button().glyph(IconGlyph::Trash).label(move || word(0)).variant(IconButtonVariant::Ghost).size(Size::Small).on_press(clear)))
    };
    let header = move || {
        view().flex_row().items_center().justify_between().h(size::HEADER).pl(space::S3).pr(space::S2).border_b(stroke::BORDER).border_color(color::border).child(view().flex_shrink(1.0).child(state())).child(buttons())
    };
    let corner = move || view().flex_row().items_center().justify_end().gap(space::S2).pt(space::S2).pr(space::S2).child(view().flex_shrink(1.0).child(state())).child(buttons());
    let screen = nsh_base::terminal()
        .component_ref(&console)
        .font_family(text::CODE.font)
        .font_size(text::CODE.size)
        .line_height(text::CODE.line_height)
        .palette(move || Some(palette()))
        .read_only(move || !props.connected.get())
        .accessibility_label(move || Some(props.label.get()))
        .flex_1()
        .bg(AdaptiveColor::TRANSPARENT)
        .on_resize(move |e: &nsh_base::TerminalEvent| {
            if let nsh_base::TerminalEvent::Resize(across, _) = e {
                // A line on many rows keeps the rows of the width it was written in.
                let broken = ready.get_untracked() && !single(0);
                columns.replace(*across as usize);
                if broken {
                    rewrite();
                }
                ready.set(true);
            }
        })
        .on_data(take);
    view()
        .w_full()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(move || if panel() { color::border() } else { AdaptiveColor::TRANSPARENT })
        .bg(move || if panel() { color::card() } else { color::muted() })
        .text_color(color::card_foreground)
        .overflow_hidden()
        .focus_within(ringed)
        .child(when(panel, header))
        .child(when(move || !panel() && (0..4).any(|at| !word(at).is_empty()), corner))
        .child(view().h(move || text::CODE.line_height * rows(props.size.get()) + space::S3 * 2.0).px(space::S4).py(space::S3).bind_opacity(&seen).child(screen))
}
