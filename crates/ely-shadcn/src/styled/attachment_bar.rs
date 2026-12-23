//! 0254 AttachmentBar: files attached to a message as tagged chips beside a clip key; chips snap in on a stagger, a removed chip squeezes shut before it reports, chips past the limit fold into a +N chip that opens them (reference image 1 part tags, image 2 key rows).

use nsh_core::{TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_height,
    motion::{animate, state_transition},
    styled::{
        file_list::extension,
        file_upload::{bytes, units},
        icon::IconGlyph,
        icon_button::{IconButtonVariant, icon_button},
        text::typeset,
    },
    tokens::{color, motion, radius, space, stroke, text},
};

/// The look of an [`AttachmentBar`]; `chips` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum AttachmentBarVariant {
    /// Chips that wrap onto more lines.
    #[default]
    Chips,
    /// One line that scrolls sideways.
    Rail,
}

/// The props of [`AttachmentBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AttachmentBarProps {
    /// What screen readers call the bar.
    pub label: Prop<SharedString>,
    /// The attached files' names.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// Chips shown before the rest fold into +N; 0 shows all.
    #[prop(default)]
    pub max: Prop<u32>,
    /// Attach, remove (`{name}`), the count (`{n}`), the fold (`{n}`) and the size units, in that order.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AttachmentBarVariant>,
}

/// What an [`AttachmentBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AttachmentBarEvent {
    /// The clip key was pressed: the app shows the system's picker.
    Add,
    /// A chip was pressed.
    #[args(index)]
    Open(u32),
    /// A chip's remove key was pressed.
    #[args(index)]
    Remove(u32),
}

/// Chips a press opens, each with its remove key; the clip key asks the app for more.
#[component]
pub fn AttachmentBar(props: AttachmentBarProps, cx: Scope<AttachmentBarEvent>) -> impl IntoElement {
    let name = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let rail = move || props.variant.get() == AttachmentBarVariant::Rail;
    let count = move || props.files.with(Vec::len);
    let opened = signal(false);
    let limit = move || {
        let max = props.max.get() as usize;
        if max == 0 || opened.get() { count() } else { max.min(count()) }
    };
    let chips = move || dynamic(move || {
        let shown = limit();
        let hidden = count() - shown;
        view()
            .flex_row()
            .items_center()
            .gap(space::S2)
            .style_when(move || !rail(), |s| s.flex_wrap())
            .children((0..shown).map(move |i| {
                let file = move || props.files.with(|f| f.get(i).cloned().unwrap_or_default());
                let size = props.labels.with(|l| bytes(props.sizes.with(|s| s.get(i).copied().unwrap_or_default()), &units(l, 4)));
                let (pop, squeeze) = (animated_value(0.0), animated_value(1.0));
                pop.keyframes([Keyframe::new(0.0), Keyframe::new(0.0), Keyframe::new(1.08), Keyframe::new(1.0)], KeyframeTiming::new(motion::BASE + motion::FAST * i.min(8) as f32).easing(motion::OUT));
                view()
                    .flex_row()
                    .items_center()
                    .origin_left()
                    .bind_transform(TransformKind::Scale, &pop)
                    .bind_transform(TransformKind::ScaleX, &squeeze)
                    .bind_opacity(&squeeze)
                    .border(stroke::HAIRLINE)
                    .border_color(color::foreground)
                    .rounded(radius::MICRO)
                    .bg(color::card)
                    .child(
                        state_transition(nsh_base::button())
                            .accessibility_label(Some(SharedString::from(format!("{} {size}", file()))))
                            .on_press(move || cx.emit(AttachmentBarEvent::Open(i as u32)))
                            .flex_row()
                            .items_center()
                            .gap(space::S2)
                            .pl(space::S1)
                            .pr(space::S2)
                            .min_h(touch_height(space::S7))
                            .hover(|s| s.bg(color::muted))
                            .focus_visible(|s| s.bg(color::muted))
                            .child(view().px(space::S1).bg(color::inverse).rounded(radius::MICRO).child(typeset(text(extension(&file())), text::MICRO).text_color(color::inverse_accent)))
                            .child(typeset(text(file()), text::LABEL).number_of_lines(1).max_w(space::S9 * 2.0).text_color(color::foreground))
                            .child(typeset(text(size), text::MICRO).text_color(color::muted_foreground)),
                    )
                    .child(
                        view().border_l(stroke::HAIRLINE).border_color(color::border).child(
                            icon_button()
                                .glyph(IconGlyph::Close)
                                .label(Prop::bind(move || SharedString::from(name(1).replace("{name}", &file()))))
                                .variant(IconButtonVariant::Quiet)
                                .size(Size::Small)
                                .on_press(move || {
                                    animate(&squeeze, 0.0, motion::FAST, motion::IN);
                                    set_timeout(std::time::Duration::from_millis(if reduce_motion() { 0 } else { motion::FAST as u64 }), move || cx.emit(AttachmentBarEvent::Remove(i as u32)));
                                }),
                        ),
                    )
            }).collect::<Vec<_>>())
            .child(
                state_transition(nsh_base::button())
                    .accessibility_label(Some(SharedString::from(name(3).replace("{n}", &hidden.to_string()))))
                    .on_press(move || opened.set(true))
                    .px(space::S3)
                    .min_h(touch_height(space::S7))
                    .justify_center()
                    .border(stroke::HAIRLINE)
                    .border_color(color::accent)
                    .rounded(radius::MICRO)
                    .hover(|s| s.bg(color::muted))
                    .focus_visible(|s| s.bg(color::muted))
                    .style_when(move || hidden == 0, |s| s.hidden())
                    .child(typeset(text(name(3).replace("{n}", &hidden.to_string())), text::LABEL).text_color(color::accent)),
            )
    });
    let lead = view()
        .flex_row()
        .items_center()
        .gap(space::S2)
        .child(icon_button().glyph(IconGlyph::Attach).label(Prop::bind(move || name(0))).variant(IconButtonVariant::Outline).on_press(move || cx.emit(AttachmentBarEvent::Add)))
        .child(typeset(text(move || SharedString::from(name(2).replace("{n}", &count().to_string()))), text::LABEL).text_color(color::muted_foreground));
    view()
        .accessible(true)
        .role(AccessibilityRole::List)
        .label(props.label)
        .flex_row()
        .items_start()
        .gap(space::S3)
        .py(space::S2)
        .border_t(stroke::HAIRLINE)
        .border_color(color::border)
        .child(lead)
        .child(view().flex_1().min_w(space::S0).child(when(move || rail(), move || scroll().horizontal().child(chips()))).child(when(move || !rail(), chips)))
}
