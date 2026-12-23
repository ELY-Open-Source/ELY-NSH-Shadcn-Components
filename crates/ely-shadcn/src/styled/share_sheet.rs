//! 0277 ShareSheet: where to send a link, the link with its copy key, and who may do what with it (reference image 4 output routing grid, image 2 DATA RECORD frame).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    CopyButtonVariant, DrawerVariant, IconGlyph, SegmentedControlVariant, Size, copy_button, drawer, icon, segmented_control,
    adaptive::touch_height,
    motion::state_transition,
    styled::text::typeset,
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`ShareSheet`]; `sheet` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ShareSheetVariant {
    /// A bottom drawer over the page while `open`.
    #[default]
    Sheet,
    /// The same panel in place, framed, always shown.
    Inline,
}

/// The props of [`ShareSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ShareSheetProps {
    /// The heading, shown upper case.
    pub title: Prop<SharedString>,
    /// Shown while true; the sheet look only.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The targets: copy link, email, message, QR code, export, print.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// The link shared.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// The words: the copied stamp, the access heading, the three access levels, the close key.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ShareSheetVariant>,
}

/// What a [`ShareSheet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShareSheetEvent {
    /// A target was chosen: its index in `targets`; 0 is the copied link.
    #[args(index)]
    Share(u32),
    /// The access level changed: 0 view, 1 comment, 2 edit.
    #[args(index)]
    Access(u32),
    /// The close key, Escape, the backdrop or a swipe asked it to close.
    Close,
}

/// The glyph of target `at`.
fn glyph(at: usize) -> IconGlyph {
    match at {
        1 => IconGlyph::Mail,
        2 => IconGlyph::Chat,
        3 => IconGlyph::Grid,
        4 => IconGlyph::Upload,
        5 => IconGlyph::Print,
        _ => IconGlyph::Link,
    }
}

/// A share sheet: the target keys rise in one after another as it opens, a pressed key's glyph jumps, and a LINK COPIED stamp wipes across the link after a copy.
#[component]
pub fn ShareSheet(props: ShareSheetProps, cx: Scope<ShareSheetEvent>) -> impl IntoElement {
    let word = move |at: usize| props.labels.with(|l| l.get(at).cloned().unwrap_or_default());
    let access = signal(0u32);
    let wipe = animated_value(0.0);
    let target = move |at: usize| {
        let (rise, jump) = (animated_value(if reduce_motion() { 1.0 } else { 0.0 }), animated_value(0.0));
        if !reduce_motion() {
            rise.keyframes([Keyframe::new(0.0), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE).delay(motion::FAST / 2.0 * at as f32).easing(motion::OUT));
        }
        let name = move || props.targets.with(|t| t.get(at).cloned().unwrap_or_default());
        state_transition(nsh_base::button())
            .accessibility_label(move || Some(name()))
            .on_press(move || {
                if !reduce_motion() {
                    jump.keyframes([Keyframe::new(0.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::BASE).easing(motion::OUT));
                }
                cx.emit(ShareSheetEvent::Share(at as u32));
            })
            .items_center()
            .gap(space::S2)
            .py(space::S3)
            .min_h(touch_height(space::S9))
            .basis(relative(if is_desktop() { 0.2 } else { 1.0 / 3.0 }))
            .border(stroke::HAIRLINE)
            .border_color(color::border)
            .m(-stroke::HAIRLINE / 2.0)
            .hover(|s| s.bg(color::muted).border_color(color::foreground))
            .focus_visible(|s| s.border_color(color::ring))
            .bind_opacity(&rise)
            .bind_transform(TransformKind::TranslateY, &rise.interpolate(&[0.0, 1.0], &[space::S3.0, 0.0]))
            .child(
                view()
                    .size(size::CONTROL)
                    .items_center()
                    .justify_center()
                    .rounded(radius::KEY)
                    .border(stroke::BORDER)
                    .border_color(color::foreground)
                    .bind_transform(TransformKind::TranslateY, &jump.interpolate(&[0.0, 1.0], &[0.0, -space::S1.0]))
                    .child(icon().glyph(glyph(at)).size(Size::Default)),
            )
            .child(typeset(text(name), text::MICRO).uppercase().text_center().number_of_lines(1).text_color(color::foreground))
    };
    let link = move || view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(
            view()
                .relative()
                .flex_1()
                .min_w(space::S0)
                .h(touch_height(size::CONTROL))
                .justify_center()
                .px(space::S3)
                .rounded(radius::MICRO)
                .border(stroke::BORDER)
                .border_color(color::input)
                .bg(color::background)
                .overflow_hidden()
                .child(typeset(text(props.link), text::INPUT).number_of_lines(1).text_color(color::foreground))
                .child(
                    view()
                        .absolute()
                        .inset(space::S0)
                        .justify_center()
                        .px(space::S3)
                        .bg(color::accent)
                        .origin_left()
                        .bind_transform(TransformKind::ScaleX, &wipe)
                        .child(typeset(text(move || word(0)), text::LABEL).uppercase().text_color(color::inverse_foreground).bind_opacity(&wipe)),
                ),
        )
        .child(copy_button().value(props.link).label(move || props.targets.with(|t| t.first().cloned().unwrap_or_default())).variant(CopyButtonVariant::Outline).size(Size::Default).on_copy(move || {
            if reduce_motion() {
                wipe.set(1.0);
            } else {
                wipe.keyframes([Keyframe::new(0.0), Keyframe::new(1.0), Keyframe::new(1.0), Keyframe::new(0.0)], KeyframeTiming::new(motion::HOLD).easing(motion::OUT));
            }
            cx.emit(ShareSheetEvent::Share(0));
        }));
    let panel = move || {
        view()
            .gap(space::S4)
            .p(space::S4)
            .child(when(move || props.variant.get() == ShareSheetVariant::Inline, move || typeset(text(props.title), text::LABEL).uppercase().text_color(color::foreground)))
            .child(view().flex_row().flex_wrap().children((1..props.targets.with(Vec::len)).map(target).collect::<Vec<_>>()))
            .child(link())
            .child(
                segmented_control()
                    .label(Prop::bind(move || word(1)))
                    .items(Prop::bind(move || vec![word(2), word(3), word(4)]))
                    .value(Prop::bind(move || access.get()))
                    .variant(SegmentedControlVariant::Outline)
                    .size(Size::Small)
                    .on_change(move |at: &u32| {
                        access.set(*at);
                        cx.emit(ShareSheetEvent::Access(*at));
                    }),
            )
    };
    dynamic(move || {
        if props.variant.get() == ShareSheetVariant::Inline {
            view().accessible(true).role(AccessibilityRole::Group).label(props.title).w_full().border(stroke::BORDER).border_color(color::foreground).bg(color::card).child(panel()).into_element()
        } else {
            drawer().open(props.open).title(props.title).close(Prop::bind(move || word(5))).grabber(Prop::bind(move || word(5))).variant(DrawerVariant::Bottom).on_close(move || cx.emit(ShareSheetEvent::Close)).child(panel()).into_element()
        }
    })
}
