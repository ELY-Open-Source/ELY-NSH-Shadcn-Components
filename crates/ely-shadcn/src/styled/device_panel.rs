//! 0353 DevicePanel: a device faceplate between slotted rack ears, with corner screws, the model and serial in the header and a power key; power off fades a hatch over the body and lights STANDBY, power on runs a boot scan down the face on the render thread (reference image 2 module headers, image 4 transport keys).

use std::f32::consts::PI;

use nsh_core::{PointerEvents, TransformKind, prelude::*};

use crate::{
    Size,
    adaptive::touch_slop,
    motion::{animate, state_transition},
    styled::{
        icon::{IconGlyph, icon},
        text::typeset,
    },
    tokens::{color, motion, radius, size, space, stroke, text},
};

/// The look of a [`DevicePanel`]; `bone` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DevicePanelVariant {
    /// A bone face with ink legends.
    #[default]
    Bone,
    /// An ink face with bone legends.
    Ink,
}

/// The props of [`DevicePanel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DevicePanelProps {
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The serial number.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The model legend, the serial legend with `{n}`, the power key name, and the standby legend.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DevicePanelVariant>,
    /// The ear width and screw size: small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The controls on the face.
    pub children: Prop<Children>,
}

/// What a [`DevicePanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DevicePanelEvent {
    /// Power turned on or off.
    #[args(on)]
    Power(bool),
}

/// Mounting slots per rack ear.
const SLOTS: usize = 2;

/// A faceplate: the power key turns the device on and off.
#[component]
pub fn DevicePanel(props: DevicePanelProps, cx: Scope<DevicePanelEvent>) -> impl IntoElement {
    let ear = move || match props.size.get() {
        Size::Small => space::S5.0,
        Size::Default => space::S6.0,
        Size::Large => space::S7.0,
    };
    let ink = move || props.variant.get() == DevicePanelVariant::Ink;
    let word = move |i: usize| props.labels.with(|l| l.get(i).cloned().unwrap_or_default());
    let legend = move || if ink() { color::inverse_foreground() } else { color::foreground() };
    let face = move || if ink() { color::inverse() } else { color::card() };
    let powered = signal(true);
    let (dim, scan, glint, lamp, tall) = (animated_value(0.0), animated_value(0.0), animated_value(0.0), animated_value(1.0), signal(0.0f32));
    let flip = move || {
        let on = !powered.get_untracked();
        powered.set(on);
        cx.emit(DevicePanelEvent::Power(on));
        if !on {
            animate(&dim, 1.0, motion::SLOW, motion::OUT);
            animate(&lamp, 0.0, motion::FAST, motion::OUT);
            return;
        }
        animate(&dim, 0.0, motion::SLOW, motion::OUT);
        if reduce_motion() {
            lamp.set(1.0);
            return;
        }
        scan.keyframes([Keyframe::new(0.0), Keyframe::new(tall.get_untracked())], KeyframeTiming::new(motion::EMPHASIS).easing(motion::OUT));
        glint.keyframes([Keyframe::at(0.0, 1.0), Keyframe::at(0.8, 1.0), Keyframe::at(1.0, 0.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::LINEAR));
        lamp.keyframes([Keyframe::at(0.0, 0.0), Keyframe::at(0.25, 1.0), Keyframe::at(0.5, 0.0), Keyframe::at(0.75, 1.0), Keyframe::at(1.0, 1.0)], KeyframeTiming::new(motion::EMPHASIS).easing(motion::LINEAR));
    };
    let screw = move || {
        let d = ear() / 2.0;
        canvas(move || {
            let (c, r) = (d / 2.0, d / 2.0 - stroke::HAIRLINE.0);
            let line = nsh_core::prelude::color(legend());
            Painter::new().stroke_color(line).line_width(stroke::HAIRLINE.0).begin_path().arc(c, c, r, 0.0, 2.0 * PI).stroke().begin_path().move_to(c - r * 0.6, c - r * 0.3).line_to(c + r * 0.6, c + r * 0.3).stroke()
        })
        .size(px(d))
    };
    let rack_ear = move || {
        view()
            .w(move || px(ear()))
            .self_stretch()
            .items_center()
            .justify_around()
            .py(space::S3)
            .border(stroke::HAIRLINE)
            .border_color(legend)
            .bg(face)
            .children((0..SLOTS).map(move |_| view().w(move || px(ear() / 2.0)).h(space::S2).rounded(radius::PILL).border(stroke::HAIRLINE).border_color(legend).bg(color::background)))
            .into_element()
    };
    let power = state_transition(nsh_base::button())
        .accessibility_label(move || Some(word(2)))
        .selected(powered)
        .on_press(flip)
        .flex_row()
        .items_center()
        .gap(space::S2)
        .px(space::S2)
        .h(size::CONTROL_SMALL)
        .rounded(radius::KEY)
        .border(stroke::HAIRLINE)
        .border_color(legend)
        .hit_slop(touch_slop(nsh_core::Size::new(space::S9, size::CONTROL_SMALL)))
        .focus_visible(|s| s.border(stroke::FOCUS).border_color(color::ring))
        .child(view().text_color(legend).child(icon().glyph(IconGlyph::Power).size(Size::Small)))
        .child(view().relative().size(space::S2).rounded(radius::PILL).bg(color::led_off).child(view().absolute().inset(space::S0).rounded(radius::PILL).bg(color::signal).bind_opacity(&lamp)));
    let corners = move || {
        view()
            .absolute()
            .inset(space::S1)
            .pointer_events(PointerEvents::None)
            .justify_between()
            .child(view().flex_row().justify_between().child(screw()).child(screw()))
            .child(view().flex_row().justify_between().child(screw()).child(screw()))
            .into_element()
    };
    let body = view()
        .relative()
        .flex_1()
        .gap(space::S3)
        .p(space::S5)
        .bg(face)
        .border_t(stroke::HAIRLINE)
        .border_b(stroke::HAIRLINE)
        .border_color(legend)
        .on_layout(move |b: &Bounds<Points>| tall.set(b.size.height.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(space::S3)
                .child(
                    view()
                        .gap(space::S1)
                        .child(typeset(text(move || word(0)), text::TITLE).text_color(legend))
                        .child(typeset(text(move || word(1).replace("{n}", &format!("{:06}", props.value.get()))), text::MICRO).text_color(move || if ink() { color::inverse_foreground() } else { color::muted_foreground() })),
                )
                .child(power),
        )
        .child(view().relative().child(props.children).child(
            view()
                .absolute()
                .inset(space::S0)
                .pointer_events(PointerEvents::None)
                .items_center()
                .justify_center()
                .bg(color::hatch)
                .bind_opacity(&dim)
                .child(view().px(space::S3).py(space::S1).bg(face).border(stroke::HAIRLINE).border_color(legend).child(typeset(text(move || word(3)), text::LABEL).text_color(legend))),
        ))
        .child(view().absolute().left(space::S0).right(space::S0).top(space::S0).h(stroke::BORDER).pointer_events(PointerEvents::None).bg(color::accent).bind_opacity(&glint).bind_transform(TransformKind::TranslateY, &scan))
        .child(dynamic(corners));
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .flex_row()
        .w_full()
        .rounded(radius::MICRO)
        .overflow_hidden()
        .border(stroke::BORDER)
        .border_color(legend)
        .child(dynamic(rack_ear))
        .child(body)
        .child(dynamic(rack_ear))
}
