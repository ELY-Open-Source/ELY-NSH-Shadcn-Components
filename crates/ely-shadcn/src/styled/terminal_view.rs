//! 0268 TerminalView: a console session in a framed panel; the app's output lines print under an ink header with the link lamp, typed commands echo and go to the app on Return (reference image 6 terminal panels, image 2 panel headers).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    IconButtonVariant, IconGlyph, Size,
    motion::animate,
    styled::{
        copy_button::{CopyButtonVariant, copy_button},
        icon_button::icon_button,
        text::typeset,
    },
    tokens::{color, icon, motion, radius, size, space, stroke, text},
};

/// The look of a [`TerminalView`]; `panel` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TerminalViewVariant {
    /// An ink header over the console.
    #[default]
    Panel,
    /// The console alone, its keys floating at the top right.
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
    /// The output so far, a line each; lines added later print as they come.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The link to the device is up: the lamp lights and the console takes typing.
    #[prop(default)]
    pub connected: Prop<bool>,
    /// The words: clear, copy, connected, disconnected.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TerminalViewVariant>,
    /// The console height: 16, 8 or 24 rows.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TerminalView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TerminalViewEvent {
    /// Return was pressed: the command typed.
    #[args(command)]
    Command(String),
    /// The console was cleared.
    Clear,
}

/// The console rows at `size`.
fn rows(size: Size) -> f32 {
    match size {
        Size::Small => 8.0,
        Size::Default => 16.0,
        Size::Large => 24.0,
    }
}

/// A console: a scan line sweeps the screen as the link comes up, the lamp breathes while it holds, and the screen dims under hatching while it is down.
#[component]
pub fn TerminalView(props: TerminalViewProps, cx: Scope<TerminalViewEvent>) -> impl IntoElement {
    let panel = move || props.variant.get() == TerminalViewVariant::Panel;
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let term = component_ref::<nsh_base::Terminal>();
    let (ready, written, draft, transcript) = (signal(false), signal(0usize), signal(String::new()), signal(String::new()));
    let write = move |data: &str| {
        let Some(api) = term.api::<nsh_base::TerminalApi>() else {
            log::error!(target: "ely::terminal", "the console wrote before it mounted");
            return;
        };
        api.write(data.to_string());
        transcript.set(api.text());
    };
    effect(move || {
        if !ready.get() {
            return;
        }
        let fresh: Vec<SharedString> = props.lines.with(|l| l.iter().skip(written.get_untracked()).cloned().collect());
        if fresh.is_empty() && written.get_untracked() > 0 {
            return;
        }
        written.set(props.lines.with(Vec::len));
        let mut out = String::from(if written.get_untracked() > fresh.len() { "\r\x1b[K" } else { "" });
        for line in &fresh {
            out.push_str(line);
            out.push_str("\r\n");
        }
        out.push_str(&props.prompt.get_untracked());
        out.push_str(&draft.get_untracked());
        write(&out);
    });
    let take = move |data: &SharedString| {
        if !props.connected.get_untracked() || data.starts_with('\x1b') {
            return;
        }
        for c in data.chars() {
            match c {
                '\r' | '\n' => {
                    let command = draft.get_untracked();
                    draft.set(String::new());
                    write("\r\n");
                    cx.emit(TerminalViewEvent::Command(command));
                }
                '\x7f' | '\x08' => {
                    if draft.with_untracked(|d| !d.is_empty()) {
                        draft.update(|d| {
                            d.pop();
                        });
                        write("\x08 \x08");
                    }
                }
                c if !c.is_control() => {
                    draft.update(|d| d.push(c));
                    write(&c.to_string());
                }
                _ => {}
            }
        }
    };
    let clear = move || {
        let Some(api) = term.api::<nsh_base::TerminalApi>() else { return };
        api.reset();
        draft.set(String::new());
        write(&props.prompt.get_untracked());
        cx.emit(TerminalViewEvent::Clear);
    };
    let (sweep, glow, breathe, dim) = (animated_value(0.0), animated_value(0.0), animated_value(1.0), animated_value(0.0));
    let height = signal(0.0_f32);
    effect(move || {
        let up = props.connected.get();
        animate(&dim, if up { 0.0 } else { 1.0 }, motion::SLOW, motion::OUT);
        if up && !reduce_motion() {
            sweep.keyframes([Keyframe::new(0.0), Keyframe::new(height.get_untracked())], KeyframeTiming::new(motion::EMPHASIS).easing(motion::LINEAR));
            glow.keyframes([Keyframe::new(1.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::LINEAR));
            breathe.keyframes([Keyframe::new(1.0), Keyframe::new(0.4), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
        } else {
            breathe.set(1.0);
        }
    });
    let tall = move || px(text::BODY.line_height.0 * rows(props.size.get())) + space::S2 + space::S2;
    let lamp = move || {
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .child(view().size(icon::INDICATOR * 2.0).rounded(radius::PILL).bg(move || if props.connected.get() { color::inverse_accent() } else { color::led_off() }).bind_opacity(&breathe))
            .child(typeset(text(move || word(if props.connected.get() { 2 } else { 3 })), text::LABEL).text_color(move || if panel() { color::inverse_foreground() } else { color::muted_foreground() }))
    };
    let keys = move |quiet: bool| {
        view()
            .flex_row()
            .gap(space::S1)
            .child(copy_button().value(move || SharedString::from(transcript.get())).label(move || word(1)).variant(if quiet { CopyButtonVariant::Quiet } else { CopyButtonVariant::Outline }).size(Size::Small))
            .child(icon_button().glyph(IconGlyph::Trash).label(move || word(0)).variant(if quiet { IconButtonVariant::Quiet } else { IconButtonVariant::Outline }).size(Size::Small).on_press(clear))
    };
    let screen = view()
        .relative()
        .h(tall)
        .p(space::S2)
        .bg(color::card)
        .overflow_hidden()
        .on_layout(move |b: &Bounds<Points>| height.set(b.size.height.0))
        .child(
            nsh_base::terminal()
                .component_ref(&term)
                .font_family(text::BODY.font)
                .font_size(text::BODY.size)
                .line_height(text::BODY.line_height)
                .accessibility_label(move || Some(props.label.get()))
                .flex_1()
                .on_resize(move |_: &nsh_base::TerminalEvent| ready.set(true))
                .on_data(move |data: &SharedString| take(data)),
        )
        .child(
            view()
                .absolute()
                .left(space::S0)
                .right(space::S0)
                .top(space::S0)
                .h(stroke::BORDER)
                .bg(color::accent)
                .pointer_events(PointerEvents::None)
                .opacity(0.0)
                .bind_opacity(&glow)
                .bind_transform(TransformKind::TranslateY, &sweep),
        )
        .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::None).bind_opacity(&dim).child(crate::styled::dialog::hatched().absolute().inset(space::S0)))
        .child(when(move || !panel(), move || view().absolute().top(space::S2).right(space::S2).flex_row().items_center().gap(space::S2).child(lamp()).child(keys(true))));
    view()
        .w_full()
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(move || if panel() { color::foreground() } else { color::border() })
        .overflow_hidden()
        .child(when(panel, move || {
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .h(size::PANEL_HEADER)
                .px(space::S3)
                .bg(color::inverse)
                .child(lamp())
                .child(keys(false))
        }))
        .child(screen)
}
