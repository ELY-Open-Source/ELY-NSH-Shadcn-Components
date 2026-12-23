//! 0246 Dropzone: a field under four crop marks; dragged files spread the marks, raise the hatch and set the arrow bobbing, a drop pulses the border and counts the files refused (reference image 1 registration marks, image 9 hatched fields).

use nsh_core::{PointerEvents, TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        icon::{IconGlyph, IconVariant, icon},
        text::typeset,
    },
    tokens::{color, motion, size, space, stroke, text},
};

/// The look of a [`Dropzone`]; `plate` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DropzoneVariant {
    /// A tall field, the words centred.
    #[default]
    Plate,
    /// One band, the key at its end; the formats and the key wrap under the words on narrow screens.
    Strip,
}

/// The props of [`Dropzone`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropzoneProps {
    /// What screen readers call the field.
    pub label: Prop<SharedString>,
    /// The title, the body, the title while files hover, the key, the refusal (`{n}`) and the hint, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The extensions taken, without the dot; none takes any.
    #[prop(default)]
    pub accept: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DropzoneVariant>,
}

/// What a [`Dropzone`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropzoneEvent {
    /// Files taken: `file:` URLs, or names where the platform hands over contents (the web).
    #[args(files)]
    Drop(Vec<SharedString>),
    /// Files refused by extension.
    #[args(count)]
    Reject(u32),
    /// The key was pressed: the app shows the system's picker.
    Browse,
}

/// The last part of a URL or path, `%20` read as a space.
fn leaf(uri: &str) -> String {
    uri.rsplit(['/', '\\']).next().unwrap_or(uri).replace("%20", " ")
}

/// Takes dropped files whose extension `accept` lists; the key is the way in on phones and from the keyboard.
#[component]
pub fn Dropzone(props: DropzoneProps, cx: Scope<DropzoneEvent>) -> impl IntoElement {
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let strip = move || props.variant.get() == DropzoneVariant::Strip;
    let over = signal(false);
    let refused = signal(0_u32);
    let (spread, inward, hatch, bob, pulse) = (animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(0.0));
    effect(move || {
        let on = over.get();
        animate(&spread, if on { space::S2.0 } else { 0.0 }, motion::BASE, motion::OUT);
        animate(&inward, if on { -space::S2.0 } else { 0.0 }, motion::BASE, motion::OUT);
        animate(&hatch, if on { 1.0 } else { 0.0 }, motion::BASE, motion::OUT);
        if on && !reduce_motion() {
            bob.keyframes([Keyframe::new(0.0), Keyframe::new(-space::S1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS * 2.0).infinite());
        } else {
            bob.set(0.0);
        }
    });
    let taken = move |file: &str| {
        let ext = file.rsplit('.').next().unwrap_or_default().to_lowercase();
        props.accept.with(|a| a.is_empty() || (file.contains('.') && a.iter().any(|x| x.trim_start_matches('.').to_lowercase() == ext)))
    };
    let mark = move |top: bool, left: bool| {
        let (x, y) = (if left { &inward } else { &spread }, if top { &inward } else { &spread });
        let base = view().absolute().size(space::S4).bind_transform(TransformKind::TranslateX, x).bind_transform(TransformKind::TranslateY, y).border_color(move || if over.get() { color::primary() } else { color::foreground() });
        let edged = if top { base.top(space::S0).border_t(stroke::BORDER) } else { base.bottom(space::S0).border_b(stroke::BORDER) };
        if left { edged.left(space::S0).border_l(stroke::BORDER) } else { edged.right(space::S0).border_r(stroke::BORDER) }
    };
    let arrow = view().bind_transform(TransformKind::TranslateY, &bob).child(icon().glyph(IconGlyph::Upload).variant(IconVariant::Current).size(Size::Large));
    let words = view()
        .gap(space::S1)
        .items_center()
        .style_when(move || strip(), |s| s.items_start().flex_1().min_w(size::HEADER * 4.0))
        .child(typeset(text(move || if over.get() { name(2) } else { name(0) }), text::TITLE).text_color(move || if over.get() { color::primary() } else { color::foreground() }))
        .child(typeset(text(move || name(1)), text::BODY).text_color(color::muted_foreground).text_center().style_when(move || strip(), |s| s.text_left()))
        .child(typeset(text(move || name(5)), text::CAPTION).text_color(color::muted_foreground))
        .child(typeset(text(move || SharedString::from(name(4).replace("{n}", &refused.get().to_string()))), text::CAPTION).text_color(color::primary).style_when(move || refused.get() == 0, |s| s.hidden()));
    let formats = dynamic(move || {
        view().flex_row().flex_wrap().gap(space::S1).children(props.accept.with(|a| a.iter().map(|x| SharedString::from(x.trim_start_matches('.').to_uppercase())).collect::<Vec<_>>()).into_iter().enumerate().map(move |(i, ext)| {
            let lit = animated_value(0.0);
            effect(move || {
                if over.get() && !reduce_motion() {
                    lit.keyframes([Keyframe::new(0.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::EMPHASIS).delay(motion::FAST * i as f32).infinite());
                } else {
                    lit.set(0.0);
                }
            });
            view()
                .relative()
                .px(space::S1)
                .border(stroke::BORDER)
                .border_color(color::foreground)
                .child(view().absolute().inset(space::S0).bg(color::primary).bind_opacity(&lit))
                .child(typeset(text(ext), text::CAPTION).text_color(color::foreground))
        }).collect::<Vec<_>>())
    });
    let browse = button().label(Prop::bind(move || name(3))).variant(ButtonVariant::Outline).on_press(move || cx.emit(DropzoneEvent::Browse));
    let field = view()
        .relative()
        .w_full()
        .p(space::S8)
        .gap(space::S3)
        .items_center()
        .justify_center()
        .min_h(size::CONTROL_LARGE * 4.0)
        .style_when(move || strip(), |s| s.flex_row().flex_wrap().min_h(size::CONTROL_LARGE * 2.0).p(space::S4).gap(space::S4))
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .child(view().absolute().inset(space::S0).bind_opacity(&hatch).child(view().absolute().inset(space::S0).bg(color::muted)))
        .child(view().absolute().inset(space::S0).pointer_events(PointerEvents::None).border(stroke::BORDER).border_color(color::primary).bind_opacity(&pulse))
        .child(mark(true, true))
        .child(mark(true, false))
        .child(mark(false, true))
        .child(mark(false, false))
        .child(arrow)
        .child(words)
        .child(formats)
        .child(browse);
    view()
        .accessible(true)
        .label(props.label)
        .w_full()
        .on_file_drag_enter(move |_: &FileDragEvent| over.set(true))
        .on_file_drag_leave(move |_: &()| over.set(false))
        .on_file_drop(move |e: &FileDropEvent| {
            over.set(false);
            let names: Vec<String> = if e.uris.is_empty() { e.files.iter().map(|f| f.name.clone()).collect() } else { e.uris.clone() };
            let (ok, no): (Vec<String>, Vec<String>) = names.into_iter().partition(|f| taken(&leaf(f)));
            refused.set(no.len() as u32);
            pulse.keyframes([Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::SLOW).easing(motion::OUT));
            if !no.is_empty() {
                cx.emit(DropzoneEvent::Reject(no.len() as u32));
            }
            if !ok.is_empty() {
                cx.emit(DropzoneEvent::Drop(ok.into_iter().map(SharedString::from).collect()));
            }
        })
        .child(field)
}
