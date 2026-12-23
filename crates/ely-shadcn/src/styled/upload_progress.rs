//! 0249 UploadProgress: the upload queue; each bar fills to its share while a sheen sweeps it, a finished file stamps its check, a failed one turns vermilion with a retry key; the summary reads the queue as one strip of cells (reference image 6 progress rails, image 2 LED cells).

use nsh_core::{AccessibilityValue, TransformKind, prelude::*};

use crate::{
    Size,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        file_upload::{bytes, units},
        icon::{IconGlyph, icon},
        icon_button::{IconButtonVariant, icon_button},
        scrubber::clock,
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`UploadProgress`]; `stack` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum UploadProgressVariant {
    /// A row and a bar per file.
    #[default]
    Stack,
    /// One strip with a cell per file; only failed files get rows.
    Summary,
}

/// The props of [`UploadProgress`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct UploadProgressProps {
    /// What screen readers call the queue.
    pub label: Prop<SharedString>,
    /// The files' names.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's share sent, 0 to 1.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each file's state: 0 queued, 1 uploading, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each file's speed in bytes a second.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// Each file's seconds left.
    #[prop(default)]
    pub etas: Prop<Vec<f64>>,
    /// Queued, uploading, done, failed, retry, cancel (`{name}`), the rate (`{rate}`), the time left (`{eta}`), the summary (`{n}`, `{total}`) and the size units, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<UploadProgressVariant>,
}

/// What an [`UploadProgress`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UploadProgressEvent {
    /// A failed file's retry key was pressed.
    #[args(index)]
    Retry(u32),
    /// A waiting or sending file's cancel key was pressed.
    #[args(index)]
    Cancel(u32),
}

/// The states, by number.
const QUEUED: u32 = 0;
const UPLOADING: u32 = 1;
const DONE: u32 = 2;
const FAILED: u32 = 3;

