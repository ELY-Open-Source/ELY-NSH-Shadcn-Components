//! 0249 UploadProgress: an upload queue, each file with its state, progress, rate and time left, and a button that cancels or retries it.

use nsh_core::{AccessibilityValue, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::animate,
    styled::{
        button::{ButtonVariant, button},
        file_list::{boxed, dotted, file_name, glyph},
        file_upload::{bytes, word},
        icon::{IconGlyph, IconVariant, icon},
        icon_button::{IconButtonVariant, icon_button},
        look::{appear, named, says},
        scrubber::clock,
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of an [`UploadProgress`]; `default` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum UploadProgressVariant {
    /// A row with a bar per file.
    #[default]
    Default,
    /// One bar for the whole queue; only failed files have rows.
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
    /// Each file's share sent, 0 to 1, in the same order.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Each file's state: 0 queued, 1 uploading, 2 done, 3 failed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each file's speed in bytes a second; 0 shows none.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// Each file's seconds left; 0 shows none.
    #[prop(default)]
    pub etas: Prop<Vec<f64>>,
    /// The texts, in order: queued, uploading, done, failed, retry, cancel (`{name}`), the rate (`{rate}`), the time left (`{eta}`), the summary (`{n}`, `{total}`), the size units split on `" | "`.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<UploadProgressVariant>,
}

/// What an [`UploadProgress`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UploadProgressEvent {
    /// A failed file's retry button was pressed: its index.
    #[args(index)]
    Retry(u32),
    /// A waiting or uploading file's cancel button was pressed: its index.
    #[args(index)]
    Cancel(u32),
}

/// The states, by number.
const QUEUED: u32 = 0;
const UPLOADING: u32 = 1;
const DONE: u32 = 2;
const FAILED: u32 = 3;

/// `share` held to 0 to 1; what is no number is nothing yet.
pub(crate) fn held(share: f64) -> f64 {
    if share.is_nan() { 0.0 } else { share.clamp(0.0, 1.0) }
}

/// `share`, 0 to 1, as a whole percentage: 100 only once all of it is sent.
pub(crate) fn percent(share: f64) -> u32 {
    let rounded = (share * 100.0).round() as u32;
    if share < 1.0 { rounded.min(99) } else { rounded }
}

/// What screen readers hear of a progress bar at `share`.
pub(crate) fn heard(share: f64) -> Option<AccessibilityValue> {
    Some(AccessibilityValue { min: Some(0.0), max: Some(100.0), now: Some(percent(share) as f32), text: None, ..Default::default() })
}

/// A rounded track filled to `share` in the color `tone`; the fill moves to a new share over `SLOW`.
pub(crate) fn meter(share: impl Fn() -> f64 + Copy + 'static, tone: impl Fn() -> AdaptiveColor + 'static) -> View {
    let filled = animated_value(untracked(share) as f32);
    effect(move || animate(&filled, share() as f32, motion::SLOW, motion::OUT));
    view()
        .h(space::S1_5)
        .overflow_hidden()
        .rounded(radius::FULL)
        .bg(color::muted)
        .child(view().size_full().bg(tone).origin_left().bind_transform(TransformKind::ScaleX, &filled))
}

/// A queue that follows the app's progress; it reports retries and cancels and changes nothing itself.
#[component]
pub fn UploadProgress(props: UploadProgressProps, cx: Scope<UploadProgressEvent>) -> impl IntoElement {
    let word = move |at: usize| word(props.labels, at);
    let summary = move || props.variant.get() == UploadProgressVariant::Summary;
    let count = move || props.files.with(Vec::len);
    let state = move |i: usize| props.states.with(|s| s.get(i).copied()).filter(|s| *s <= FAILED).unwrap_or(QUEUED);
    let share = move |i: usize| if state(i) == DONE { 1.0 } else { held(props.progress.with(|p| p.get(i).copied()).unwrap_or_default()) };
    let total_of = move |wanted: u32| (0..count()).filter(|&i| state(i) == wanted).count();
    let overall = move || if count() == 0 { 0.0 } else { (0..count()).map(share).sum::<f64>() / count() as f64 };
    let quiet = |e: Text| typeset(e.number_of_lines(1), text::CAPTION).tabular_nums().text_color(color::muted_foreground);
    let reading = move |share: f64| SharedString::from(format!("{}%", percent(share)));
    let row = move |entry: ReadSignal<(usize, SharedString)>, place: ReadSignal<usize>, rows: Memo<usize>| {
        let at = move || entry.with(|(i, _)| *i);
        let file = move || entry.with(|(_, file)| file.clone());
        let now = computed(move || state(at()));
        let mark = dynamic(move || match now.get() {
            DONE => appear(view()).text_color(color::success).child(icon().glyph(IconGlyph::Check).size(Size::Small)).into_element(),
            FAILED => icon().glyph(IconGlyph::Alert).variant(IconVariant::Destructive).size(Size::Small).into_element(),
            _ => icon().glyph(Prop::bind(move || glyph(&file()))).variant(IconVariant::Muted).size(Size::Small).into_element(),
        });
        let detail = move || {
            let given = |list: Prop<Vec<f64>>| list.with(|l| l.get(at()).copied()).filter(|n| n.is_finite() && *n > 0.0 && now.get() == UPLOADING);
            let rate = given(props.rates).map(|rate| bytes(rate, &word(9))).filter(|rate| !rate.is_empty()).map(|rate| word(6).replace("{rate}", &rate));
            let left = given(props.etas).map(|seconds| word(7).replace("{eta}", &clock(seconds)));
            dotted([word(now.get() as usize).to_string(), rate.unwrap_or_default(), left.unwrap_or_default()])
        };
        let bar = meter(move || share(at()), move || if now.get() == FAILED { color::destructive() } else { color::primary() })
            .accessible(true)
            .role(AccessibilityRole::Progressbar)
            .label(Prop::bind(move || Some(file()).filter(|f| says(f)).unwrap_or_else(|| props.label.get())))
            .accessibility_value(move || heard(share(at())));
        let canceller = move || SharedString::from(word(5).replace("{name}", &file()));
        let retry = move || {
            button()
                .label(Prop::bind(move || word(4)))
                .variant(ButtonVariant::Outline)
                .size(Size::Small)
                .on_press(move || cx.emit(UploadProgressEvent::Retry(at() as u32)))
        };
        let cancel = move || {
            icon_button()
                .glyph(IconGlyph::Close)
                .label(Prop::bind(canceller))
                .variant(IconButtonVariant::Ghost)
                .size(Size::Small)
                .on_press(move || cx.emit(UploadProgressEvent::Cancel(at() as u32)))
        };
        let action = dynamic(move || match now.get() {
            FAILED => Some(named(move || word(4), retry)),
            QUEUED | UPLOADING => Some(named(canceller, cancel)),
            _ => None,
        });
        let line = touch_height(size::CONTROL_SMALL);
        let body = view()
            .flex_1()
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(space::S2)
                    .h(line)
                    .child(file_name(file, text::BODY).flex_1())
                    .child(quiet(text(move || reading(share(at())))))
                    .child(view().max_w(relative(0.5)).mr(-space::S1_5).child(action)),
            )
            .child(bar.mt(space::S1))
            .child(when(move || !detail().is_empty(), move || {
                quiet(text(detail)).pt(space::S1_5).style_when(move || now.get() == FAILED, |s| s.text_color(color::destructive))
            }));
        view()
            .flex_row()
            .gap(space::S3)
            .px(space::S3)
            .pt(space::S1)
            .pb(space::S3)
            .border_b(move || if place.get() + 1 < rows.get() { stroke::BORDER } else { space::S0 })
            .border_color(color::border)
            .child(view().h(line).justify_center().child(mark))
            .child(body)
    };
    let uploaded = move || SharedString::from(word(8).replace("{n}", &total_of(DONE).to_string()).replace("{total}", &count().to_string()));
    let tally = move || {
        let counted = [DONE, UPLOADING, QUEUED, FAILED].map(|s| (word(s as usize), total_of(s)));
        dotted(counted.into_iter().filter(|(state, n)| !state.is_empty() && *n > 0).map(|(state, n)| format!("{state} {n}")))
    };
    let head = view()
        .accessible(true)
        .role(AccessibilityRole::Progressbar)
        .label(props.label)
        .accessibility_value(move || heard(overall()))
        .gap(space::S2)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S4)
                .style_when(move || word(8).is_empty(), |s| s.justify_end())
                .child(when(move || !word(8).is_empty(), move || typeset(text(uploaded).number_of_lines(1), text::LABEL).tabular_nums().flex_shrink(1.0)))
                .child(typeset(text(move || reading(overall())), text::BODY).flex_shrink(0.0).tabular_nums().text_color(color::muted_foreground)),
        )
        .child(when(summary, move || view().gap(space::S2).child(meter(overall, color::primary)).child(when(move || !tally().is_empty(), move || quiet(text(tally))))));
    let listed = computed(move || {
        let shows = |(i, _): &(usize, SharedString)| !summary() || state(*i) == FAILED;
        props.files.with(|f| f.iter().cloned().enumerate().filter(shows).collect::<Vec<_>>())
    });
    let rows = computed(move || listed.with(Vec::len));
    let list = move || boxed(each(listed, |(_, file)| file.clone(), move |entry, place| row(entry, place, rows))).role(AccessibilityRole::List).label(props.label);
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(space::S3)
        .text_color(color::foreground)
        .child(head)
        .child(when(move || rows.get() > 0, list))
}
