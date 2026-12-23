//! 0245 FileUpload: a choose key over the chosen files; each row slides in on a stagger, an oversize file is struck through with its fault in vermilion, a removed row folds away before it reports (reference image 3 form fields, image 5 log rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, motion, space, stroke, text},
};

/// The look of a [`FileUpload`]; `field` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum FileUploadVariant {
    /// The key, the hint and a row per file.
    #[default]
    Field,
    /// The key and one line naming the choice.
    Compact,
}

/// The props of [`FileUpload`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileUploadProps {
    /// The field's name over the key.
    pub label: Prop<SharedString>,
    /// The chosen files' names.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each chosen file's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// The largest file taken, in bytes; 0 takes any.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// The key, the empty line, the hint, remove (`{name}`), too large (`{name}`, `{limit}`), the count (`{n}`) and the size units, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FileUploadVariant>,
    /// The key's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`FileUpload`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileUploadEvent {
    /// The key was pressed: the app shows the system's picker.
    Choose,
    /// A file was taken off.
    #[args(index)]
    Remove(u32),
}

/// `n` bytes in the largest of `units` (B, KB, MB, GB) that keeps it at or over 1, one decimal past bytes.
pub(crate) fn bytes(n: f64, units: &[SharedString]) -> String {
    let mut value = n.max(0.0);
    let mut step = 0;
    while value >= 1024.0 && step + 1 < units.len() {
        value /= 1024.0;
        step += 1;
    }
    let unit = units.get(step).map(|u| u.as_ref()).unwrap_or_default();
    if step == 0 { format!("{value:.0} {unit}") } else { format!("{value:.1} {unit}") }
}

/// The units in the last of `labels`, split on `" | "`.
pub(crate) fn units(labels: &[SharedString], at: usize) -> Vec<SharedString> {
    labels.get(at).map(|u| u.split(" | ").map(|p| SharedString::from(p.to_string())).collect()).unwrap_or_default()
}

/// A key the app answers with the picker; rows past `limit` say so and count as faults.
#[component]
pub fn FileUpload(props: FileUploadProps, cx: Scope<FileUploadEvent>) -> impl IntoElement {
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let compact = move || props.variant.get() == FileUploadVariant::Compact;
    let count = move || props.files.with(Vec::len);
    let size_of = move |i: usize| props.sizes.with(|s| s.get(i).copied().unwrap_or_default());
    let over = move |i: usize| props.limit.get() > 0.0 && size_of(i) > props.limit.get();
    let shown = move |n: f64| props.labels.with(|l| bytes(n, &units(l, 6)));
    let choose = move || button().label(Prop::bind(move || name(0))).variant(ButtonVariant::Outline).size(props.size).on_press(move || cx.emit(FileUploadEvent::Choose));
    let summary = text(move || {
        let n = count();
        let line = match n {
            0 => name(1),
            1 => props.files.with(|f| f[0].clone()),
            _ => SharedString::from(name(5).replace("{n}", &n.to_string())),
        };
        line
    });
    let head = view()
        .flex_row()
        .justify_between()
        .items_end()
        .child(typeset(text(props.label), text::LABEL).text_color(color::foreground))
        .child(typeset(text(move || if count() == 0 { SharedString::default() } else { SharedString::from(name(5).replace("{n}", &count().to_string())) }), text::LABEL).text_color(color::muted_foreground));
    let rows = dynamic(move || {
        view().children((0..count()).map(move |i| {
            let file = move || props.files.with(|f| f.get(i).cloned().unwrap_or_default());
            let (rise, fold) = (animated_value(0.0), animated_value(1.0));
            rise.keyframes([Keyframe::new(0.0), Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE + motion::FAST * i as f32).easing(motion::OUT));
            let fault = view()
                .flex_row()
                .items_center()
                .gap(space::S1)
                .pl(space::S8)
                .child(icon().glyph(IconGlyph::Alert).variant(IconVariant::Primary).size(Size::Small))
                .child(typeset(text(move || SharedString::from(name(4).replace("{name}", &file()).replace("{limit}", &shown(props.limit.get())))), text::CAPTION).text_color(color::primary));
            view()
                .origin_top()
                .bind_opacity(&rise)
                .bind_transform(TransformKind::ScaleY, &fold)
                .border_b(stroke::BORDER)
                .border_color(color::border)
                .border_l(move || if over(i) { stroke::BORDER * 2.0 } else { space::S0 })
                .border_l_color(color::primary)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap(space::S2)
                        .min_h(touch_height(space::S10))
                        .px(space::S2)
                        .child(icon().glyph(IconGlyph::File).variant(IconVariant::Muted).size(Size::Small))
                        .child(
                            view()
                                .flex_1()
                                .relative()
                                .justify_center()
                                .child(typeset(text(file()), text::LABEL).number_of_lines(1).text_color(move || if over(i) { color::muted_foreground() } else { color::foreground() }))
                                .child(view().absolute().left(space::S0).right(space::S0).h(stroke::BORDER).bg(color::primary).style_when(move || !over(i), |s| s.hidden())),
                        )
                        .child(typeset(text(move || SharedString::from(shown(size_of(i)))), text::CAPTION).text_color(color::muted_foreground))
                        .child(
                            icon_button()
                                .glyph(IconGlyph::Close)
                                .label(Prop::bind(move || SharedString::from(name(3).replace("{name}", &file()))))
                                .variant(IconButtonVariant::Ghost)
                                .size(Size::Small)
                                .on_press(move || {
                                    animate(&fold, 0.0, motion::FAST, motion::IN);
                                    set_timeout(std::time::Duration::from_millis(if reduce_motion() { 0 } else { motion::FAST as u64 }), move || cx.emit(FileUploadEvent::Remove(i as u32)));
                                }),
                        ),
                )
                .child(fault.style_when(move || !over(i), |s| s.hidden()))
        }).collect::<Vec<_>>())
    });
    let field = view()
        .gap(space::S2)
        .style_when(move || compact(), |s| s.hidden())
        .child(choose())
        .child(typeset(text(move || name(2)), text::CAPTION).text_color(color::muted_foreground))
        .child(rows);
    let line = view()
        .flex_row()
        .items_center()
        .gap(space::S3)
        .style_when(move || !compact(), |s| s.hidden())
        .child(choose())
        .child(typeset(summary, text::LABEL).flex_1().number_of_lines(1).text_color(move || if count() == 0 { color::muted_foreground() } else { color::foreground() }));
    view().accessible(false).gap(space::S2).child(head).child(field).child(line)
}