/// Bars that follow the app's progress; the queue reports retries and cancels.
#[component]
pub fn UploadProgress(props: UploadProgressProps, cx: Scope<UploadProgressEvent>) -> impl IntoElement {
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let summary = move || props.variant.get() == UploadProgressVariant::Summary;
    let count = move || props.files.with(Vec::len);
    let state = move |i: usize| props.states.with(|s| s.get(i).copied().unwrap_or(QUEUED));
    let share = move |i: usize| if state(i) == DONE { 1.0 } else { props.progress.with(|p| p.get(i).copied().unwrap_or_default()).clamp(0.0, 1.0) };
    let file = move |i: usize| props.files.with(|f| f.get(i).cloned().unwrap_or_default());
    let finished = move || (0..count()).filter(|&i| state(i) == DONE).count();
    let overall = move || if count() == 0 { 0.0 } else { (0..count()).map(share).sum::<f64>() / count() as f64 };
    let tone = move |i: usize| match state(i) {
        FAILED => color::primary(),
        DONE => color::foreground(),
        UPLOADING => color::primary(),
        _ => color::border(),
    };
    let fill = move |i: usize| {
        let (width, sheen) = (animated_value(0.0), animated_value(0.0));
        effect(move || animate(&width, share(i) as f32, motion::SLOW, motion::OUT));
        effect(move || {
            if state(i) == UPLOADING && !reduce_motion() {
                sheen.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::PULSE).infinite());
            } else {
                sheen.set(0.0);
            }
        });
        view()
            .relative()
            .flex_1()
            .h(space::S1)
            .bg(color::muted)
            .overflow_hidden()
            .child(view().absolute().inset(space::S0).origin_left().bind_transform(TransformKind::ScaleX, &width).bg(move || tone(i)))
            .child(view().absolute().inset(space::S0).origin_left().bind_transform(TransformKind::ScaleX, &sheen).bg(color::background).opacity(0.35))
    };
    let head = view()
        .flex_row()
        .justify_between()
        .items_end()
        .pb(space::S2)
        .border_b(stroke::BORDER)
        .border_color(color::foreground)
        .child(typeset(text(move || SharedString::from(name(8).replace("{n}", &finished().to_string()).replace("{total}", &count().to_string()))), text::LABEL).text_color(color::foreground))
        .child(typeset(text(move || SharedString::from(format!("{:03.0}%", overall() * 100.0))), text::STAT).text_color(color::foreground));
    let row = move |i: usize| {
        let stamp = animated_value(1.0);
        effect(move || {
            if state(i) == DONE && !reduce_motion() {
                stamp.keyframes([Keyframe::new(0.0), Keyframe::new(1.3), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
            }
        });
        let speed = move || {
            let rate = props.labels.with(|l| bytes(props.rates.with(|r| r.get(i).copied().unwrap_or_default()), &units(l, 9)));
            let left = clock(props.etas.with(|e| e.get(i).copied().unwrap_or_default()));
            SharedString::from(format!("{}  {}", name(6).replace("{rate}", &rate), name(7).replace("{eta}", &left)))
        };
        let tag = view()
            .px(space::S1)
            .border(stroke::BORDER)
            .rounded(radius::MD)
            .border_color(move || tone(i))
            .child(typeset(text(move || name(state(i).min(FAILED) as usize)), text::CAPTION).text_color(move || if state(i) == QUEUED { color::muted_foreground() } else { tone(i) }));
        let end = view()
            .flex_row()
            .items_center()
            .gap(space::S1)
            .child(view().bind_transform(TransformKind::Scale, &stamp).style_when(move || state(i) != DONE, |s| s.hidden()).child(icon().glyph(IconGlyph::Check).size(Size::Small)))
            .child(button().label(Prop::bind(move || name(4))).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(UploadProgressEvent::Retry(i as u32))).style_when(move || state(i) != FAILED, |s| s.hidden()))
            .child(
                icon_button()
                    .glyph(IconGlyph::Close)
                    .label(Prop::bind(move || SharedString::from(name(5).replace("{name}", &file(i)))))
                    .variant(IconButtonVariant::Quiet)
                    .size(Size::Small)
                    .on_press(move || cx.emit(UploadProgressEvent::Cancel(i as u32)))
                    .style_when(move || state(i) >= DONE, |s| s.hidden()),
            );
        view()
            .gap(space::S1)
            .py(space::S2)
            .border_b(stroke::BORDER)
            .border_color(color::border)
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .child(typeset(text(file(i)), text::LABEL).flex_1().number_of_lines(1).text_color(color::foreground))
                    .child(tag)
                    .child(end),
            )
            .child(view().flex_row().items_center().gap(space::S2).child(fill(i)).child(typeset(text(move || SharedString::from(format!("{:03.0}%", share(i) * 100.0))), text::CAPTION).text_color(color::muted_foreground)))
            .child(typeset(text(speed), text::CAPTION).text_color(color::muted_foreground).style_when(move || state(i) != UPLOADING, |s| s.hidden()))
    };
    let rows = dynamic(move || view().children((0..count()).map(move |i| view().style_when(move || summary() && state(i) != FAILED, |s| s.hidden()).child(row(i))).collect::<Vec<_>>()));
    let cells = dynamic(move || view().flex_row().gap(stroke::BORDER).children((0..count()).map(move |i| fill(i).h(space::S3)).collect::<Vec<_>>()));
    let tally = view().flex_row().flex_wrap().gap(space::S3).children((0..4_u32).map(move |s| {
        typeset(text(move || SharedString::from(format!("{} {}", name(s as usize), (0..count()).filter(|&i| state(i) == s).count()))), text::CAPTION).text_color(if s == FAILED { color::primary } else { color::muted_foreground })
    }).collect::<Vec<_>>());
    let strip = view().gap(space::S2).style_when(move || !summary(), |s| s.hidden()).child(cells).child(tally);
    view()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .label(props.label)
        .accessibility_value(move || Some(AccessibilityValue { min: Some(0.0), max: Some(100.0), now: Some((overall() * 100.0) as f32), text: None, ..Default::default() }))
        .gap(space::S2)
        .child(head)
        .child(strip)
        .child(rows)
}
