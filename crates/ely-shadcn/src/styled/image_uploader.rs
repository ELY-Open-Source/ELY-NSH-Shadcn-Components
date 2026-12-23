//! 0253 ImageUploader: a frame for one picture, empty with an upload button, busy with its progress, or filled with buttons to replace and remove it.

use nsh_core::{PointerEvents, prelude::*};

use crate::{
    Size,
    motion::{control_transition, state_transition},
    styled::{
        button::{ButtonVariant, button},
        file_list::button_gap,
        file_upload::word,
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        image::{ImageVariant, image},
        look::{dimmed, named, says},
        text::typeset,
        text_field::caption,
        upload_progress::{heard, held, meter, percent},
    },
    tokens::{color, opacity, radius, size, space, stroke, text},
};

/// The shape of an [`ImageUploader`]; `square` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ImageUploaderVariant {
    /// One to one, for avatars.
    #[default]
    Square,
    /// Sixteen to nine, for covers.
    Wide,
}

/// The props of [`ImageUploader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ImageUploaderProps {
    /// The label above the frame.
    pub label: Prop<SharedString>,
    /// The picture; empty leaves the frame empty.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The share uploaded, 0 to 1; none when nothing uploads.
    #[prop(default)]
    pub progress: Prop<Option<f64>>,
    /// The texts, in order: upload, replace, remove, the hint, what screen readers call the picture, uploading.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The shape.
    #[prop(default)]
    pub variant: Prop<ImageUploaderVariant>,
}

/// What an [`ImageUploader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImageUploaderEvent {
    /// The upload or replace button was pressed: the app opens the system's picker.
    Choose,
    /// The remove button was pressed.
    Remove,
    /// Files were dropped on the frame: `file:` URLs, or names on the web.
    #[args(files)]
    Drop(Vec<SharedString>),
}

/// A glyph on a round ground, in the middle of the frame.
fn disc(glyph: IconGlyph, ground: impl Fn() -> AdaptiveColor + 'static) -> View {
    view().size(size::CONTROL_LARGE).items_center().justify_center().rounded(radius::FULL).bg(ground).child(icon().glyph(glyph))
}

/// A frame the app fills; on desktop its buttons show under a pointer or with the keyboard focus, on touch screens always.
#[component]
pub fn ImageUploader(props: ImageUploaderProps, cx: Scope<ImageUploaderEvent>) -> impl IntoElement {
    let word = move |at: usize| word(props.labels, at);
    let ratio = move || if props.variant.get() == ImageUploaderVariant::Wide { 16.0 / 9.0 } else { 1.0 };
    let filled = move || props.src.with(|s| says(s));
    let busy = move || props.progress.get().is_some_and(|p| held(p) < 1.0);
    let share = move || held(props.progress.get().unwrap_or_default());
    let over = signal(false);
    let choose = move || cx.emit(ImageUploaderEvent::Choose);
    let empty = move || {
        view()
            .absolute()
            .inset(space::S0)
            .items_center()
            .justify_center()
            .gap(space::S2)
            .p(space::S3)
            .child(disc(IconGlyph::Image, color::muted))
            .child(named(move || word(0), move || button().label(Prop::bind(move || word(0))).variant(ButtonVariant::Outline).size(Size::Small).on_press(choose)))
            .child(when(move || !word(3).is_empty(), move || typeset(text(move || word(3)), text::CAPTION).text_center().text_color(color::muted_foreground)))
    };
    let progress = move || {
        let quiet = |e: Text| typeset(e.number_of_lines(1), text::CAPTION).tabular_nums();
        view()
            .absolute()
            .left(space::S2)
            .right(space::S2)
            .bottom(space::S2)
            .accessible(true)
            .role(AccessibilityRole::Progressbar)
            .label(Prop::bind(move || if word(5).is_empty() { props.label.get() } else { word(5) }))
            .accessibility_value(move || heard(share()))
            .gap(space::S1_5)
            .p(space::S2)
            .rounded(radius::MD)
            .border(stroke::BORDER)
            .border_color(color::border)
            .bg(color::background)
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .gap(space::S2)
                    .style_when(move || word(5).is_empty(), |s| s.justify_end())
                    .child(when(move || !word(5).is_empty(), move || quiet(text(move || word(5))).flex_shrink(1.0)))
                    .child(quiet(text(move || SharedString::from(format!("{}%", percent(share()))))).text_color(color::muted_foreground)),
            )
            .child(meter(share, color::primary))
    };
    let actions = move || {
        control_transition(view())
            .absolute()
            .right(space::S2)
            .bottom(space::S2)
            .flex_row()
            .gap(button_gap())
            .when(is_desktop(), |v| v.opacity(0.0).group_hover(|s| s.opacity(1.0)).group_focus_within(|s| s.opacity(1.0)))
            .child(named(move || word(1), move || button().label(Prop::bind(move || word(1))).variant(ButtonVariant::Secondary).size(Size::Small).on_press(choose)))
            .child(named(
                move || word(2),
                move || {
                    icon_button()
                        .glyph(IconGlyph::Trash)
                        .label(Prop::bind(move || word(2)))
                        .variant(IconButtonVariant::Secondary)
                        .size(Size::Small)
                        .on_press(move || cx.emit(ImageUploaderEvent::Remove))
                },
            ))
    };
    let picture = move || {
        view()
            .absolute()
            .inset(space::S0)
            .style_when(busy, dimmed)
            .child(image().src(props.src).alt(Prop::bind(move || word(4))).ratio(Prop::bind(ratio)).variant(ImageVariant::Bleed))
    };
    let landing = || {
        view()
            .absolute()
            .inset(space::S0)
            .pointer_events(PointerEvents::None)
            .items_center()
            .justify_center()
            .bg(color::background)
            .child(disc(IconGlyph::Upload, || color::primary().opacity(opacity::TINT)))
    };
    let frame = state_transition(view())
        .group()
        .relative()
        .w_full()
        .aspect_ratio(ratio)
        .overflow_hidden()
        .rounded(radius::LG)
        .border(stroke::BORDER)
        .border_color(move || if over.get() { color::primary() } else { color::input() })
        .on_file_drag_enter(move |_: &FileDragEvent| over.set(true))
        .on_file_drag_leave(move |_: &()| over.set(false))
        .on_file_drop(move |e: &FileDropEvent| {
            over.set(false);
            let files: Vec<String> = if e.uris.is_empty() { e.files.iter().map(|f| f.name.clone()).collect() } else { e.uris.clone() };
            if !files.is_empty() {
                cx.emit(ImageUploaderEvent::Drop(files.into_iter().map(SharedString::from).collect()));
            }
        })
        .child(when(filled, picture))
        .child(when(move || !filled() && !busy(), empty))
        .child(when(busy, progress))
        .child(when(move || filled() && !busy(), actions))
        .child(when(over, landing));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S2)
        .text_color(color::foreground)
        .child(caption(text(props.label).number_of_lines(1)))
        .child(frame)
}
