//! 0246 Dropzone: a dashed area that takes dropped files by extension, with a button that browses for them.

use nsh_core::{TransformKind, prelude::*};

use crate::{
    motion::{spring, state_transition},
    styled::{
        badge::{BadgeVariant, badge},
        button::{ButtonVariant, button},
        file_upload::word,
        icon::{IconGlyph, IconVariant, icon},
        look::{named, says},
        text::typeset,
    },
    tokens::{color, motion, opacity, radius, size, space, stroke, text},
};

/// The look of a [`Dropzone`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DropzoneVariant {
    /// A tall area, its words centered.
    #[default]
    Default,
    /// One band, the button at its end; the button goes under the words where the space is narrow.
    Row,
}

/// The props of [`Dropzone`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DropzoneProps {
    /// What screen readers call the area.
    pub label: Prop<SharedString>,
    /// The texts, in order: the title, the line under it, the title while files are over it, the button, the refusal (`{n}`), the hint beside the formats.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The extensions taken, without the dot, shown as badges; none takes any file.
    #[prop(default)]
    pub accept: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DropzoneVariant>,
}

/// What a [`Dropzone`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DropzoneEvent {
    /// Files were taken: `file:` URLs, or names where the platform hands over contents (the web).
    #[args(files)]
    Drop(Vec<SharedString>),
    /// Files were refused by extension: how many.
    #[args(count)]
    Reject(u32),
    /// The button was pressed: the app opens the system's picker.
    Browse,
}

/// The narrowest a band keeps its button beside the words in.
const BESIDE: f32 = space::S16.0 * 6.0;

/// The last part of a URL or path.
fn leaf(uri: &str) -> &str {
    uri.rsplit(['/', '\\']).next().unwrap_or(uri)
}

/// Takes the dropped files whose extension `accept` lists; the button is the way in from the keyboard and on phones.
#[component]
pub fn Dropzone(props: DropzoneProps, cx: Scope<DropzoneEvent>) -> impl IntoElement {
    let word = move |at: usize| word(props.labels, at);
    let row = move || props.variant.get() == DropzoneVariant::Row;
    let (over, refused) = (signal(false), signal(0_u32));
    let width = signal(f32::MAX);
    let lift = animated_value(0.0);
    effect(move || spring(&lift, if over.get() { -space::S1.0 } else { 0.0 }, motion::SNAP));
    // The extensions that say something, without the dot and the spaces around them.
    let accepted = computed(move || {
        let bare = props.accept.with(|a| a.iter().map(|x| SharedString::from(x.trim().trim_start_matches('.').to_lowercase())).collect::<Vec<_>>());
        bare.into_iter().filter(|x| says(x)).collect::<Vec<_>>()
    });
    let taken = move |file: &str| {
        let file = file.to_lowercase();
        accepted.with(|a| a.is_empty() || a.iter().any(|x| file.ends_with(&format!(".{x}"))))
    };
    let quiet = move |at: usize| {
        when(move || !word(at).is_empty(), move || {
            typeset(text(move || word(at)), text::BODY).max_w(relative(1.0)).text_color(color::muted_foreground).style_when(move || !row(), |s| s.text_center())
        })
    };
    let title = move || word(if over.get() && !word(2).is_empty() { 2 } else { 0 });
    let mark = state_transition(view())
        .size(size::CONTROL_LARGE)
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(radius::FULL)
        .bg(move || if over.get() { color::primary().opacity(opacity::TINT) } else { color::muted() })
        .bind_transform(TransformKind::TranslateY, &lift)
        .child(icon().glyph(IconGlyph::Upload));
    let formats = move || {
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .max_w(relative(1.0))
            .gap(space::S1_5)
            .pt(space::S2)
            .style_when(move || !row(), |s| s.justify_center())
            .child(each(accepted, SharedString::clone, |extension: ReadSignal<SharedString>, _| {
                badge().label(Prop::bind(move || SharedString::from(extension.with(|e| e.to_uppercase())))).variant(BadgeVariant::Outline)
            }))
            .child(quiet(5))
    };
    let refusal = move || {
        view()
            .role(AccessibilityRole::Alert)
            .flex_row()
            .items_center()
            .gap(space::S1_5)
            .pt(space::S2)
            .child(icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(crate::Size::Small))
            .child(typeset(text(move || SharedString::from(word(4).replace("{n}", &refused.get().to_string()))), text::BODY).flex_shrink(1.0).text_color(color::destructive))
    };
    let words = view()
        .max_w(relative(1.0))
        .gap(space::S1)
        .style_when(row, |s| s.flex_1())
        .style_when(move || !row(), |s| s.items_center())
        .child(when(move || !title().is_empty(), move || typeset(text(title), text::LABEL)))
        .child(quiet(1))
        .child(when(move || !word(5).is_empty() || accepted.with(|a| !a.is_empty()), formats))
        .child(when(move || refused.get() > 0 && !word(4).is_empty(), refusal));
    let browse = move || {
        button()
            .label(Prop::bind(move || word(3)))
            .variant(ButtonVariant::Outline)
            .size(crate::Size::Small)
            .on_press(move || cx.emit(DropzoneEvent::Browse))
            .style_when(move || row() && width.get() < BESIDE, |s| s.w_full())
    };
    let area = view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .w_full()
        .items_center()
        .gap(space::S4)
        .px(space::S6)
        .py(space::S8)
        .style_when(row, |s| s.flex_row().flex_wrap().p(space::S4))
        .on_layout(move |b: &Bounds<Points>| width.set(b.size.width.0))
        .rounded(radius::XL)
        .border(stroke::BORDER)
        .border_dashed()
        .border_color(move || if over.get() { color::primary() } else { color::muted_foreground().opacity(opacity::RING) })
        .bg(move || if over.get() { color::primary().opacity(opacity::CHOSEN) } else { AdaptiveColor::TRANSPARENT })
        .text_color(color::foreground)
        .on_file_drag_enter(move |_: &FileDragEvent| over.set(true))
        .on_file_drag_leave(move |_: &()| over.set(false))
        .on_file_drop(move |e: &FileDropEvent| {
            over.set(false);
            let names: Vec<String> = if e.uris.is_empty() { e.files.iter().map(|f| f.name.clone()).collect() } else { e.uris.clone() };
            let (ok, no): (Vec<String>, Vec<String>) = names.into_iter().partition(|f| taken(leaf(f)));
            refused.set(no.len() as u32);
            if !no.is_empty() {
                cx.emit(DropzoneEvent::Reject(no.len() as u32));
            }
            if !ok.is_empty() {
                cx.emit(DropzoneEvent::Drop(ok.into_iter().map(SharedString::from).collect()));
            }
        })
        .child(mark)
        .child(words)
        .child(named(move || word(3), browse));
    state_transition(area)
}
